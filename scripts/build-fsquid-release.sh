#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Peter Van Garderen
#
# SPDX-License-Identifier: MIT
#
# Local release build of `fsquid`: builds the release binary, writes its SHA-256 beside it, prints its version and checks that it runs.
#
# Usage, from the repository root:
#
#   bash scripts/build-fsquid-release.sh [--target <triple>] [--out <directory>]
#
#   --target   Rust target triple (default: the host's). The pinned toolchain
#              needs that target (`rustup target add <triple>`); a target other
#              than the host's also needs a C cross compiler and linker for it.
#              For aarch64-unknown-linux-gnu, `aarch64-linux-gnu-gcc` is used
#              when it is on PATH and no linker is configured.
#   --out      Directory the binary and its checksum are written to (default:
#              `fsquid-release` in the Cargo target directory, which Git ignores).
#
# What it writes: `<out>/fsquid-<version>-<triple>` and, beside it,
# `fsquid-<version>-<triple>.sha256` in the format `sha256sum --check` reads.
# Nothing is published and no tracked file of the repository is changed. This
# is a build step, not a gate: scripts/pre-commit.sh does not run it.
#
# The build is locked: `--locked` dependencies from Cargo.lock and the
# toolchain pinned in apps/filesquid/rust-toolchain.toml. The paths of this
# checkout and of the Cargo home are replaced in the binary
# (`--remap-path-prefix`, `-ffile-prefix-map`), so the checkout's location is
# not recorded in it.
#
# The check at the end runs the built binary: `fsquid --version` must print
# the version of filesquid-cli, and `fsquid ocfl validate --root` must accept a
# storage root made from the pinned OCFL fixtures (test data, copied to a
# temporary directory that is removed again). A binary for another machine
# type cannot run here; the script then says so and checks nothing.
#
# Exit status: 0 when the binary was built (and, on the host's target, checked);
# non-zero with a message otherwise. The Cargo run takes the shared-target lock
# of scripts/lib/cargo_shared.sh.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd -P)"
WORKSPACE="$REPO_ROOT/apps/filesquid"
FIXTURES="$WORKSPACE/crates/ocfl/tests/fixtures/ocfl/1.1/good-objects"
SCRATCH=""

# Prints the message and exits 1.
fail() {
  echo "❌ build-fsquid-release: $1" >&2
  exit 1
}

# Removes the temporary directory of the check, when one was made.
remove_scratch() {
  [ -z "$SCRATCH" ] || rm -rf "$SCRATCH"
}
trap remove_scratch EXIT

# Parses --target and --out into TARGET and OUT_DIR.
parse_arguments() {
  TARGET=""
  OUT_DIR=""
  while [ "$#" -gt 0 ]; do
    case "$1" in
      --target)
        [ "$#" -ge 2 ] || fail "--target requires a value"
        TARGET="$2"
        shift 2
        ;;
      --out)
        [ "$#" -ge 2 ] || fail "--out requires a value"
        OUT_DIR="$2"
        shift 2
        ;;
      *)
        fail "unknown argument: $1 (usage: bash scripts/build-fsquid-release.sh [--target <triple>] [--out <directory>])"
        ;;
    esac
  done
}

# Prints the host's target triple, read from the pinned toolchain.
host_triple() {
  rustc -vV | sed -n 's/^host: //p'
}

# Prints the version of filesquid-cli, read from its manifest.
cli_version() {
  sed -n 's/^version = "\(.*\)"$/\1/p' "$WORKSPACE/crates/cli/Cargo.toml" | head -n 1
}

# Prints the SHA-256 of the file $1 as lower-case hex.
sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | cut -d ' ' -f 1
  else
    fail "neither sha256sum nor shasum is installed"
  fi
}

# Sets the cross linker and C compiler for an arm64 Linux build on another
# host, unless the caller configured them.
configure_cross_tools() {
  [ "$TARGET" = "aarch64-unknown-linux-gnu" ] || return 0
  [ "$TARGET" != "$HOST" ] || return 0
  command -v aarch64-linux-gnu-gcc >/dev/null 2>&1 || return 0
  export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER="${CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER:-aarch64-linux-gnu-gcc}"
  export CC_aarch64_unknown_linux_gnu="${CC_aarch64_unknown_linux_gnu:-aarch64-linux-gnu-gcc}"
}

