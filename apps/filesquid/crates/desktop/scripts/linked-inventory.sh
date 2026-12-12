#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Peter Van Garderen
#
# SPDX-License-Identifier: MIT
#
# Linked inventory of a FileSquid desktop build, for the ADR 011 licence and patent review
# (Task DE-F3.1, ADR 035 Decision 5, ADR 006).
#
# Usage: linked-inventory.sh [options] <subject>
#
#   <subject>             a built binary, a macOS .app bundle, or a mounted DMG volume
#   --runtime-lib <path>  a library the media workers load at run time (libvips); repeatable.
#                         Without it the script looks for libvips 8 where the workers do.
#   --without-vips        state that no libvips is expected, so its absence is not an error
#   --no-crates           leave out the Rust crates section (it needs cargo and the workspace)
#   --features <list>     the Cargo features the subject was built with (comma-separated), so
#                         the crates section lists what that build links; default features
#                         when not given (the shipping build)
#
# Prints tab-separated rows to stdout, one section after another:
#
#   file     <path inside the subject>                     every executable and library scanned
#   lib      <link|runtime> <owner> <path>                 every dynamic library reached
#   vips     <key> <value>                                 the libvips found and its version
#   module   <path>                                        every libvips loader module
#   crate    <name> <version> <licence>                    every Rust crate linked into the binary
#   finding  <kind> <detail>                               what the review must not miss
#
# `link` libraries are reached from the subject's own files. `runtime` libraries are reached
# only from a run-time loaded library. The owner is `bundled` (inside the subject), `system`
# (part of macOS), a package name and version (dpkg, rpm or Homebrew), or `-`.
#
# Reads files with readelf (Linux) or otool (macOS), which parse them without running them,
# and runs cargo for the crates section. It never runs a program of the subject or of the
# inspected libvips installation. It
# writes only to a temporary directory, which it removes on every exit path.
#
# Exit status: 0 complete inventory; 1 usage error, unreadable subject, or an incomplete
# inventory (a library that could not be found or inspected, a --runtime-lib that is not a
# readable file, a folder that could not be listed, the Rust crates not listed, or the walk
# limit reached); 2 ImageMagick is in the inventory, bundled in the subject or reached from it
# (ADR 006 forbids it; the inventory is still printed); 3 libvips was not found, so the
# inventory is incomplete. Each case also prints a `finding` row.

set -u

# The most files one run lists and the most libraries it walks, together (AGENTS.md section
# 22). Past it the run stops with a `finding` row and exit status 1, because the inventory
# would be incomplete. FILESQUID_INVENTORY_MAX_ITEMS lowers it, for the script's tests.
MAX_ITEMS=5000
case "${FILESQUID_INVENTORY_MAX_ITEMS:-}" in
  '' | *[!0-9]* | 0) ;;
  *) [ "$FILESQUID_INVENTORY_MAX_ITEMS" -lt "$MAX_ITEMS" ] && MAX_ITEMS="$FILESQUID_INVENTORY_MAX_ITEMS" ;;
esac

# Files and libraries counted against MAX_ITEMS so far in this run.
WALKED=0

# The most symbolic links followed to reach one file.
MAX_LINKS=40

SUBJECT=""
WITHOUT_VIPS=0
WITH_CRATES=1
FEATURES=""
RUNTIME_LIBS=""
HERE=$(cd "$(dirname "$0")" && pwd -P)
WORKSPACE=$(cd "$HERE/../../.." && pwd -P)
# The platform whose tools read the subject: Darwin (otool) or anything else (readelf).
# FILESQUID_INVENTORY_PLATFORM sets it, so the script's tests can drive the macOS path with
# stand-in tools on Linux.
PLATFORM="${FILESQUID_INVENTORY_PLATFORM:-$(uname -s)}"

usage() {
  sed -n '/^# Usage:/,/^$/p' "$0" | sed 's/^# \{0,1\}//' >&2
}

