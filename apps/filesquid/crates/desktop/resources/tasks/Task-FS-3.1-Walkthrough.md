# Task FS-3.1 Walkthrough: macOS desktop installer (early access)

Branch `feat/de-f3.1-macos-dmg-overlay`. Global [Task FS-3.1](../../../../../../resources/implementation-plan.md#task-fs-3.1).

**Status: Done (2026-12-13).** Every module row dispatched by Task FS-3.1 is complete and verified on macOS `26.7.3` (`arm64`, `/bin/bash` `3.2.57`).

## Dispatched rows

| Row | Summary | Walkthrough |
|---|---|---|
| `DE-F3.1` | macOS early-access `.dmg`, `filesquid` Tauri overlay, bundled `libvips` (67 Frameworks, 0 ImageMagick), ad-hoc signature, ADR 011 linked inventory, Shadow DOM CSP `style-src` fix, WKWebView branding & CSS test, and macOS install guide | [`Task-DE-F3.1-Walkthrough.md`](./Task-DE-F3.1-Walkthrough.md) |
| `DE-F3.5` | Fixed flaky import retry test (`a_failed_file_keeps_its_code_and_is_retried_alone_after_a_restart`) | [`Task-DE-F3.5-Walkthrough.md`](./Task-DE-F3.5-Walkthrough.md) |
| `DE-F3.6` | Fixed flaky event resync BDD scenario | [`Task-DE-F3.6-Walkthrough.md`](./Task-DE-F3.6-Walkthrough.md) |
| `DE-F3.7` | Made desktop import tests independent of temp-volume free space | [`Task-DE-F3.7-Walkthrough.md`](./Task-DE-F3.7-Walkthrough.md) |
| `API-F2.38` | Fixed flaky Recent row-facts test in `filesquid-api` | [`Task-API-F2.38-Walkthrough.md`](../../../api/resources/tasks/Task-API-F2.38-Walkthrough.md) |

## DE-S-007: One desktop binary MUST serve every distribution through a Tauri config overlay (product name, identifier, icons, UI directory)

- Verified on macOS with `tauri.filesquid.json`, `tauri.bundle.macos-dmg.json`, and the generated `tauri.bundle.libvips.json` overlay, producing `FileSquid_0.1.0_aarch64.dmg` (22.39 MiB).
- Verified in a packaged macOS WKWebView window (`branding.e2e.mjs`, 5 passing in 114 ms): product name `FileSquid`, logo mark, Shadow DOM CSS (`display: flex` on `.brand`), About statement `"This macOS build is not signed or notarised by Apple yet."`, and zero `"early access"` labels.

## ADR 035 Decision 3 & Decision 5: Unsigned early-access DMG, install guide, and ADR 011 linked inventory

- Install guide published at [`docs/install-macos.md`](../../../../../../docs/install-macos.md) (linked from [`docs/README.md`](../../../../../../docs/README.md)).
- `codesign --verify --deep --strict --verbose=2 FileSquid.app`: exit 0 (`valid on disk`, `satisfies its Designated Requirement`, `Signature=adhoc`, `TeamIdentifier=not set`).
- `spctl --assess --type execute -vv FileSquid.app`: `rejected` (exit 3, expected for unsigned early-access build).
- Bundled `libvips` `8.19.0` worker (`--filesquid-media-worker` with `DYLD_PRINT_LIBRARIES=1`): loaded all 67 Frameworks from `FileSquid.app/Contents/Frameworks/` and 0 from `/opt/homebrew` or `/usr/local`, `magick_blocked: true`, resized PNG to 32x32.
- Linked inventory (`linked-inventory.sh` under macOS `/bin/bash` 3.2.57): exit 0, `finding none -`, 68 scanned object files, 25 macOS system libraries, 0 Homebrew references, 278 default-feature Rust crates (0 GPL, 0 UNDECLARED). Ready for the owner's ADR 011 counsel review before external distribution.

## Hook

`FULL=1 bash scripts/pre-commit.sh` gate summary from commit `dbe5a797` (raw gate pass lines; full Rust/UI test logs exceed 1.4 MB and are summarized by gate; the final head-commit `FULL=1` summary line is recorded in the pull request):

```text
changed_scope: full (FULL=1 is set)
✅ Branch Validation passed.
🚀 VALIDATION PASSED: All modules maintain strict port isolation.
✅ Document Sync Validation passed.
✅ Traceability Validation passed: 102 PRD requirements, 91 resolved SRS references.
✅ Portable Documentation validation passed.
✅ Workspace Boundary validation passed.
✅ Archive layer isolation validation passed.
✅ Logging rule validation passed.
✅ Format validation passed.
✅ Documentation validation passed.
✅ Change scope validation passed (181 assertions).
ℹ️  Test scope: full
 Test Files  131 passed (131)
      Tests  2982 passed (2982)
✅ Vitest passed (39s).
✅ Lint and test validation passed (test scope: full).
✅ All Pre-Commit Hooks Passed! Test scope: full (844s)
```
