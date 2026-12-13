#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Peter Van Garderen
#
# SPDX-License-Identifier: MIT
#
# Archive layer isolation: only native `fsquid` builds link `filesquid-archive`.
#
# The archive layer crate (ADR 043) ships in the one `fsquid` binary and nowhere
# else. This gate reads the manifests of the FileSquid Cargo workspace, without
# building anything, and fails when a module crate, `filesquid-server` or
# `filesquid-desktop` depends on `filesquid-archive` (directly, as an optional,
# build or dev dependency, under another name, or through another crate), or
# when `filesquid-cli` declares it outside the Linux and macOS target table, so
# that a wasm32 or Windows build would link it (SRS-F-068, AR-S-002).
#
# It first runs the tests of the check (scripts/lib/test_archive_isolation.py),
# which build throwaway workspaces under TMPDIR and prove that each forbidden
# edge fails, then the check itself on apps/filesquid. Needs python3 (3.11 or
# later, for tomllib); no Cargo command runs.
#
# Usage: ./scripts/verify_archive_isolation.sh   (from the repository root)
# Exit code 0 when the graph is allowed, 1 otherwise; each problem names its fix.

echo "Starting Archive Layer Isolation Validation..."

if ! python3 -c 'import sys; sys.exit(sys.version_info < (3, 11))'; then
  echo "🚨 VALIDATION FAILED: python3 3.11 or later is required for tomllib."
  exit 1
fi

if ! python3 scripts/lib/test_archive_isolation.py; then
  echo "🚨 VALIDATION FAILED: the tests of the archive isolation check failed (scripts/lib/test_archive_isolation.py)."
  exit 1
fi

if ! python3 scripts/lib/archive_isolation.py; then
  echo ""
  echo "🚨 VALIDATION FAILED: the archive layer isolation check found a problem. Fix each problem printed above; only filesquid-cli may depend on filesquid-archive, in its Linux and macOS target table."
  exit 1
fi

echo "✅ Archive layer isolation validation passed."
exit 0