# Parse the command line into the globals above. Exits 1 on a usage error.
parse_arguments() {
  while [ $# -gt 0 ]; do
    case "$1" in
      --runtime-lib)
        [ $# -ge 2 ] || { usage; exit 1; }
        RUNTIME_LIBS="${RUNTIME_LIBS}$2
"
        shift 2
        ;;
      --without-vips) WITHOUT_VIPS=1; shift ;;
      --no-crates) WITH_CRATES=0; shift ;;
      --features)
        [ $# -ge 2 ] || { usage; exit 1; }
        FEATURES="$2"
        shift 2
        ;;
      -h | --help) usage; exit 0 ;;
      -*) echo "unknown option: $1" >&2; usage; exit 1 ;;
      *)
        [ -z "$SUBJECT" ] || { echo "only one subject may be given" >&2; exit 1; }
        SUBJECT="$1"
        shift
        ;;
    esac
  done
  [ -n "$SUBJECT" ] || { usage; exit 1; }
  [ -e "$SUBJECT" ] || { echo "subject not found: $SUBJECT" >&2; exit 1; }
}

# Whether file $1 is an executable or library of this platform (ELF or Mach-O). Reads the file.
is_object_file() {
  local magic
  magic=$(head -c 4 "$1" 2>/dev/null | od -An -tx1 | tr -d ' \n')
  case "$magic" in
    7f454c46) return 0 ;;                                  # ELF
    cffaedfe | cefaedfe | feedfacf | feedface) return 0 ;;   # Mach-O, either byte order
    cafebabe | bebafeca | cafebabf | bfbafeca) return 0 ;;   # universal Mach-O, 32 and 64 bit
    *) return 1 ;;
  esac
}

