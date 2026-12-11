#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Peter Van Garderen
#
# SPDX-License-Identifier: MIT
#
# Stage libvips for the macOS app bundle (Task DE-F3.1, ADR 006, ADR 011, ADR 035).
#
# Usage: bundle-libvips.sh [--library <libvips.42.dylib>] --out <folder>
#
#   --library <path>   the libvips 8 to bundle; default /opt/homebrew/lib/libvips.42.dylib,
#                      else /usr/local/lib/libvips.42.dylib (Homebrew's `vips`)
#   --out <folder>     an empty or missing folder to stage into
#
# Copies libvips and every library it links, directly or through another library, into
# <out>/Frameworks; libraries of macOS itself (/usr/lib, /System) stay out. It rewrites each
# copy's install name and its references to the other copies to
# @executable_path/../Frameworks/<file>, so the app loads only its own copies, then signs
# each copy ad hoc (codesign --sign -), because a rewritten library's signature is invalid
# and Apple silicon loads no unsigned code. No libvips loader module is staged: the media
# workers set VIPSHOME inside the bundle, where there are none. It writes
# <out>/tauri.bundle.libvips.json, a Tauri config overlay whose bundle.macOS.files puts the
# copies in the app's Contents/Frameworks; pass it with --config after the DMG overlay.
#
# Needs otool, install_name_tool and codesign (Xcode Command Line Tools). Bash 3.2.
#
# Exit status: 0 staged; 1 usage error, a missing library, a linked library that cannot be
# found, two libraries with one file name, a failing tool, or more than MAX_LIBRARIES
# libraries; 2 ImageMagick is linked (ADR 006). Nothing is staged unless the status is 0.

set -u

# The most libraries one run stages (AGENTS.md section 22).
MAX_LIBRARIES=500

# Where the copies are loaded from inside the app.
BUNDLE_PREFIX='@executable_path/../Frameworks'

LIBRARY=""
OUT=""

usage() {
  sed -n '/^# Usage:/,/^$/p' "$0" | sed 's/^# \{0,1\}//' >&2
}

# Print a message on stderr and exit with status $1.
fail() {
  local status="$1"
  shift
  echo "bundle-libvips: $*" >&2
  exit "$status"
}

# Parse the command line into LIBRARY and OUT. Exits 1 on a usage error.
parse_arguments() {
  while [ $# -gt 0 ]; do
    case "$1" in
      --library) [ $# -ge 2 ] || { usage; exit 1; }; LIBRARY="$2"; shift 2 ;;
      --out) [ $# -ge 2 ] || { usage; exit 1; }; OUT="$2"; shift 2 ;;
      -h | --help) usage; exit 0 ;;
      *) echo "unknown argument: $1" >&2; usage; exit 1 ;;
    esac
  done
  [ -n "$OUT" ] || { usage; exit 1; }
}

# Print the libvips to bundle: --library, else Homebrew's on Apple silicon or Intel.
default_library() {
  local candidate
  if [ -n "$LIBRARY" ]; then
    printf '%s\n' "$LIBRARY"
    return
  fi
  for candidate in /opt/homebrew/lib/libvips.42.dylib /usr/local/lib/libvips.42.dylib; do
    if [ -e "$candidate" ]; then
      printf '%s\n' "$candidate"
      return
    fi
  done
}