# Builds the release binary for TARGET under the shared-target lock.
build_binary() {
  local cargo_home="${CARGO_HOME:-$HOME/.cargo}"
  export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }--remap-path-prefix=$REPO_ROOT=/filesquid --remap-path-prefix=$cargo_home=/cargo"
  # The C sources Cargo builds (SQLite) take the same replacement.
  export CFLAGS="${CFLAGS:+$CFLAGS }-ffile-prefix-map=$REPO_ROOT=/filesquid -ffile-prefix-map=$cargo_home=/cargo"
  cargo_locked build --release --locked -p filesquid-cli --bin fsquid --target "$TARGET"
}

# Prints the directory Cargo builds into.
target_dir() {
  local dir="${CARGO_TARGET_DIR:-${CARGO_BUILD_TARGET_DIR:-target}}"
  case "$dir" in
    /*) printf '%s\n' "$dir" ;;
    *) printf '%s\n' "$WORKSPACE/$dir" ;;
  esac
}

# Copies the built binary to OUT_DIR as ARTIFACT and writes its checksum file.
write_artifact() {
  local built
  built="$(target_dir)/$TARGET/release/fsquid"
  [ -f "$built" ] || fail "the build left no binary at $built"
  mkdir -p "$OUT_DIR"
  ARTIFACT="$OUT_DIR/fsquid-$VERSION-$TARGET"
  cp "$built" "$ARTIFACT"
  chmod 755 "$ARTIFACT"
  SHA256="$(sha256_of "$ARTIFACT")"
  [ -n "$SHA256" ] || fail "no SHA-256 was computed for $ARTIFACT"
  printf '%s  %s\n' "$SHA256" "fsquid-$VERSION-$TARGET" > "$ARTIFACT.sha256"
}

# Runs the built binary: its version, and a validation of a storage root made
# from the pinned fixtures.
check_binary() {
  local printed report
  [ -d "$FIXTURES" ] || fail "the pinned OCFL fixtures are missing at $FIXTURES"
  SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/fsquid-release-check.XXXXXX")" || fail "cannot create a temporary directory"
  printed="$("$ARTIFACT" --version)" || fail "$ARTIFACT --version failed"
  [ "$printed" = "fsquid $VERSION" ] || fail "$ARTIFACT --version printed '$printed', expected 'fsquid $VERSION'"
  mkdir -p "$SCRATCH/root" "$SCRATCH/data"
  cp -R "$FIXTURES"/. "$SCRATCH/root/"
  printf 'ocfl_1.1\n' > "$SCRATCH/root/0=ocfl_1.1"
  report="$(FILESQUID_DATA_DIR="$SCRATCH/data" "$ARTIFACT" ocfl validate --root "$SCRATCH/root")" \
    || fail "$ARTIFACT ocfl validate --root refused the fixture storage root: $report"
  case "$report" in
    *"objects, 0 invalid") ;;
    *) fail "$ARTIFACT ocfl validate --root did not report every object valid: $report" ;;
  esac
  echo "✅ Checked: fsquid --version, and fsquid ocfl validate --root on the fixture storage root ($(printf '%s\n' "$report" | tail -n 1))"
}

parse_arguments "$@"
# shellcheck source=scripts/lib/cargo_shared.sh
. "$REPO_ROOT/scripts/lib/cargo_shared.sh"
cd "$WORKSPACE"
HOST="$(host_triple)"
[ -n "$HOST" ] || fail "rustc did not name the host's target triple"
TARGET="${TARGET:-$HOST}"
VERSION="$(cli_version)"
[ -n "$VERSION" ] || fail "no version found in crates/cli/Cargo.toml"
OUT_DIR="${OUT_DIR:-$(target_dir)/fsquid-release}"

echo "Building fsquid $VERSION for $TARGET (release, locked)..."
configure_cross_tools
build_binary
write_artifact
if [ "$TARGET" = "$HOST" ]; then
  check_binary
else
  echo "⚠️  Not checked: a $TARGET binary does not run on this $HOST host. Run 'fsquid --version' and 'fsquid ocfl validate' on the target machine."
fi
echo "fsquid $VERSION"
echo "Binary: $ARTIFACT"
echo "SHA-256: $SHA256  ($ARTIFACT.sha256)"