# Print the physical path of $1, or $1 itself when it cannot be resolved. Follows at most
# MAX_LINKS symbolic links ($2 counts them), so a link loop ends with the path reached.
physical_path() {
  local dir base target links="${2:-0}"
  dir=$(cd "$(dirname "$1")" 2>/dev/null && pwd -P) || { printf '%s\n' "$1"; return; }
  base=$(basename "$1")
  if [ ! -L "$dir/$base" ] || [ "$links" -ge "$MAX_LINKS" ] || ! command -v readlink >/dev/null 2>&1; then
    printf '%s\n' "$dir/$base"
    return
  fi
  target=$(readlink "$dir/$base")
  case "$target" in
    /*) physical_path "$target" $((links + 1)) ;;
    *) physical_path "$dir/$target" $((links + 1)) ;;
  esac
}

# Print the object files of the subject, one per line: the file itself, or every object file
# under the directory.
list_subject_files() {
  local listing="$WORK/subject-listing" candidate
  if [ -f "$SUBJECT_PATH" ]; then
    printf '%s\n' "$SUBJECT_PATH"
    return
  fi
  record_find "$SUBJECT_PATH" -type f > "$listing"
  if [ "$(wc -l < "$listing")" -gt "$MAX_ITEMS" ]; then
    printf 'finding\tlimit\tmore than %s files in the subject; the inventory is incomplete\n' "$MAX_ITEMS" >> "$FINDINGS"
  fi
  sort "$listing" | head -n "$MAX_ITEMS" | while IFS= read -r candidate; do
    if [ ! -r "$candidate" ]; then
      printf 'finding\tuninspected\tunreadable: %s\n' "$candidate" >> "$FINDINGS"
    elif is_object_file "$candidate"; then
      printf '%s\n' "$candidate"
    fi
  done
}

# Run `find` with arguments $@ and print what it lists. A failure of find (an unreadable
# folder, for example) is an `unlisted` finding; what it listed before failing is kept.
record_find() {
  local error="$WORK/find-error"
  if ! find "$@" 2> "$error"; then
    printf 'finding\tunlisted\t%s: %s\n' "$1" "$(head -n 1 "$error")" >> "$FINDINGS"
  fi
}

# Print the dynamic libraries ELF file $1 names (DT_NEEDED), resolved, one per line, as
# `readelf -d` reads them without running the file. A name that resolves to no file is
# printed with a leading "!", a file without a dynamic section names none, and a failing
# readelf prints "?readelf failed: <reason>".
list_dependencies_linux() {
  local listing status name
  listing=$(readelf -d -W "$1" 2>&1)
  status=$?
  if [ "$status" -ne 0 ]; then
    printf '?readelf failed (exit %s): %s\n' "$status" "$(printf '%s' "$listing" | head -n 1)"
    return
  fi
  printf '%s\n' "$listing" > "$WORK/dynamic"
  list_search_folders_linux "$1" > "$WORK/search-folders"
  awk '/\(NEEDED\)/ { start = index($0, "["); print substr($0, start + 1, length($0) - start - 1) }' \
    "$WORK/dynamic" | while IFS= read -r name; do
    resolve_needed_linux "$name" "$1"
  done
}

# Print the folders the dynamic loader searches before its cache for ELF file $1's own
# libraries, in its order: DT_RPATH when the file has no DT_RUNPATH, then the folders of
# LD_LIBRARY_PATH, then DT_RUNPATH; $ORIGIN expanded to the file's folder.
list_search_folders_linux() {
  local origin
  origin=$(dirname "$1")
  awk -v origin="$origin" -v library_path="${LD_LIBRARY_PATH:-}" '
    function emit(list,    count, parts, i) {
      count = split(list, parts, ":")
      for (i = 1; i <= count; i++) {
        gsub(/\$\{ORIGIN\}|\$ORIGIN/, origin, parts[i])
        if (parts[i] != "") print parts[i]
      }
    }
    function value(line,    start) {
      start = index(line, "[")
      return substr(line, start + 1, length(line) - start - 1)
    }
    /\(RUNPATH\)/ { runpath = value($0) }
    /\(RPATH\)/ { rpath = value($0) }
    END {
      if (runpath == "") emit(rpath)
      emit(library_path)
      emit(runpath)
    }' "$WORK/dynamic"
}

# Print the file DT_NEEDED name $1 of ELF file $2 resolves to, as the dynamic loader finds it
# after RPATH/RUNPATH: a name with a slash as it is, else the first match in the search
# folders, the ld.so cache (entries of $2's ELF class) or the default folders. Prints the
# name with a leading "!" when none matches.
resolve_needed_linux() {
  local name="$1" folder candidate
  case "$name" in
    */*) if [ -f "$name" ]; then printf '%s\n' "$name"; else printf '!%s\n' "$name"; fi; return ;;
  esac
  candidate=$(while IFS= read -r folder; do
    if [ -f "$folder/$name" ]; then printf '%s\n' "$folder/$name"; break; fi
  done < "$WORK/search-folders")
  [ -n "$candidate" ] || candidate=$(cached_library_linux "$name" "$(elf_class "$2")")
  [ -n "$candidate" ] || candidate=$(for folder in /lib /usr/lib /lib64 /usr/lib64; do
    if [ -f "$folder/$name" ]; then printf '%s\n' "$folder/$name"; break; fi
  done)
  if [ -n "$candidate" ]; then printf '%s\n' "$candidate"; else printf '!%s\n' "$name"; fi
}

# Print 64 or 32, the ELF class of file $1 (its fifth byte), or nothing for another file.
elf_class() {
  case "$(head -c 5 "$1" 2>/dev/null | tail -c 1 | od -An -tx1 | tr -d ' \n')" in
    02) echo 64 ;;
    01) echo 32 ;;
  esac
}

# Print the first file the ld.so cache ($WORK/ldcache, from `ldconfig -p`) holds for name
# $1 whose entry matches ELF class $2 (64-bit entries carry "64" in their tag).
cached_library_linux() {
  awk -v name="$1" -v class="$2" '
    $1 == name {
      wide = ($0 ~ /\(.*64.*\) =>/)
      if ((class == "64" && wide) || (class == "32" && !wide) || class == "") { print $NF; exit }
    }' "$WORK/ldcache" | while IFS= read -r path; do
    [ -f "$path" ] && printf '%s\n' "$path"
  done
}