# Print the physical path of file $1, following at most 40 symbolic links.
physical_path() {
  local path="$1" links=0 dir target
  while [ -L "$path" ] && [ "$links" -lt 40 ]; do
    dir=$(cd "$(dirname "$path")" && pwd -P) || return 1
    target=$(readlink "$path")
    case "$target" in /*) path="$target" ;; *) path="$dir/$target" ;; esac
    links=$((links + 1))
  done
  dir=$(cd "$(dirname "$path")" && pwd -P) || return 1
  printf '%s/%s\n' "$dir" "$(basename "$path")"
}

# Whether install name $1 is a library of macOS itself.
is_system_library() {
  case "$1" in /usr/lib/* | /System/*) return 0 ;; *) return 1 ;; esac
}

# Whether file name $1 names ImageMagick.
names_imagemagick() {
  case "$(printf '%s' "$1" | tr '[:upper:]' '[:lower:]')" in *magick*) return 0 ;; *) return 1 ;; esac
}

# Print the load commands (LC_LOAD_*) of library $1, one install name per line, without its
# own install name. Exits 1 when otool fails.
list_references() {
  local identity listing
  identity=$(otool -D "$1" 2>/dev/null | awk 'NR > 1 { sub(/^[ \t]+/, ""); print; exit }')
  listing=$(otool -L "$1" 2>&1) || fail 1 "otool -L failed on $1: $listing"
  printf '%s\n' "$listing" | awk -v identity="$identity" '!/:$/ {
    sub(/^[ \t]+/, ""); sub(/ \(compatibility version.*$/, "")
    if ($0 != "" && $0 != identity) print
  }'
}

# Print the run paths (LC_RPATH) of library $1, one per line. Exits 1 when otool fails.
list_rpaths() {
  local listing
  listing=$(otool -l "$1" 2>&1) || fail 1 "otool -l failed on $1: $listing"
  printf '%s\n' "$listing" | awk '/cmd LC_RPATH/ {
    getline; getline
    sub(/^[ \t]*path /, ""); sub(/ \(offset [0-9]+\)$/, "")
    print
  }'
}

# Print install name $1 resolved for library $2 that names it, or nothing when no file
# matches. @loader_path is $2's folder; @rpath tries $2's run paths in order.
resolve_reference() {
  local name="$1" loader="$2" rpath candidate
  case "$name" in
    @loader_path/*) candidate="$(dirname "$loader")/${name#@loader_path/}" ;;
    @rpath/*)
      list_rpaths "$loader" > "$WORK/rpaths"
      while IFS= read -r rpath; do
        case "$rpath" in @loader_path*) rpath="$(dirname "$loader")${rpath#@loader_path}" ;; esac
        if [ -e "$rpath/${name#@rpath/}" ]; then
          candidate="$rpath/${name#@rpath/}"
          break
        fi
      done < "$WORK/rpaths"
      ;;
    *) candidate="$name" ;;
  esac
  if [ -n "${candidate:-}" ] && [ -e "$candidate" ]; then
    printf '%s\n' "$candidate"
  fi
}

# Record library $1 (an original file) for staging under its file name, unless it is
# recorded already. Exits on ImageMagick, a file-name clash or too many libraries.
record_library() {
  local original leaf
  original=$(physical_path "$1") || fail 1 "cannot resolve $1"
  grep -Fxq "$original" "$WORK/seen" && return
  leaf=$(basename "$1")
  names_imagemagick "$leaf" && fail 2 "ImageMagick is linked ($1); ADR 006 excludes it from the bundle"
  if awk -F'\t' -v leaf="$leaf" '$1 == leaf { found = 1 } END { exit !found }' "$WORK/staged"; then
    fail 1 "two different libraries are named $leaf; the bundle can hold only one"
  fi
  [ "$(wc -l < "$WORK/staged")" -lt "$MAX_LIBRARIES" ] || fail 1 "more than $MAX_LIBRARIES libraries"
  printf '%s\n' "$original" >> "$WORK/seen"
  printf '%s\t%s\n' "$leaf" "$original" >> "$WORK/staged"
  printf '%s\t%s\n' "$leaf" "$original" >> "$WORK/queue"
}

# Record every library that library $2 (an original file, staged as $1) links, and the
# reference each name needs rewritten in its copy. Exits on a library that cannot be found.
record_references() {
  local leaf="$1" original="$2" name resolved
  list_references "$original" > "$WORK/references" || exit 1
  while IFS= read -r name; do
    is_system_library "$name" && continue
    resolved=$(resolve_reference "$name" "$original")
    [ -n "$resolved" ] || fail 1 "$name, linked by $original, cannot be found"
    names_imagemagick "$(basename "$resolved")" && fail 2 "ImageMagick is linked ($resolved, by $original); ADR 006 excludes it from the bundle"
    record_library "$resolved"
    printf '%s\t%s\t%s\n' "$leaf" "$name" "$(basename "$resolved")" >> "$WORK/edges"
  done < "$WORK/references"
}

# Walk the libraries libvips links, breadth first, from the queue.
walk_libraries() {
  local leaf original count=0
  while [ -s "$WORK/queue" ]; do
    IFS="$(printf '\t')" read -r leaf original < "$WORK/queue"
    tail -n +2 "$WORK/queue" > "$WORK/queue.next" && mv "$WORK/queue.next" "$WORK/queue"
    count=$((count + 1))
    [ "$count" -le "$MAX_LIBRARIES" ] || fail 1 "more than $MAX_LIBRARIES libraries"
    record_references "$leaf" "$original"
  done
}

# Copy every recorded library into the staging Frameworks folder $1.
copy_libraries() {
  local leaf original
  while IFS="$(printf '\t')" read -r leaf original; do
    cp "$original" "$1/$leaf" || fail 1 "cannot copy $original"
    chmod u+w "$1/$leaf" || fail 1 "cannot make $1/$leaf writable"
  done < "$WORK/staged"
}

# Point each copy in folder $1 at the bundle: its own install name, then each reference.
rewrite_libraries() {
  local leaf original name target
  while IFS="$(printf '\t')" read -r leaf original; do
    install_name_tool -id "$BUNDLE_PREFIX/$leaf" "$1/$leaf" || fail 1 "install_name_tool -id failed on $leaf"
  done < "$WORK/staged"
  while IFS="$(printf '\t')" read -r leaf name target; do
    install_name_tool -change "$name" "$BUNDLE_PREFIX/$target" "$1/$leaf" || fail 1 "install_name_tool -change failed on $leaf"
  done < "$WORK/edges"
}

# Sign each copy in folder $1 ad hoc, after its last rewrite.
sign_libraries() {
  local leaf original
  while IFS="$(printf '\t')" read -r leaf original; do
    codesign --force --sign - "$1/$leaf" || fail 1 "codesign failed on $leaf"
  done < "$WORK/staged"
}

# Print string $1 as a JSON string.
json_string() {
  printf '"%s"' "$(printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g')"
}

# Write the Tauri overlay that puts each copy in folder $1 into Contents/Frameworks, to $2.
write_overlay() {
  local leaf original separator=""
  {
    printf '{\n  "bundle": {\n    "macOS": {\n      "files": {\n'
    while IFS="$(printf '\t')" read -r leaf original; do
      printf '%s        %s: %s' "$separator" "$(json_string "Frameworks/$leaf")" "$(json_string "$1/$leaf")"
      separator=$(printf ',\n')
    done < "$WORK/staged"
    printf '\n      }\n    }\n  }\n}\n'
  } > "$2"
}

main() {
  local library frameworks
  parse_arguments "$@"
  library=$(default_library)
  [ -n "$library" ] && [ -f "$library" ] || fail 1 "no libvips 8 found at ${library:-the Homebrew prefixes}; pass --library"
  WORK=$(mktemp -d "${TMPDIR:-/tmp}/filesquid-bundle-libvips.XXXXXX") || exit 1
  trap 'rm -rf "$WORK"' EXIT
  : > "$WORK/seen"; : > "$WORK/staged"; : > "$WORK/queue"; : > "$WORK/edges"
  record_library "$library"
  walk_libraries
  mkdir -p "$OUT/Frameworks" || fail 1 "cannot create $OUT/Frameworks"
  frameworks=$(cd "$OUT/Frameworks" && pwd -P)
  copy_libraries "$frameworks"
  rewrite_libraries "$frameworks"
  sign_libraries "$frameworks"
  write_overlay "$frameworks" "$OUT/tauri.bundle.libvips.json"
  echo "bundle-libvips: staged $(wc -l < "$WORK/staged" | tr -d ' ') libraries in $frameworks"
  echo "bundle-libvips: overlay $OUT/tauri.bundle.libvips.json"
}

main "$@"
