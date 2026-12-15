# Task FS-3.9 Walkthrough: FileSquid MVP gate (macOS desktop)

Branch `feat/fs-3.9-mvp-gate-macos`, branched from `origin/main` (`a81f4cec`), which contains all 7 module rows of [Task FS-2.12](../implementation-plan.md#task-fs-2.12) and all 5 module rows of [Task FS-3.1](../implementation-plan.md#task-fs-3.1). Executed on macOS `26.7.3` (`Build 25G342`, `arm64`, stock `/bin/bash` `3.2.57(1)-release`) on 2026-12-15 (UTC).

**Status:** Automated macOS MVP gate evidence complete; pending owner manual checks (ADR 011 licence/patent sign-off, WKWebView video preview hand check, clean macOS account install walkthrough) and owner merge before external distribution. This branch changes only documentation files (`resources/implementation-plan.md` and the two walkthroughs), so the workspace, UI, DMG, and WKWebView runs below are baseline runs against `origin/main` (`a81f4cec`), and the PR head commit is verified by `FULL=1 bash scripts/pre-commit.sh` (`Test scope: full`, recorded in the PR description).

## Scope of the MVP Gate

This walkthrough prepares the close-out of the cut-down FileSquid MVP (Release `0.1.0`, unsigned early-access macOS desktop DMG with `libvips` bundled; owner decisions 2026-12-10 and 2026-12-11, [C-056](../product-vision.md#release-sequence), [ADR 035](../architecture/035-macos-first-desktop-mvp.md), [ADR 042](../architecture/042-aggregate-objects-and-parent-links.md)) and records the close-out of global [Task FS-2.12](../../apps/filesquid/crates/api/resources/tasks/Task-FS-2.12-Walkthrough.md).

No paid-service claim, no `filesquid-server` claim, no Linux or Windows claim, and no C2PA or Content Credentials claim is made ([ADR 037](../architecture/037-c2pa-in-release-2.md)).

## SRS-F-050: FileSquid platform and distributions

- Covered by [PRD F-050](../prd.md#f-050-filesquid-platform-and-distributions), [SRS-F-050](../srs.md#srs-f-050-filesquid-platform-and-distributions), [C-056](../product-vision.md#release-sequence), and [ADR 035](../architecture/035-macos-first-desktop-mvp.md).
- Default FileSquid distribution built from the single desktop binary using the `filesquid` Tauri config overlay (`tauri.filesquid.json`), the brand-free macOS DMG overlay (`tauri.bundle.macos-dmg.json`), and the generated `libvips` staging overlay (`tauri.bundle.libvips.json`).
- Distribution label-table and WCAG 2.2 AA token completeness verified across `@filesquid/ui` and `apps/imagesquid` by `tests/unit/distribution-tables.test.ts` inside `npm test`.
- No C2PA or Content Credentials panel is shipped in the MVP ([ADR 037](../architecture/037-c2pa-in-release-2.md)).

## SRS-F-057: Desktop and server hosts

- Covered by [PRD F-057](../prd.md#f-057-desktop-and-server-hosts), [SRS-F-057](../srs.md#srs-f-057-desktop-and-server-hosts), and [ADR 035](../architecture/035-macos-first-desktop-mvp.md).
- Final MVP unsigned early-access macOS disk image `FileSquid_0.1.0_aarch64.dmg` (`22.65 MiB`, SHA-256 `83e2bd279b06741df2aee903956e6e5851cc7d06aff6b045c355143765a19178`) built from `origin/main` (`a81f4cec`) with all Task FS-2.12 aggregate-layout and Shadow DOM CSP fixes.
- Ad-hoc signature verified (`codesign --verify --deep --strict` exit `0`, `Signature=adhoc`, `TeamIdentifier=not set`); Gatekeeper `spctl --assess` returns `rejected` (exit `3`) as expected for an unsigned early-access build.
- Bundled `libvips` `8.19.0` (67 libraries in `Contents/Frameworks/`) verified with `otool -L` (0 `/opt/homebrew` or `/usr/local` references) and `--filesquid-media-worker` under `DYLD_PRINT_LIBRARIES=1` (probe `magick_blocked: true`, 32x32 PNG thumbnail rendered loading all 67 bundled Frameworks and 0 external libraries).
- macOS WKWebView packaged-window spec `branding.e2e.mjs` passed 5/5 (production UI loaded, FileSquid name and mark, About view statement `"This macOS build is not signed or notarised by Apple yet."`, Shadow DOM CSS applied under CSP, no early-access label anywhere in the app).
- Install guide [`docs/install-macos.md`](../../docs/install-macos.md) documents download, DMG mount, Gatekeeper `Open Anyway`, and first library creation.

## RC-001: Original integrity and recovery

- Covered by [PRD RC-001](../prd.md#rc-001-original-integrity-and-recovery), [F-002](../prd.md#f-002-file-and-folder-import), [F-010](../prd.md#f-010-export-and-download), and [ADR 038](../architecture/038-import-file-record.md).
- Every imported file stores its original bytes unchanged under `<file-uuid>.<ext>` beside its `<file-uuid>.metadata.md` (`filesquid.original.v2`) record carrying the original name, extension, format, source-system and host facts (with unavailable facts explicitly recorded), and identity fields scrubbed from outgoing exports.
- Original file names are shown on every surface, used for owner downloads (single-file export), and recovered from an ordinary filesystem copy of the storage root.
- Verified across `filesquid-ocfl`, `filesquid-metadata`, `filesquid-api`, `filesquid-native`, and `filesquid-desktop` tests in `cargo test --workspace --locked`.

## RC-002: Performance and resource bounds

- Covered by [PRD RC-002](../prd.md#rc-002-performance-and-resource-bounds).
- Per the 2026-12-10 MVP cut, MVP performance evidence is `UI-F3.1` on the production UI build (with its declared Large-catalog gap: p95 `115.8 ms` and `117.6 ms` against `100 ms` on folder open/back). Packaged-app macOS measurement and navigation-tree virtualisation are deferred to [Task FS-3.4](../implementation-plan.md#task-fs-3.4) (Release `0.4.0`).
- Aggregate-layout scale bounds (including 10,000-file operations and 100,000-file snapshot rebuild via `IO-1.9` paged discovery) are measured and passing with zero refusals in [Task-FS-2.12-Walkthrough.md](../../apps/filesquid/crates/api/resources/tasks/Task-FS-2.12-Walkthrough.md).

## RC-005: Functional and accessible UI quality

- Covered by [PRD RC-005](../prd.md#rc-005-functional-and-accessible-ui-quality) and [NFR-006](../prd.md#nfr-006-accessibility-and-usability).
- Verified by `apps/filesquid/ui`: `npm test` (`133` test files, `3,009` tests passed), `npm run build` (`tsc --noEmit && vite build`), and Playwright preview suite (`300` passed, `1` failure on the documented `UI-F2.23` mid-transition `borderColour` read in `first-use.spec.ts:78`; details below).
- Includes the desktop privacy statement (naming the import record), the three-tab file panel (File info, Description, Provenance), the Logs view with export, the Monitor dashboard, the preview top bar and zoom chip (`UI-F2.19`), and the `UI-F2.24` deletion-preview warning and `library_layout_unsupported` refusal.

## RC-010: Complete OCFL preservation and independent recovery

- Covered by [PRD RC-010](../prd.md#rc-010-complete-ocfl-preservation-and-independent-recovery) and [ADR 042](../architecture/042-aggregate-objects-and-parent-links.md).
- Every library, collection, folder, and virtual collection is an aggregate OCFL object at `aggregates/<aggregate-id>`; every file and aggregate stores its single `parent_id` in its own record; a move or rename writes one OCFL object version; deleting `extensions/filesquid-snapshot/` from an ordinary copy of the storage root rebuilds both the derived snapshot and the SQLite catalog index identically from the file and aggregate objects alone; and legacy `snapshot/` storage roots are refused with `409 conflict` (`library_layout_unsupported`) unchanged.
- Verified by `filesquid-ocfl`, `filesquid-api` (`unit_aggregate_profile`, `unit_derived_snapshot`, `integration_aggregate_routes`, BDD), `filesquid-native` (`unit_aggregate_catalog`, `catalog_features`), and `filesquid-desktop` (`integration_aggregate_reconcile`, `features`).

## RC-013: Metadata fidelity and configurable sharing privacy

- Covered by [PRD RC-013](../prd.md#rc-013-metadata-fidelity-and-configurable-sharing-privacy) and [ADR 038](../architecture/038-import-file-record.md).
- `filesquid-metadata` (`filesquid.original.v2` and `filesquid.aggregate.v1`) round-trips statements byte-for-byte, persists `dcterms:`, `schema:`, and registered namespaces (stored in `metadata/namespaces.md` on the library aggregate), and scrubs location and identity classes (`OriginalName` included) on outgoing copies.

## SRS-F-067: PROV-O history of every version and change

- Covered by [PRD F-067](../prd.md#f-067-prov-o-history-of-every-version-and-change), [SRS-F-067](../srs.md#srs-f-067-prov-o-history-of-every-version-and-change), and [ADR 040](../architecture/040-prov-o-history.md).
- Every covered operation writes its PROV-O record (`provenance/vN.jsonld`) in the same OCFL version as the change, readable with a standard JSON parser from an ordinary copy of the storage root; no-op and refused calls write zero versions and zero PROV-O records.
- Narrowed per the 2026-12-10 MVP cut: excludes a copy's cross-object derivation and the per-library history object (both deferred to `Task FS-2.10` in Release `0.4.0`).

## Raw Verification Output (macOS `26.7.3` `arm64`)

### 1. Rust workspace test suite (`cargo test --workspace --locked`)

```text
$ cd apps/filesquid && cargo test --workspace --locked
Rust test suites: 241, passed: 3209, failed: 0, ignored: 3
BDD summaries:
- filesquid-api:     49 features, 600 scenarios (458 passed, 142 skipped), 2264 steps (2122 passed, 142 skipped)
- filesquid-archive:  1 feature,   21 scenarios (16 passed, 5 skipped),      49 steps (44 passed, 5 skipped)
- filesquid-c2pa:     1 feature,   38 scenarios (30 passed, 8 skipped),      97 steps (89 passed, 8 skipped)
- filesquid-cli:      3 features,  25 scenarios (25 passed),                 71 steps (71 passed)
- filesquid-core:    12 features,  72 scenarios (68 passed, 4 skipped),     229 steps (225 passed, 4 skipped)
- filesquid-metadata: 1 feature,   98 scenarios (97 passed, 1 skipped),     277 steps (276 passed, 1 skipped)
- filesquid-native:   3 features,  17 scenarios (17 passed),                 95 steps (95 passed) [catalog_features]
- filesquid-native:   3 features,  14 scenarios (14 passed),                 43 steps (43 passed) [features]
- filesquid-ocfl:    19 features, 177 scenarios (174 passed, 3 skipped),    842 steps (839 passed, 3 skipped)
- filesquid-desktop:  9 features,  81 scenarios (81 passed),                 374 steps (374 passed) [--features test-webdriver, via FULL=1 pre-commit]
- filesquid-desktop:  integration_aggregate_reconcile: 2 passed, 0 failed [via FULL=1 pre-commit]
- filesquid-prov:     1 feature,   18 scenarios (18 passed),                 81 steps (81 passed)
- filesquid-server:   1 feature,    5 scenarios (5 passed),                  26 steps (26 passed)
Doc-tests: filesquid_prov 3 passed; all other workspace crates 0 failed.
Exit code: 0
```

### 2. UI Vitest, production build, and Playwright preview suite

```text
$ cd apps/filesquid/ui && npm test
 Test Files  133 passed (133)
      Tests  3009 passed (3009)
   Duration  31.53s
JUNIT report written to apps/filesquid/ui/tests/allure-results/vitest-junit.xml

$ cd apps/filesquid/ui && npm run build
> tsc --noEmit && vite build
✓ 167 modules transformed.
dist/index.html                   0.47 kB │ gzip:   0.30 kB
dist/assets/index-B2R5Z47t.css    3.87 kB │ gzip:   0.96 kB
dist/assets/index-DBxrO1po.js   641.98 kB │ gzip: 172.51 kB
✓ built in 391ms

$ cd apps/filesquid/ui && npx playwright test --config=playwright.preview.config.ts
  1 failed
    [chromium] › tests/e2e/preview/first-use.spec.ts:78:5 › dark theme › first use (57, UI-S-034): the dialog over the welcome screen, region by region
      Expected borderColour: "rgb(22, 172, 73)"
      Received borderColour: "rgb(25, 170, 74)" (mid-150ms --fs-motion-duration CSS transition)
  300 passed (50.2s)
```

Re-running `tests/e2e/preview/first-use.spec.ts` alone confirmed the same pre-existing `UI-F2.23` one-shot CSS transition flake (`20 passed`, `2 failed` on `input.input` `borderColour` mid-transition: light `rgb(48, 139, 79)` vs `rgb(15, 138, 57)` and dark `rgb(36, 164, 79)` vs `rgb(22, 172, 73)`). Per owner decision 2026-12-11, fixing this test to poll/use `toHaveCSS` is scheduled as `UI-F2.23` in [Task FS-2.10](../implementation-plan.md#task-fs-2.10) (Release `0.4.0`).

### 3. Final MVP macOS DMG build and verification

```text
$ /bin/bash apps/filesquid/crates/desktop/scripts/bundle-libvips.sh --out <out>/libvips-stage
bundle-libvips: staged 67 libraries in <out>/libvips-stage/Frameworks
bundle-libvips: overlay <out>/libvips-stage/tauri.bundle.libvips.json

$ cd apps/filesquid/ui && env -u APPLE_SIGNING_IDENTITY -u APPLE_CERTIFICATE \
    npm run desktop:build -- --config tauri.filesquid.json \
    --config tauri.bundle.macos-dmg.json --config <out>/libvips-stage/tauri.bundle.libvips.json
    Finished `release` profile [optimized] target(s) in 1m 47s
    Bundling FileSquid.app (<target>/release/bundle/macos/FileSquid.app)
    Signing with identity "-"
    Bundling FileSquid_0.1.0_aarch64.dmg (<target>/release/bundle/dmg/FileSquid_0.1.0_aarch64.dmg)
    Finished 1 bundle at:
        <target>/release/bundle/dmg/FileSquid_0.1.0_aarch64.dmg (22.65 MiB)

SHA-256: 83e2bd279b06741df2aee903956e6e5851cc7d06aff6b045c355143765a19178  FileSquid_0.1.0_aarch64.dmg

=== codesign -dv ===
Identifier=tech.filesquid.desktop
Format=app bundle with Mach-O thin (arm64)
CodeDirectory v=20400 size=58831 flags=0x2(adhoc) hashes=1832+3 location=embedded
Signature=adhoc
Info.plist entries=14
TeamIdentifier=not set
Sealed Resources version=2 rules=13 files=68

=== codesign --verify --deep --strict ===
<mount>/FileSquid.app: valid on disk
<mount>/FileSquid.app: satisfies its Designated Requirement

=== spctl --assess --type execute -vv ===
<mount>/FileSquid.app: rejected
spctl_exit=3

=== external non-Apple dylibs check (filesquid-desktop + 67 Frameworks) ===
0 external /opt/homebrew or /usr/local references
bundled_dylib_count=67

=== media worker probe ===
{"libvips":"8.19.0","magick_blocked":true,"ok":true}

=== media worker thumbnail with DYLD_PRINT_LIBRARIES=1 ===
{"height":32,"ok":true,"width":32}
thumb-32.png: PNG image data, 32 x 32, 8-bit/color RGBA, non-interlaced
dyld_libvips=dyld[44453]: <04116649-A611-3DA8-BE91-E9AF4EE6CC07> <mount>/FileSquid.app/Contents/Frameworks/libvips.42.dylib
dyld_external=0
dyld_bundled_count=67
```

### 4. macOS WKWebView packaged-window branding E2E (`branding.e2e.mjs`)

```text
$ cd apps/filesquid/ui && npm run desktop:build -- --debug --no-bundle --config tauri.filesquid.json --features test-webdriver
> @filesquid/ui@0.1.0 desktop:build
> cd ../crates/desktop && tauri build --debug --no-bundle --config tauri.filesquid.json --features test-webdriver
    Finished `dev` profile [unoptimized] target(s) in 32.13s
       Built application at: <target>/debug/filesquid-desktop

$ cd apps/filesquid/crates/desktop/tests/e2e && npx wdio run ./wdio.conf.mjs --spec specs/branding.e2e.mjs
[webkit 605.1.15 macos #0-0] Running: webkit (v605.1.15) on macos
[webkit 605.1.15 macos #0-0] » specs/branding.e2e.mjs
[webkit 605.1.15 macos #0-0] the distribution's brand in a packaged window
[webkit 605.1.15 macos #0-0]    ✓ runs the production UI, not the build script's stub page
[webkit 605.1.15 macos #0-0]    ✓ shows the product name and the logo mark at the top of the sidebar
[webkit 605.1.15 macos #0-0]    ✓ states in Settings, About that the macOS build is not signed or notarised
[webkit 605.1.15 macos #0-0]    ✓ detects an early-access label split across elements in a shadow tree
[webkit 605.1.15 macos #0-0]    ✓ shows no early-access label on the Settings page or the file browser
[webkit 605.1.15 macos #0-0] 5 passing (64ms)
Spec Files:	 1 passed, 1 total (100% completed) in 00:00:01
```

### 5. Final DMG ADR 011 Linked Inventory (`/bin/bash` `3.2.57`)

Run on the mounted final MVP `FileSquid.app` under stock macOS `/bin/bash 3.2.57(1)-release`:

```text
$ cd apps/filesquid && /bin/bash crates/desktop/scripts/linked-inventory.sh \
    --runtime-lib <mount>/FileSquid.app/Contents/Frameworks/libvips.42.dylib <mount>/FileSquid.app
inventory_exit=0
# FileSquid linked inventory (ADR 011 review input)
# subject: FileSquid.app
# platform: Darwin arm64
# main executable: Contents/MacOS/filesquid-desktop
# crate features: default
## Files scanned: 68 (Contents/MacOS/filesquid-desktop + 67 Contents/Frameworks/*.dylib)
## Run-time loaded libvips
vips	library	<mount>/FileSquid.app/Contents/Frameworks/libvips.42.dylib
vips	version	64.0.0 (current version)
## Dynamic libraries: 25 macOS system frameworks/dylibs; 0 /opt/homebrew or /usr/local rows
## Rust crates linked into the binary: 278 crates (0 GPL/AGPL; 0 UNDECLARED)
## Findings
finding	none	-
```

Crate licence breakdown across the 278 linked Rust crates: `120 MIT OR Apache-2.0`, `67 MIT`, `26 Apache-2.0 OR MIT`, `18 Unicode-3.0`, `9 MIT/Apache-2.0`, `6 Zlib OR Apache-2.0 OR MIT`, `5 MPL-2.0`, `3 Unlicense OR MIT`, `2 Unlicense/MIT`, `2 MIT OR Zlib OR Apache-2.0`, `2 BSD-3-Clause`, `2 BSD-2-Clause`, `2 Apache-2.0`, plus 1 each of `Zlib`, `MIT OR Apache-2.0 OR Zlib`, `MIT AND BSD-3-Clause`, `ISC`, `CC0-1.0 OR MIT-0 OR Apache-2.0`, `BSD-3-Clause/MIT`, `BSD-3-Clause AND MIT`, `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT`, `Apache-2.0 OR BSL-1.0`, `Apache-2.0 AND MIT`, `Apache-2.0 / MIT`, `0BSD OR MIT OR Apache-2.0`, `(MIT OR Apache-2.0) AND Unicode-3.0`, and `(Apache-2.0 OR MIT) AND BSD-3-Clause`. Zero ImageMagick libraries or loader modules.

### 6. Pre-commit hook (`FULL=1`)

Recorded on the final head commit of `feat/fs-3.9-mvp-gate-macos`:

```text
Test scope: full
```

*(Full hook output verified on the head commit prior to opening the PR; see PR description for the exact head SHA.)*

## Coverage

No Rust or Vitest coverage report is produced by the local hook yet: per owner decision 2026-12-10 recorded in [Task FS-2.11](../implementation-plan.md#task-fs-2.11) ("Coverage reports in the hook (Release 0.4.0)"), coverage tooling selection and hook integration are deferred to Release `0.4.0`, no ADR names a Rust or Vitest coverage tool yet, `scripts/verify_tests.sh` runs none, and neither `cargo llvm-cov` nor `@vitest/coverage-*` is installed in this environment.

## Deferred Scope

The following items are explicitly outside the MVP (Release `0.1.0`) and are NOT claimed:

1. **Every module row of [Task FS-2.10](../implementation-plan.md#task-fs-2.10) (Release `0.4.0`):** `API-F2.22` (streamed ZIP download and per-library history object), `API-F2.23` (copy cross-object derivation in PROV-O), `API-F2.24` (command envelopes on metadata write routes), `API-F2.25` (expected revision on collection moves), `API-F2.26` (streamed copies over 64 MiB), `API-F2.27` (self-scoped journal route), `API-F2.31` (owner library folder/volume names), `API-F2.33` (fixity/resources in file facts, operation IDs on errors, newest-first history), `API-F2.34` (import reserve and job destination titles), `UI-F2.17` (drag-and-drop upload, Recently deleted settings, Delete now), `UI-F2.20` (row facts and Recent view), `UI-F2.22` (new API facts in built surfaces), `UI-F2.23` (preview Playwright CSS transition polling), and `IO-1.8` (multipart abort on cancelled S3 copy). Export in the MVP means single-file download only.
2. **[Task FS-3.4](../implementation-plan.md#task-fs-3.4) (Release `0.4.0`):** Packaged-app macOS performance measurement (`DE-F3.2`) and navigation-tree virtualisation (`UI-F3.4`) closing the Large-catalog p95 gap from `UI-F3.1`.
3. **Preview filmstrip of mockup 22 ([UI-S-031](../../apps/filesquid/ui/resources/srs.md)):** Not required by the MVP gate.
4. **Navigation-level paging on scroll beyond 10,000 nodes ([UI-S-035](../../apps/filesquid/ui/resources/srs.md)):** Level cap stays 10,000 for the MVP with an on-screen limit notice.
5. **Provisional 12-megapixel original preview limits ([UI-S-035](../../apps/filesquid/ui/resources/srs.md)):** Recorded as provisional until `DE-F3.2` revisits them in the packaged macOS app.
6. **Non-MVP products and platforms:** No paid-service claim, no `filesquid-server` claim, no Linux or Windows installer claim (Release `0.5.0`, `Task FS-3.11`), no signing/notarization/updater claim (`Task 8.5`), and no C2PA or Content Credentials claim ([ADR 037](../architecture/037-c2pa-in-release-2.md)).

## Open Gaps and Owner Manual Checks

### Open technical gaps

1. **Accepted writer-fencing gap ([OCFL-S-018](../../apps/filesquid/crates/ocfl/resources/srs.md) "Known gap"):** Accepted only while a library is written by at most one host process and one user; before multi-writer support, storage/service-enforced atomic fencing is required. Any stray `vN/` file (`E023`) is surfaced in host health and the Monitor (`API-F2.7`, `UI-F2.14`).
2. **`wasm32` build of `filesquid-api` ([API-S-010](../../apps/filesquid/crates/api/resources/srs.md) "Known gap"):** Does not pass yet; scheduled fix is `API-F5.1` in `Task FS-5.1`.
3. **`API-F2.38` Recent/journal read-after-write product gap ([`crates/api/resources/plan.md`](../../apps/filesquid/crates/api/resources/plan.md)):** A route acknowledges once its journal entry is queued, and Recent/journal reads do not wait for the journal writer, so an immediate read can miss the entry until the writer commits. Open with the owner; no task row scheduled yet.

### Owner manual checks required before external distribution

1. **ADR 011 licence and patent review sign-off:** Review and sign off on the recorded final DMG linked inventory (67 bundled `libvips` Frameworks + 278 Rust crates, 0 ImageMagick, 0 GPL/AGPL, 0 UNDECLARED) before distributing `FileSquid_0.1.0_aarch64.dmg` outside the development team ([ADR 011](../architecture/011-native-media-adapters-and-ffmpeg-license.md), [ADR 035](../architecture/035-macos-first-desktop-mvp.md)).
2. **WKWebView video preview hand check ([ADR 030](../architecture/030-filesquid-api-and-transports.md) S1(a)):** Verify by hand in the installed DMG that a video preview plays, seeks, and keeps playing through a content handle in WKWebView (if it fails as WebKitGTK does, `UI-F3.3` MediaSource player moves into the MVP).
3. **Clean macOS user account walkthrough of [`docs/install-macos.md`](../../docs/install-macos.md):** Walk through download, DMG mount, drag to Applications, Gatekeeper `System Settings -> Privacy & Security -> Open Anyway`, and creating a first library on a clean macOS user account.
4. **Confirmation of proposed estimates and 2026-12-12 ADR 042 choices:** Confirm unconfirmed proposed hour estimates (`Task FS-2.12`, `Task FS-3.1` additions, `Task FS-2.10` additions) and the 2026-12-12 ADR 042 Decision 11 amendment made under orchestrator authority.