# Print the run paths (LC_RPATH) of Mach-O file $1, one per line. A path may hold spaces.
# A failing `otool -l` is an `uninspected` finding, because a library resolved without the
# file's run paths is not verified.
list_rpaths_macos() {
  local listing
  if ! listing=$(otool -l "$1" 2>&1); then
    printf 'finding\tuninspected\t%s: otool -l failed: %s\n' "$1" "$(printf '%s' "$listing" | head -n 1)" >> "$FINDINGS"
    return
  fi
  printf '%s\n' "$listing" | awk '/cmd LC_RPATH/ {
    getline; getline
    sub(/^[ \t]*path /, ""); sub(/ \(offset [0-9]+\)$/, "")
    print
  }'
}

# Record that image $2 loads library $1, unless an edge into $1 is already recorded (the
# first loader in the walk, which starts at the main executable, is the one dyld follows) or
# $1 is the main executable. Kept apart from SEEN, so a library scanned already still gets
# its loader.
record_loading_edge() {
  [ "$1" = "$MAIN_FILE" ] && return
  [ -n "$(parent_image "$1")" ] && return
  printf '%s\t%s\n' "$1" "$2" >> "$PARENTS"
}

# Print the image that loaded image $1 in the walk (recorded in $PARENTS), or nothing for the
# subject's own files and the run-time libraries.
parent_image() {
  awk -F'\t' -v child="$1" '$1 == child { print $2; exit }' "$PARENTS"
}

# Print the loading chain of image $1, one image per line: the image, the image that loaded
# it, and so on up to the first image without a parent, then the main executable. At most
# MAX_LINKS images, so a recorded cycle ends.
loading_chain() {
  local image="$1" depth=0
  while [ -n "$image" ] && [ "$depth" -lt "$MAX_LINKS" ]; do
    printf '%s\n' "$image"
    [ "$image" = "$MAIN_FILE" ] && return
    image=$(parent_image "$image")
    depth=$((depth + 1))
  done
  printf '%s\n' "$MAIN_FILE"
}

# Print the first existing file that @rpath name $1 resolves to for loader $2. dyld searches
# the run paths of the loader and then those inherited along its loading chain up to the
# main executable; each run path is expanded relative to the image that declares it, so an
# `@loader_path` run path means that image's folder. Prints nothing when none exists.
resolve_rpath_in_image_macos() {
  local name="$1" image="$2" rpath found
  list_rpaths_macos "$image" | while IFS= read -r rpath; do
    case "$rpath" in
      @rpath/*) continue ;;
    esac
    found=$(resolve_install_name_macos "$rpath/${name#@rpath/}" "$image")
    if [ -e "$found" ]; then
      printf '%s\n' "$found"
      break
    fi
  done
}

resolve_rpath_name_macos() {
  local name="$1" loader="$2" image candidate
  loading_chain "$loader" | while IFS= read -r image; do
    candidate=$(resolve_rpath_in_image_macos "$name" "$image")
    if [ -n "$candidate" ]; then
      printf '%s\n' "$candidate"
      break
    fi
  done
}

# Print install name $1 resolved for the file $2 that names it: @executable_path,
# @loader_path and @rpath are expanded; a name that cannot be found is printed with a
# leading "!".
resolve_install_name_macos() {
  local name="$1" loader="$2" loader_dir found
  loader_dir=$(dirname "$loader")
  case "$name" in
    @executable_path/*) printf '%s\n' "$MAIN_DIR/${name#@executable_path/}" ;;
    @loader_path/*) printf '%s\n' "$loader_dir/${name#@loader_path/}" ;;
    @rpath/*)
      found=$(resolve_rpath_name_macos "$name" "$loader")
      if [ -n "$found" ]; then printf '%s\n' "$found"; else printf '!%s\n' "$name"; fi
      ;;
    *) printf '%s\n' "$name" ;;
  esac
}

# Print the dynamic libraries file $1 names, resolved, one per line (macOS: otool). A
# dylib's own install name (LC_ID_DYLIB, which `otool -L` also prints) is not a dependency
# and is left out. When otool fails, prints "?otool failed: <reason>".
list_dependencies_macos() {
  local listing status identity
  identity=$(otool -D "$1" 2>/dev/null | awk 'NR > 1 { sub(/^[ \t]+/, ""); print; exit }')
  listing=$(otool -L "$1" 2>&1)
  status=$?
  if [ "$status" -ne 0 ]; then
    printf '?otool failed (exit %s): %s\n' "$status" "$(printf '%s' "$listing" | head -n 1)"
    return
  fi
  printf '%s\n' "$listing" | awk -v identity="$identity" '!/:$/ {
    sub(/^[ \t]+/, ""); sub(/ \(compatibility version.*$/, "")
    if ($0 != "" && $0 != identity) print
  }' | sort -u |
    while IFS= read -r name; do
      resolve_install_name_macos "$name" "$1"
    done
}

# Print the dynamic libraries file $1 names, for this platform.
list_dependencies() {
  if [ "$PLATFORM" = "Darwin" ]; then
    list_dependencies_macos "$1"
  else
    list_dependencies_linux "$1"
  fi
}

# Print who provides library $1: bundled, system, a package with its version, or "-".
library_owner() {
  local path="$1" package
  case "$path" in
    "$SUBJECT_PATH"/*) echo "bundled"; return ;;
  esac
  if [ "$PLATFORM" = "Darwin" ]; then
    case "$path" in
      /usr/lib/* | /System/*) echo "system"; return ;;
      */Cellar/*)
        printf '%s\n' "$path" | sed 's#.*/Cellar/\([^/]*\)/\([^/]*\)/.*#homebrew:\1 \2#'
        return
        ;;
    esac
    echo "-"
    return
  fi
  if command -v dpkg-query >/dev/null 2>&1; then
    package=$(dpkg-query -S "$path" 2>/dev/null | head -n 1 | sed 's/: .*//')
    if [ -n "$package" ]; then
      printf 'dpkg:%s %s\n' "$package" "$(dpkg-query -W -f='${Version}' "$package" 2>/dev/null)"
      return
    fi
  fi
  if command -v rpm >/dev/null 2>&1 && package=$(rpm -qf "$path" 2>/dev/null); then
    printf 'rpm:%s\n' "$package"
    return
  fi
  echo "-"
}

# Whether macOS serves library $1 from its shared cache, so there is no file to walk.
is_macos_system_library() {
  [ "$PLATFORM" = "Darwin" ] || return 1
  case "$1" in
    /usr/lib/* | /System/*) return 0 ;;
    *) return 1 ;;
  esac
}

# Walk the dependencies of every file listed in file $1, breadth first, and append one
# `lib` row per library first reached to $ROWS, tagged with origin $2. Libraries already in
# $SEEN are skipped. Stops at MAX_ITEMS.
walk_libraries() {
  local queue="$1" origin="$2" current dependency resolved
  while [ -s "$queue" ]; do
    current=$(head -n 1 "$queue")
    tail -n +2 "$queue" > "$queue.next" && mv "$queue.next" "$queue"
    WALKED=$((WALKED + 1))
    if [ "$WALKED" -gt "$MAX_ITEMS" ]; then
      printf 'finding\tlimit\tmore than %s libraries; the inventory is incomplete\n' "$MAX_ITEMS" >> "$FINDINGS"
      return
    fi
    if ! is_object_file "$current"; then
      printf 'finding\tuninspected\tnot an executable or library of this platform: %s\n' "$current" >> "$FINDINGS"
      continue
    fi
    list_dependencies "$current" | while IFS= read -r dependency; do
      case "$dependency" in
        !*)
          printf 'finding\tunresolved\t%s (named by %s)\n' "${dependency#!}" "$current" >> "$FINDINGS"
          continue
          ;;
        \?*)
          printf 'finding\tuninspected\t%s: %s\n' "$current" "${dependency#?}" >> "$FINDINGS"
          continue
          ;;
      esac
      resolved=$(physical_path "$dependency")
      record_loading_edge "$resolved" "$current"
      grep -Fxq "$resolved" "$SEEN" && continue
      printf '%s\n' "$resolved" >> "$SEEN"
      if is_macos_system_library "$resolved"; then
        printf 'lib\t%s\t%s\t%s\n' "$origin" "$(library_owner "$resolved")" "$resolved" >> "$ROWS"
        continue
      fi
      if [ ! -f "$resolved" ]; then
        printf 'finding\tunresolved\t%s (named by %s)\n' "$resolved" "$current" >> "$FINDINGS"
        continue
      fi
      printf 'lib\t%s\t%s\t%s\n' "$origin" "$(library_owner "$resolved")" "$resolved" >> "$ROWS"
      printf '%s\n' "$resolved" >> "$queue"
    done
  done
}

# Print the libvips the media workers would load on this machine, or nothing. The names
# follow LIBRARY_NAMES in crates/native/src/workers/media/vips.rs.
find_libvips() {
  local candidate
  if [ "$PLATFORM" = "Darwin" ]; then
    for candidate in "$(dirname "$MAIN_DIR")/Frameworks/libvips.42.dylib" \
      /opt/homebrew/lib/libvips.42.dylib /usr/local/lib/libvips.42.dylib; do
      if [ -e "$candidate" ]; then
        printf '%s\n' "$candidate"
        return
      fi
    done
    return
  fi
  {
    libvips_on_library_path
    awk '$1 == "libvips.so.42" { print $NF; exit }' "$WORK/ldcache"
  } | head -n 1
}

# Print the first libvips.so.42 in a folder of LD_LIBRARY_PATH, which the dynamic loader
# searches before its cache when the workers load libvips by name, or nothing.
libvips_on_library_path() {
  printf '%s\n' "${LD_LIBRARY_PATH:-}" | tr ':' '\n' | while IFS= read -r folder; do
    if [ -n "$folder" ] && [ -f "$folder/libvips.so.42" ]; then
      printf '%s\n' "$folder/libvips.so.42"
      break
    fi
  done
}

# Print the run-time loaded libraries to walk: the ones named on the command line, else the
# libvips found on this machine, else (with --without-vips) none.
list_runtime_libraries() {
  if [ -n "$RUNTIME_LIBS" ]; then
    printf '%s' "$RUNTIME_LIBS"
    return
  fi
  [ "$WITHOUT_VIPS" -eq 1 ] || find_libvips
}

# Print the loader modules beside library $1 (`vips-modules-<version>/` in its directory).
list_vips_modules() {
  local dir
  dir=$(dirname "$1")
  record_find "$dir" -maxdepth 2 -path '*/vips-modules-*' -type f > "$WORK/modules-listing"
  sort "$WORK/modules-listing"
}

# Print the `vips` rows for run-time library $1: where it is, and its version as the file
# records it, never by running a program of that installation: on macOS the current version
# of its install name (otool -L), elsewhere the version in its file name.
describe_vips() {
  local library="$1" version
  printf 'vips\tlibrary\t%s\n' "$library"
  if [ "$PLATFORM" = "Darwin" ]; then
    version=$(otool -L "$library" 2>/dev/null | awk 'NR == 2 { if (match($0, /current version [0-9.]+/)) print substr($0, RSTART + 16, RLENGTH - 16) " (current version)" }')
  else
    version=$(basename "$library" | sed -n 's/^libvips\.so\.\([0-9][0-9.]*\)$/\1 (from the file name)/p')
  fi
  printf 'vips\tversion\t%s\n' "${version:-unknown}"
}

# Walk every run-time loaded library and its loader modules; print the `vips` and `module`
# rows. Records a finding when none is found and --without-vips was not given, and one for
# each named library that is not a readable file (missing, or a symbolic-link loop).
inventory_runtime_libraries() {
  local queue="$WORK/runtime-queue" library module found=0
  : > "$queue"
  while IFS= read -r named; do
    [ -n "$named" ] || continue
    found=1
    library=$(physical_path "$named")
    if [ ! -f "$library" ] || [ ! -r "$library" ]; then
      printf 'finding\truntime-missing\t%s\n' "$named" >> "$FINDINGS"
      continue
    fi
    case "$(basename "$library")" in libvips*) describe_vips "$library" ;; esac
    if ! grep -Fxq "$library" "$SEEN"; then
      printf '%s\n' "$library" >> "$SEEN"
      printf 'lib\truntime\t%s\t%s\n' "$(library_owner "$library")" "$library" >> "$ROWS"
    fi
    printf '%s\n' "$library" >> "$queue"
    list_vips_modules "$library" | while IFS= read -r module; do
      printf 'module\t%s\n' "$module"
      printf '%s\n' "$module" >> "$SEEN"
      printf 'lib\truntime\t%s\t%s\n' "$(library_owner "$module")" "$module" >> "$ROWS"
      printf '%s\n' "$module" >> "$queue"
    done
  done <<EOF
$(list_runtime_libraries)
EOF
  walk_libraries "$queue" runtime
  if [ "$found" -eq 0 ] && [ "$WITHOUT_VIPS" -eq 0 ]; then
    printf 'finding\tlibvips-missing\tno libvips 8 on this machine or in the subject; its libraries and loaders are not listed\n' >> "$FINDINGS"
  fi
}

# Print one `crate` row per Rust crate linked into filesquid-desktop, with its licence, for
# the features named by --features (default features when none are). Runs `cargo tree` in
# the workspace; a failure is a finding.
inventory_crates() {
  local listing="$WORK/crates"
  if ! list_crates > "$listing" 2> "$WORK/crates-error"; then
    printf 'finding\tcrates-unlisted\tcargo tree failed: %s\n' "$(head -n 1 "$WORK/crates-error")" >> "$FINDINGS"
    return
  fi
  sed 's/ (\*)$//' "$listing" | awk -F'|' 'NF == 2 {
    split($1, package, " ")
    licence = ($2 == "") ? "UNDECLARED" : $2
    print "crate\t" package[1] "\t" substr(package[2], 2) "\t" licence
  }' | sort -u
}

# Run `cargo tree` for filesquid-desktop in the workspace, with --features when FEATURES is
# set. Two calls rather than an optional argument array, which Bash 3.2 cannot expand empty
# under `set -u`.
list_crates() {
  if [ -n "$FEATURES" ]; then
    (cd "$WORKSPACE" && cargo tree -p filesquid-desktop -e normal --locked --prefix none \
      --features "$FEATURES" --format '{p}|{l}')
  else
    (cd "$WORKSPACE" && cargo tree -p filesquid-desktop -e normal --locked --prefix none \
      --format '{p}|{l}')
  fi
}

# Record a finding for every file of the subject, and every library or loader it reaches,
# whose file name names ImageMagick (ADR 006). The folder it is in does not count.
find_imagemagick() {
  awk -F'\t' '{
    count = split($NF, parts, "/")
    if (tolower(parts[count]) ~ /magick/) print "finding\timagemagick\t" $NF
  }' "$WORK/files" "$ROWS" >> "$FINDINGS"
}

# Print the exit status the findings call for: 2 ImageMagick, 3 libvips missing, 1 an
# incomplete inventory (walk limit, unresolved, uninspected or missing library, a folder
# find could not list, crates not listed), else 0.
exit_status() {
  if grep -q '^finding	imagemagick	' "$FINDINGS"; then echo 2; return; fi
  if grep -q '^finding	libvips-missing	' "$FINDINGS"; then echo 3; return; fi
  if grep -Eq '^finding	(limit|unresolved|uninspected|unlisted|runtime-missing|crates-unlisted)	' "$FINDINGS"; then echo 1; return; fi
  echo 0
}

# Print the subject's main executable: the first file in a `Contents/MacOS` folder of an app
# bundle, the subject itself or an app inside a mounted volume, else the first object file.
find_main_executable() {
  local bundled=""
  if [ -d "$SUBJECT_PATH" ]; then
    record_find "$SUBJECT_PATH" -maxdepth 4 -path '*/Contents/MacOS/*' -type f > "$WORK/main-listing"
    bundled=$(sort "$WORK/main-listing" | head -n 1)
  fi
  if [ -n "$bundled" ]; then
    printf '%s\n' "$bundled"
  else
    head -n 1 "$WORK/files"
  fi
}

# Print the ld.so cache (`ldconfig -p`) on Linux, or nothing on macOS or without ldconfig.
read_library_cache() {
  local tool
  [ "$PLATFORM" = "Darwin" ] && return
  for tool in ldconfig /sbin/ldconfig /usr/sbin/ldconfig; do
    if command -v "$tool" >/dev/null 2>&1; then
      "$tool" -p 2>/dev/null
      return
    fi
  done
}

# Print one `file` row per path on stdin, relative to the subject. The subject path is
# removed by parameter expansion, never put into a sed or awk program.
print_file_rows() {
  local path
  while IFS= read -r path; do
    if [ -d "$SUBJECT_PATH" ]; then
      printf 'file\t%s\n' "${path#"$SUBJECT_PATH"/}"
    else
      printf 'file\t%s\n' "$(basename "$path")"
    fi
  done
}

# Walk the libraries of the subject's files: first from the main executable, so a bundled
# library is reached through the image that loads it (its loading chain), then from every
# subject file the first walk did not reach.
walk_subject_files() {
  printf '%s\n' "$MAIN_FILE" > "$SEEN"
  printf '%s\n' "$MAIN_FILE" > "$WORK/link-queue"
  walk_libraries "$WORK/link-queue" link
  grep -Fvxf "$SEEN" "$WORK/files" > "$WORK/link-queue"
  cat "$WORK/link-queue" >> "$SEEN"
  walk_libraries "$WORK/link-queue" link
}

main() {
  parse_arguments "$@"
  SUBJECT_PATH=$(physical_path "$SUBJECT")
  WORK=$(mktemp -d "${TMPDIR:-/tmp}/filesquid-inventory.XXXXXX") || exit 1
  trap 'rm -rf "$WORK"' EXIT
  SEEN="$WORK/seen" ROWS="$WORK/rows" FINDINGS="$WORK/findings" PARENTS="$WORK/parents"
  : > "$SEEN"; : > "$ROWS"; : > "$FINDINGS"; : > "$PARENTS"
  read_library_cache > "$WORK/ldcache"
  list_subject_files > "$WORK/files"
  [ -s "$WORK/files" ] || { echo "no executable or library in: $SUBJECT" >&2; exit 1; }
  MAIN_FILE=$(find_main_executable)
  MAIN_DIR=$(dirname "$MAIN_FILE")

  printf '# FileSquid linked inventory (ADR 011 review input)\n'
  printf '# subject: %s\n# platform: %s %s\n' "$(basename "$SUBJECT_PATH")" "$PLATFORM" "$(uname -m)"
  if [ -d "$SUBJECT_PATH" ]; then
    printf '# main executable: %s\n' "${MAIN_FILE#"$SUBJECT_PATH"/}"
  else
    printf '# main executable: %s\n' "$(basename "$MAIN_FILE")"
  fi
  printf '# crate features: %s\n' "${FEATURES:-default}"
  printf '## Files scanned\n'
  print_file_rows < "$WORK/files"
  walk_subject_files
  printf '## Run-time loaded libvips\n'
  inventory_runtime_libraries
  printf '## Dynamic libraries\n'
  sort -u "$ROWS"
  if [ "$WITH_CRATES" -eq 1 ]; then
    printf '## Rust crates linked into the binary\n'
    inventory_crates
  fi
  find_imagemagick
  printf '## Findings\n'
  if [ -s "$FINDINGS" ]; then sort -u "$FINDINGS"; else printf 'finding\tnone\t-\n'; fi
  exit "$(exit_status)"
}

main "$@"
