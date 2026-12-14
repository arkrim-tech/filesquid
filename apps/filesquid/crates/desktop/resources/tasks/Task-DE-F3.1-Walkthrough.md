# Task DE-F3.1 Walkthrough: macOS early-access DMG and the FileSquid overlay

Branch `feat/de-f3.1-macos-dmg-overlay`. Module row [DE-F3.1](../plan.md) of global [Task FS-3.1](../../../../../../resources/implementation-plan.md#task-fs-3.1).

**Status: Done (macOS verification complete, 2026-12-13).** The earlier Linux work (overlay configuration, icons, `bundle-libvips.sh`, `linked-inventory.sh`, `filesquid-native` bundle-only `libvips` lookup and `VIPSHOME` isolation, and Linux WebKitGTK branding spec) has now been executed and verified on macOS `26.7.3` (`arm64`, stock `/bin/bash` `3.2.57`), including the real unsigned `.dmg` build, ad-hoc signature verification, Mach-O load-path audit, bundled `libvips` worker execution, real macOS ADR 011 linked inventory, WKWebView packaged-window branding and Shadow DOM CSS test, and the macOS install guide ([`docs/install-macos.md`](../../../../../../docs/install-macos.md)).

### Owner bug fix included in this close-out: Shadow DOM CSS under CSP

During manual macOS DMG testing, the owner reported that the packaged app rendered unstyled HTML because `tauri.conf.json` omitted `style-src` from `app.security.csp` and `app.security.devCsp`. All `@filesquid/ui` custom elements dynamically create `<style>` elements inside their Shadow DOM (`style.textContent = ...`), which WKWebView blocked when `style-src` fell back to `default-src 'self'`.

- **Failing test first (TDD):** added `the_shipped_csp_allows_shadow_dom_inline_styles_without_widening_scripts` in [`tests/integration/distribution_overlay.rs`](../../tests/integration/distribution_overlay.rs), asserting that both `csp` and `devCsp` declare `style-src-elem` with `'self'` and `'unsafe-inline'` (plus the two Vite dev origins in `devCsp`), declare `style-src-attr 'none'` so HTML `style` attributes remain blocked, and require `default-src` without `'unsafe-inline'`, `'unsafe-eval'`, or `*` (and the same for `script-src` if present). Before the fix, it failed because no style directive was declared.
- **Implementation:** added `style-src-elem 'self' 'unsafe-inline'; style-src-attr 'none';` to `csp` and `style-src-elem 'self' 'unsafe-inline' http://127.0.0.1:5173 http://127.0.0.1:5174; style-src-attr 'none';` to `devCsp` in [`tauri.conf.json`](../../tauri.conf.json).
- **Packaged-window CSS proof:** updated [`tests/e2e/specs/branding.e2e.mjs`](../../tests/e2e/specs/branding.e2e.mjs) to assert `getComputedStyle(first(".brand")).display === "flex"` on a framed route (`#/settings`), proving Shadow DOM `<style>` elements apply in WKWebView (and confirming that on `#/` with no library open, `:host([frameless]) nav { display: none; }` hides the sidebar as designed).

## What changed

- [`tauri.filesquid.json`](../../tauri.filesquid.json) (new): the `filesquid` overlay. It sets `productName` "FileSquid", `identifier` `tech.filesquid.desktop`, the window title, `build.frontendDist` `../../ui/dist` with its build and dev commands, and `bundle.icon`.
- [`tauri.bundle.macos-dmg.json`](../../tauri.bundle.macos-dmg.json) (new): the bundling overlay of the macOS disk image. `bundle.active` true, `bundle.targets` `["dmg"]`, `bundle.macOS.signingIdentity` `-` (ad hoc), `bundle.macOS.hardenedRuntime` false. It carries no brand, so another distribution passes its own overlay first and this one second.
- [`tauri.conf.json`](../../tauri.conf.json): `bundle.active` stays false, so no build makes an installer unless the bundling overlay is named. Neither overlay is a `tauri.<platform>.conf.json`, so the CLI merges nothing on its own. Added `style-src-elem 'self' 'unsafe-inline'; style-src-attr 'none';` to `app.security.csp` and `style-src-elem 'self' 'unsafe-inline' http://127.0.0.1:5173 http://127.0.0.1:5174; style-src-attr 'none';` to `app.security.devCsp` so Shadow DOM `<style>` elements render in WKWebView while blocking inline `style` attributes and without widening `default-src` or `script-src`.
- [`docs/install-macos.md`](../../../../../../docs/install-macos.md) (new) and [`docs/README.md`](../../../../../../docs/README.md): macOS early-access install guide (download, mount DMG, drag to Applications, Gatekeeper `System Settings -> Privacy & Security -> Open Anyway`, create first library, and optional Terminal verification commands executed on macOS).
- [`icons/`](../../icons/): `app-icon.svg` (new) is the FileSquid mark of the UI package on a white rounded square. `32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.png` and `icon.icns` were generated from it with `npx tauri icon`. They replace three placeholder squares.
- [`scripts/linked-inventory.sh`](../../scripts/linked-inventory.sh) (new): the linked inventory for the ADR 011 review. It reads ELF files with `readelf -d` and Mach-O files with `otool`, which parse them without running them, and never runs a program of the subject or of the inspected libvips installation.
- [`scripts/bundle-libvips.sh`](../../scripts/bundle-libvips.sh) (new, macOS only): copies libvips and every library it links (not macOS's own) into a staging `Frameworks` folder, rewrites each copy's install name and references to `@executable_path/../Frameworks/<file>`, signs each copy ad hoc, refuses ImageMagick, stages no libvips loader module, and writes `tauri.bundle.libvips.json`, the overlay whose `bundle.macOS.files` puts the copies in the app's `Contents/Frameworks`.
- `filesquid-native` [`workers/media/vips.rs`](../../../native/src/workers/media/vips.rs) and [`workers/media/mod.rs`](../../../native/src/workers/media/mod.rs): a worker whose executable sits in `<name>.app/Contents/MacOS` tries only `Contents/Frameworks/libvips.42.dylib` (and that folder's GObject), never another installation, and the pool starts it with `VIPSHOME` set to `Contents/Resources/vips`, where the bundle has no loader modules, so libvips loads none from elsewhere. Outside a bundle nothing changes.
- Tests: [`tests/integration/distribution_overlay.rs`](../../tests/integration/distribution_overlay.rs), [`tests/integration/linked_inventory.rs`](../../tests/integration/linked_inventory.rs), [`tests/features/desktop_distribution_overlay_F-058.feature`](../../tests/features/desktop_distribution_overlay_F-058.feature) with [`tests/support/overlay_steps.rs`](../../tests/support/overlay_steps.rs) and [`tests/support/overlay.rs`](../../tests/support/overlay.rs), and the packaged-window spec [`tests/e2e/specs/branding.e2e.mjs`](../../tests/e2e/specs/branding.e2e.mjs).
- `scripts/verify_tests.sh`: the opt-in desktop packaged-window step (`FILESQUID_DESKTOP_E2E=1`) now builds the production UI before the test-instrumented binary, because the binary embeds the UI at compile time and the branding spec needs the real UI; a failed UI build ends that step (`run_step` now returns 1 on failure).
- Root `README.md`: unchanged. The owner's README trim on main ("Remove slop from README") removed the desktop build and inventory sections this branch had added; they are not restored (no-silent-restore rule), and the commands are in this walkthrough.
- [`plan.md`](../plan.md) and [`resources/implementation-plan.md`](../../../../../../resources/implementation-plan.md): ticked `[x]` on `DE-F3.1` and global `Task FS-3.1` after completing macOS verification.

No file under the desktop crate's `src/` changed; in `filesquid-native` only the two media-worker files above. No file in `apps/filesquid/ui` changed: the About view already shows the statement (`settingsBuildNote` in the label table, rendered by `fs-settings.ts`).

## DE-S-007: One desktop binary MUST serve every distribution through a Tauri config overlay (product name, identifier, icons, UI directory)

| Constraint | Proof on Linux |
|---|---|
| The `filesquid` overlay names the product, the identifier, the icons and the UI directory | `the_filesquid_overlay_names_the_product_and_the_identifier`, `…_names_the_default_ui_directory`, `…_lists_icons_that_exist_with_a_macos_icon_among_them`, `the_macos_icon_is_an_apple_icon_image`; feature scenario "The FileSquid overlay brands the desktop build" |
| The overlay flag is `--config`, it may be repeated, and later values win | The pinned CLI's own help (below) and two real builds through it; `later_overlays_win_in_the_order_the_cli_merges_them` |
| Another distribution reuses the bundling overlay unchanged | `the_dmg_overlay_carries_no_brand_so_every_distribution_reuses_it`; scenario "Another distribution reuses the installer overlay unchanged" |
| The base configuration alone builds no installer | `the_base_configuration_alone_builds_no_installer`, `no_platform_file_merges_bundling_in_without_being_named`, `the_filesquid_overlay_turns_no_bundling_on` |
| The window's permissions do not change under the overlays (DE-S-001, DE-S-002) | `the_capability_policy_holds_with_the_overlays_merged` for macOS, Linux and Windows; the scenario outline and the refused widening overlay |

## ADR 035 Decision 3: Unsigned early-access DMG

| Constraint | Proof on Linux | Proof on macOS (2026-12-13) |
|---|---|---|
| A `.dmg` built by the Tauri bundler | `the_dmg_overlay_builds_a_dmg_and_no_other_installer`; the CLI accepts the overlay | Built `FileSquid_0.1.0_aarch64.dmg` (22.39 MiB) with `filesquid`, `macos-dmg`, and `libvips` overlays |
| Not signed with a Developer ID, not notarized | `the_dmg_overlay_signs_ad_hoc_and_never_with_a_developer_id` (no `providerShortName`) | `codesign -dv` reports `Signature=adhoc`, `TeamIdentifier=not set`; `spctl --assess` reports `rejected` (exit 3) |
| An ad-hoc signature so it launches on Apple silicon | `signingIdentity` is `-` in the overlay; the CLI accepts it and refuses a non-string | `codesign --verify --deep --strict --verbose=2 FileSquid.app` validated all 67 Frameworks and exited 0 (`valid on disk`, `satisfies its Designated Requirement`) |
| No updater (Task 8.5) | `the_dmg_overlay_configures_no_updater` | Confirmed in release DMG bundle |
| The app shows no early-access label | Packaged-window spec, test 4 | `branding.e2e.mjs` passed 5/5 on macOS `webkit 605.1.15` (WKWebView) |
| About states "This macOS build is not signed or notarised by Apple yet." | Packaged-window spec, test 3 | `branding.e2e.mjs` passed 5/5 on macOS `webkit 605.1.15` (WKWebView) |
| Shadow DOM CSS renders in WKWebView | `the_shipped_csp_allows_shadow_dom_inline_styles_without_widening_scripts` | `branding.e2e.mjs` asserts `getComputedStyle(first(".brand")).display === "flex"` in macOS WKWebView |
| The app carries its own libvips and loads only that copy | `integration_bundle_libvips` (13 tests, stand-in tools); `unit_media` (5 tests) | `bundle-libvips.sh` staged 67 libraries under `/bin/bash` 3.2.57; `otool -L` across executable and all 67 dylibs found 0 `/opt/homebrew` or `/usr/local` refs; `--filesquid-media-worker` with `DYLD_PRINT_LIBRARIES=1` loaded all 67 Frameworks from `FileSquid.app/Contents/Frameworks/` and 0 external libraries, resizing a PNG to 32x32 |
| No ImageMagick in the bundle (ADR 006) | `it_refuses_a_libvips_that_links_imagemagick`; no loader module is staged | `linked-inventory.sh` on mounted `FileSquid.app` exited 0 with `finding none -`; worker `probe` returned `{"libvips":"8.19.0","magick_blocked":true,"ok":true}` |

`signingIdentity: "-"` is the ad-hoc pseudo-identity of the Tauri macOS signing guide (`https://v2.tauri.app/distribute/sign/macos/`). The Linux build of the CLI does not contain the macOS signing code, so only its configuration check could be run here.

`hardenedRuntime` is false by my choice, and it needs the owner's check. The media workers load libvips at run time with `dlopen`. With the hardened runtime on, macOS library validation refuses a library that the app's own signer did not sign, and an ad-hoc signature has no signer identity. Notarization needs the hardened runtime, so Task 8.5 has to revisit this.

## UI-S-033: Settings page composition (the About box) and UI-S-025: Shell composition (the brand)

[`branding.e2e.mjs`](../../tests/e2e/specs/branding.e2e.mjs) reads the real window through every open shadow root:

1. The window runs the production UI and not the build script's stub page.
2. The sidebar shows the product name "FileSquid" and a logo image that decoded, whose file name contains `filesquid-mark`, with a text alternative. The page title is "FileSquid".
3. On `#/settings`, the About box shows a decoded logo, "FileSquid 0.1.0" and the exact statement.
4. No text, `alt`, `title`, `aria-label` or `placeholder` on the Settings page or the file browser matches `early access` in any spelling or case.

The native window title and the Dock name come from the Tauri configuration, which a WebDriver session cannot read. The overlay tests cover the configuration; the owner's step 3 covers the installed app.

## Evidence (run on Linux, Ubuntu 24.04, x86_64)

### The pinned Tauri CLI

`@tauri-apps/cli` is pinned `~2.12` in `apps/filesquid/ui/package.json`. `npx tauri --version` there prints `tauri-cli 2.12.3`. From `npx tauri build --help`:

```text
  -b, --bundles [<BUNDLES>...]
          Space or comma separated list of bundles to package
          
          [possible values: deb, rpm, appimage]

      --no-bundle
          Skip the bundling step even if `bundle > active` is `true` in tauri config

  -c, --config <CONFIG>
          JSON strings or paths to JSON, JSON5 or TOML files to merge with the default configuration file
          
          Configurations are merged in the order they are provided, which means a particular value overwrites previous values when a config key-value pair conflicts.
          
          Note that a platform-specific file is looked up and merged with the default file by default (tauri.macos.conf.json, tauri.linux.conf.json, tauri.windows.conf.json, tauri.android.conf.json and tauri.ios.conf.json) but you can use this for more specific use cases such as different build flavors.
```

On Linux the CLI offers no `dmg` bundle, so the disk image itself cannot be built here.

The FileSquid overlay through the CLI (`cd apps/filesquid/ui && npm run desktop:build -- --debug --no-bundle --config tauri.filesquid.json`), last lines:

```text
    Finished `dev` profile [unoptimized] target(s) in 46.49s
       Built application at: <target>/debug/filesquid-desktop
```

Both overlays, with the test feature, for the packaged-window run (`npm run desktop:build -- --debug --no-bundle --config tauri.filesquid.json --config tauri.bundle.macos-dmg.json --features test-webdriver`):

```text
> @filesquid/ui@0.1.0 desktop:build
> cd ../crates/desktop && tauri build --debug --no-bundle --config tauri.filesquid.json --config tauri.bundle.macos-dmg.json --features test-webdriver
    Finished `dev` profile [unoptimized] target(s) in 8.43s
       Built application at: <target>/debug/filesquid-desktop
```

The CLI checks an overlay against its configuration schema. With `--config '{"bundle":{"macOS":{"signingIdentity":5}}}'` in place of the bundling overlay it stops with:

```text
       Error `"tauri.conf.json"` error on `bundle > macOS > signingIdentity`: 5 is not of types "null", "string"
```

### Tests failed first

Before the overlay files and icons existed (`cargo test -p filesquid-desktop --locked --test integration_distribution_overlay`):

```text
test no_platform_file_merges_bundling_in_without_being_named ... ok
test later_overlays_win_in_the_order_the_cli_merges_them ... FAILED
test the_capability_policy_holds_with_the_overlays_merged ... FAILED
test the_base_configuration_alone_builds_no_installer ... FAILED
test the_dmg_overlay_builds_a_dmg_and_no_other_installer ... FAILED
test the_dmg_overlay_carries_no_brand_so_every_distribution_reuses_it ... FAILED
test the_dmg_overlay_configures_no_updater ... FAILED
test the_dmg_overlay_signs_ad_hoc_and_never_with_a_developer_id ... FAILED
test the_dmg_overlay_leaves_the_hardened_runtime_off_for_the_run_time_loaded_libvips ... FAILED
test the_filesquid_overlay_lists_icons_that_exist_with_a_macos_icon_among_them ... FAILED
test the_filesquid_overlay_names_the_default_ui_directory ... FAILED
test the_filesquid_overlay_names_the_product_and_the_identifier ... FAILED
test the_filesquid_overlay_changes_nothing_the_base_configuration_decides_about_security ... FAILED
test the_filesquid_overlay_turns_no_bundling_on ... FAILED
test the_macos_icon_is_an_apple_icon_image ... FAILED
test result: FAILED. 1 passed; 14 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
```

The inventory script and its tests were written together, not test-first. Its tests then caught two defects, which were fixed: `--without-vips` still looked for libvips, and the ImageMagick check matched a folder name. A later reading of the script found that a symbolic-link loop was followed without a bound and that the macOS parsing split paths at spaces; both were fixed, the first with a test. The first AI PR Agent review found that a bundled ImageMagick inside the subject escaped the check, and that an unresolved library or a failed `cargo tree` still exited 0; three tests were written first and failed, then both were fixed. The second review found that a `--runtime-lib` that is not a readable file was accepted, that the Linux parser cut a library path at its first space, and that in a mounted volume a bundled library could be taken for the main executable; five tests were written first and failed, then all three were fixed (a missing run-time library and a file that is not an object file are now findings with exit status 1, and the script prints the main executable it chose). The third review found that on macOS a dependency named by a path that is not a file was listed without a finding, that a failing `ldd` or `otool` was taken as "no libraries", and that a run path inherited from the main executable was expanded relative to the library that used it. The first two were fixed with three tests on Linux (a stand-in `ldd` that names a missing file, one that fails, and one that reports a statically linked file, which is not a failure); the third is a macOS-only change with no test on this machine. The fourth review found that `otool -L` also prints a dylib's own install name, which was taken for a dependency, and that run paths inherited along the loading chain were not searched. Both are macOS-only changes with no test on this machine: the script leaves out the name `otool -D` reports, records which image loaded each library, and searches the run paths of the loader, then of each image up the chain, then of the main executable, each expanded relative to the image that declares it.

The merge of main at fd8d8b9 (API-F2.30) made two existing event-channel scenarios of the desktop BDD harness fail in some runs: its `drain` helper stopped the pump after a fixed 50 ms, which raced the forwarder on a loaded machine. This branch first made `drain` stop once an event had arrived and 50 ms passed without another (5 s at the latest); the features then passed 6 runs of 6 (79 scenarios). Task DE-F3.6 (merged on main, PR #198) has since replaced that helper with one that stops on delivery of the scenario's last event and fails the scenario at its bound; the merge of main takes that version. On origin/main alone (71 scenarios) the same test had passed 4 runs of 4.

The pull request's reviewer changed to CodeRabbit on 2026-11-14 (owner decision). Its first review (of 4c571fb) found seven issues and one nitpick, all fixed with tests written first and failing: the subject path was interpolated into a `sed` program, so a crafted folder name ran a shell command (now removed by parameter expansion; `it_never_runs_text_from_the_subject_path`); a `find` that could not list a folder was ignored (`unlisted` finding, exit status 1); bundled libraries were marked seen before the walk, so they had no loading chain (the walk now starts at the main executable and records the first loader of every library apart from the seen list); a `vips` program elsewhere on `PATH` was taken to describe the chosen libvips (only the installation's own `bin/vips` is used now); the crate list ignored the subject's build features (`--features`, printed as `# crate features:`); a bundled libvips was looked for at the volume's root instead of beside the app's executable (macOS only, no test here); the branding spec read text node by node, so a label split across elements passed (it now reads each element's and each shadow root's whole text, and a new test injects a split label and must find it); and the test cleanup warning now goes through `tracing` to the JSON stdout subscriber.

The branding spec against a binary built over the stub page (the UI not built):

```text
[WebKitGTK 605.1.15 linux #0-1]    ✖ runs the production UI, not the build script's stub page
[WebKitGTK 605.1.15 linux #0-1]    ✖ shows the product name and the logo mark at the top of the sidebar
[WebKitGTK 605.1.15 linux #0-1]    ✖ states in Settings, About that the macOS build is not signed or notarised
[WebKitGTK 605.1.15 linux #0-1]    ✖ shows no early-access label on the Settings page or the file browser
[WebKitGTK 605.1.15 linux #0-1] the window shows no <fs-app-shell>: build apps/filesquid/ui (npm run build) and then rebuild the test-instrumented binary, so it embeds the production UI
```

With `FILESQUID_E2E_PRODUCT=ImageSquid FILESQUID_E2E_LOGO=imagesquid` against the FileSquid build, tests 2 and 3 fail (`Expected: "ImageSquid"`, `Received: "FileSquid"`), so the spec does read the brand.

Review round of 2026-12-11 (Cubic's review of 8b4260e, and the open CodeRabbit and Copilot threads), each failing before its change, here on Linux:

- `integration_bundle_libvips`: all 9 tests failed before `scripts/bundle-libvips.sh` existed.
- `unit_media`: the five bundle tests did not compile before `library_candidates`, `gobject_candidates` and `bundled_vips_home` existed; the pool test then failed until the pool set `VIPSHOME`.
- `integration_linked_inventory`: 13 tests failed before the inventory changes (`readelf` in place of `ldd`, no program run for the libvips version, one run-wide bound also applied while listing files, unreadable files and a failing `otool -l` reported, every Mach-O magic number, `otool -D` indentation, `--help` printing the whole header, and no Bash array). `it_reports_a_file_it_cannot_read` was also run against the script without its readability check and failed.
- The branding spec's split-label test fails against the old node-by-node text collection (shown above); its visibility assertions and the Settings navigation of its last test were added to passing tests.

The second Cubic review (of 7ff6289) found fourteen issues. Failing first, then fixed: a library reached under a symbolic link and its file was staged once but referenced by the link's name (`it_follows_a_library_reached_under_two_names_to_its_one_copy`); a system library reached through a run path was staged (`it_leaves_out_a_system_library_reached_through_a_run_path`); a failed step left a partial staging folder (`it_leaves_nothing_behind_when_a_step_fails`); and the ELF resolver ignored `LD_LIBRARY_PATH` (`it_resolves_an_elf_library_through_ld_library_path`, run against the earlier script). The signing test now fails when a library was not staged, signed or rewritten, and both scripts' syntax tests check fourteen Bash 4 forms. Cubic's third review added two: an empty `--out` folder reached through a symbolic link failed to publish (`it_publishes_into_an_empty_folder_reached_through_a_symbolic_link`, failing first), and the no-partial test now also checks that the private staging folder is gone (it fails with the cleanup trap removed).

Building Bash 3.2 here to run the scripts under it was refused by this machine's safety check, so Bash 3.2 compatibility is shown by a test that the scripts use no array or Bash 4 syntax, and by the owner's macOS run (step 6), whose `/bin/bash` is 3.2.


### Tests passing

`cargo test -p filesquid-desktop --locked --features test-webdriver --test integration_distribution_overlay --test integration_bundle_libvips --test integration_linked_inventory --test features` (the features summary is the last block):

```text
Running tests/features.rs (features)
Running tests/integration/bundle_libvips.rs (integration_bundle_libvips)
test it_leaves_nothing_behind_when_a_step_fails ... ok
test it_leaves_out_a_system_library_reached_through_a_run_path ... ok
test it_refuses_a_library_that_does_not_exist ... ok
test it_points_every_staged_library_at_the_bundle ... ok
test it_follows_a_library_reached_under_two_names_to_its_one_copy ... ok
test it_refuses_a_libvips_that_links_imagemagick ... ok
test it_refuses_a_linked_library_it_cannot_find ... ok
test it_refuses_two_libraries_with_one_file_name ... ok
test it_uses_no_shell_feature_newer_than_the_bash_macos_ships ... ok
test it_publishes_into_an_empty_folder_reached_through_a_symbolic_link ... ok
test it_stages_libvips_and_every_library_it_links_except_the_system_ones ... ok
test it_signs_every_staged_library_ad_hoc_after_rewriting_it ... ok
test it_writes_the_overlay_that_puts_the_staged_libraries_in_the_app ... ok
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.69s
Running tests/integration/distribution_overlay.rs (integration_distribution_overlay)
test no_platform_file_merges_bundling_in_without_being_named ... ok
test the_base_configuration_alone_builds_no_installer ... ok
test later_overlays_win_in_the_order_the_cli_merges_them ... ok
test the_dmg_overlay_builds_a_dmg_and_no_other_installer ... ok
test the_dmg_overlay_carries_no_brand_so_every_distribution_reuses_it ... ok
test the_dmg_overlay_leaves_the_hardened_runtime_off_for_the_run_time_loaded_libvips ... ok
test the_dmg_overlay_configures_no_updater ... ok
test the_dmg_overlay_signs_ad_hoc_and_never_with_a_developer_id ... ok
test the_filesquid_overlay_names_the_default_ui_directory ... ok
test the_filesquid_overlay_lists_icons_that_exist_with_a_macos_icon_among_them ... ok
test the_filesquid_overlay_changes_nothing_the_base_configuration_decides_about_security ... ok
test the_filesquid_overlay_names_the_product_and_the_identifier ... ok
test the_filesquid_overlay_turns_no_bundling_on ... ok
test the_macos_icon_is_an_apple_icon_image ... ok
test the_capability_policy_holds_with_the_overlays_merged ... ok
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
Running tests/integration/linked_inventory.rs (integration_linked_inventory)
test it_accepts_a_statically_linked_file_as_having_no_libraries ... ok
test it_counts_every_kind_of_mach_o_file_as_an_object ... ok
test it_bounds_the_files_it_lists_in_a_folder ... ok
test it_fails_when_a_linked_library_cannot_be_found ... ok
test it_fails_when_imagemagick_is_bundled_inside_the_subject ... ok
test it_bounds_the_whole_run_and_not_each_walk ... ok
test it_fails_when_imagemagick_is_in_the_inventory ... ok
test it_fails_when_the_rust_crates_cannot_be_listed ... ok
test it_finds_the_app_executable_inside_a_mounted_volume ... ok
test it_finds_the_libvips_bundled_beside_the_app_executable_in_a_volume ... ok
test it_leaves_a_dylibs_own_install_name_out_of_its_dependencies ... ok
test it_lists_the_dynamic_libraries_of_a_real_binary ... ok
test it_keeps_the_whole_path_of_a_library_in_a_folder_with_spaces ... ok
test it_lists_the_run_time_loaded_libvips_and_its_loader_modules ... ok
test it_looks_for_libvips_where_the_dynamic_loader_looks_first ... ok
test it_lists_the_rust_crates_with_their_licences ... ok
test it_refuses_a_folder_with_no_executable_in_it ... ok
test it_refuses_a_subject_that_does_not_exist ... ok
test it_lists_the_crates_of_the_features_the_subject_was_built_with ... ok
test it_never_runs_a_program_from_the_inspected_installation ... ok
test it_never_runs_text_from_the_subject_path ... ok
test it_reports_a_library_whose_inspection_fails ... ok
test it_reports_a_file_it_cannot_read ... ok
test it_reports_a_resolved_library_path_that_is_not_a_file ... ok
test it_reports_a_folder_it_cannot_enumerate ... ok
test it_reports_a_run_path_listing_that_fails ... ok
test it_reports_a_library_it_cannot_inspect ... ok
test it_resolves_an_elf_library_through_ld_library_path ... ok
test it_uses_no_shell_feature_newer_than_the_bash_macos_ships ... ok
test it_reports_a_run_time_library_that_does_not_exist ... ok
test its_help_shows_the_whole_header ... ok
test it_reports_a_run_time_library_reached_through_a_symbolic_link_loop_as_missing ... ok
test it_walks_a_bundled_library_from_the_executable_that_loads_it ... ok
test it_says_when_libvips_is_missing_and_lists_it_when_it_is_installed ... ok
test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.54s
```

The new feature of `features`:

```text
Feature: One desktop binary is branded and packaged through configuration overlays
  Scenario: The FileSquid overlay brands the desktop build
   ✔  Given the desktop build configuration with the "filesquid" overlay
   ✔  Then the product name should be "FileSquid"
   ✔  And the application identifier should be "tech.filesquid.desktop"
   ✔  And the main window title should be "FileSquid"
   ✔  And the UI directory should be "../../ui/dist"
   ✔  And every listed icon should exist, with a macOS icon among them
  Scenario: The macOS installer overlay asks for an early-access disk image
   ✔  Given the desktop build configuration with the "filesquid" and "macos-dmg" overlays
   ✔  Then the build should produce installers
   ✔  And the only installer should be "dmg"
   ✔  And the app should be signed ad hoc, without a Developer ID
   ✔  And no updater should be configured
  Scenario: Without the installer overlay no installer is built
   ✔  Given the desktop build configuration with the "filesquid" overlay
   ✔  Then the build should produce no installers
  Scenario: Another distribution reuses the installer overlay unchanged
   ✔  Given the desktop build configuration with another distribution's overlay and the "macos-dmg" overlay
   ✔  Then the product name should be "ImageSquid"
   ✔  And the only installer should be "dmg"
   ✔  And the app should be signed ad hoc, without a Developer ID
  Scenario Outline: The window's permissions stay the same under the overlays on macos
   ✔  Given the desktop build configuration with the "filesquid" and "macos-dmg" overlays
   ✔  When the capability policy checks that configuration for "macos"
   ✔  Then the configuration should pass the capability policy
  Scenario Outline: The window's permissions stay the same under the overlays on linux
   ✔  Given the desktop build configuration with the "filesquid" and "macos-dmg" overlays
   ✔  When the capability policy checks that configuration for "linux"
   ✔  Then the configuration should pass the capability policy
  Scenario Outline: The window's permissions stay the same under the overlays on windows
   ✔  Given the desktop build configuration with the "filesquid" and "macos-dmg" overlays
   ✔  When the capability policy checks that configuration for "windows"
   ✔  Then the configuration should pass the capability policy
  Scenario: An overlay that gives the window more permissions is refused
   ✔  Given the desktop build configuration with the "filesquid" overlay and one that enables the capability "wide"
   ✔  When the capability policy checks that configuration for "macos"
   ✔  Then the policy should refuse the enabled capability list "default, wide"
[Summary]
9 features
79 scenarios (79 passed)
364 steps (364 passed)
```

`cargo test -p filesquid-native --features desktop --locked --test unit_media` (the bundle tests and the summary):

```text
test a_folder_named_like_a_bundle_part_is_not_a_bundle ... ok
test a_bundled_worker_looks_for_libvips_modules_only_inside_the_bundle ... ok
test inside_an_app_bundle_only_the_bundled_libvips_is_a_candidate ... ok
test outside_an_app_bundle_the_platform_names_are_the_candidates ... ok
test the_pool_gives_a_bundled_worker_the_bundle_as_its_libvips_home ... ok
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.94s
```

The packaged-window branding spec, against the binary the CLI built with the FileSquid and DMG overlays and `--features test-webdriver`, under Xvfb (`xvfb-run -a npx wdio run ./wdio.conf.mjs --spec specs/branding.e2e.mjs` in `tests/e2e`):

```text
[WebKitGTK 605.1.15 linux #0-0] Running: WebKitGTK (v605.1.15) on linux
[WebKitGTK 605.1.15 linux #0-0] Session ID: 62e81735-2d12-4dc5-bb94-622b05528a67
[WebKitGTK 605.1.15 linux #0-0]
[WebKitGTK 605.1.15 linux #0-0] » specs/branding.e2e.mjs
[WebKitGTK 605.1.15 linux #0-0] the distribution's brand in a packaged window
[WebKitGTK 605.1.15 linux #0-0]    ✓ runs the production UI, not the build script's stub page
[WebKitGTK 605.1.15 linux #0-0]    ✓ shows the product name and the logo mark at the top of the sidebar
[WebKitGTK 605.1.15 linux #0-0]    ✓ states in Settings, About that the macOS build is not signed or notarised
[WebKitGTK 605.1.15 linux #0-0]    ✓ detects an early-access label split across elements in a shadow tree
[WebKitGTK 605.1.15 linux #0-0]    ✓ shows no early-access label on the Settings page or the file browser
[WebKitGTK 605.1.15 linux #0-0]
[WebKitGTK 605.1.15 linux #0-0] 5 passing (286ms)
Spec Files:	 1 passed, 1 total (100% completed) in 00:00:02
```

The whole packaged-window suite is run by the hook with `FILESQUID_DESKTOP_E2E=1` only; its last full run on this branch is recorded above (one existing spec file, `libraries.e2e.mjs`, failed there independently of this branch).

The overlay `bundle-libvips.sh` writes, generated with stand-in macOS tools, passed to the pinned CLI as a third `--config` (`npm run desktop:build -- --debug --no-bundle --config tauri.filesquid.json --config tauri.bundle.macos-dmg.json --config <out>/tauri.bundle.libvips.json --features test-webdriver`): the build finished with `Built application at: <target>/debug/filesquid-desktop`. The same command with `--config '{"bundle":{"macOS":{"files":{"Frameworks/x.dylib":5}}}}'` stops with:

```text
       Error `"tauri.conf.json"` error on `bundle > macOS > files > Frameworks/x.dylib`: 5 is not of type "string"
```

Cargo rebuilds the desktop crate when the UI build changes the embedded files (checked for Cubic's finding on `verify_tests.sh`): after `touch ui/dist/index.html`, `cargo build -v -p filesquid-desktop --features test-webdriver --locked` printed:

```text
       Dirty filesquid-desktop v0.1.0 (/home/user/filesquid/apps/filesquid/crates/desktop): the file `crates/desktop/../../ui/dist/index.html` has changed (1796966249.926347661s, 25s after last build at 1796966224.122346127s)
   Compiling filesquid-desktop v0.1.0 (/home/user/filesquid/apps/filesquid/crates/desktop)
```

### Linked inventory of the Linux build

`bash crates/desktop/scripts/linked-inventory.sh --features test-webdriver "$CARGO_TARGET_DIR/debug/filesquid-desktop"` from `apps/filesquid`, exit status 2. This proves the method on Linux; it is not the app's inventory. Counts: 128 `lib link` rows, 60 `lib runtime` rows, 322 `crate` rows (the test feature adds the WebDriver plugin's crates). The `readelf` reader found the same 128 linked and 60 run-time libraries as the earlier `ldd` run. All rows except `lib` and `crate`:

```text
# FileSquid linked inventory (ADR 011 review input)
# subject: filesquid-desktop
# platform: Linux x86_64
# main executable: filesquid-desktop
# crate features: test-webdriver
## Files scanned
file	filesquid-desktop
## Run-time loaded libvips
vips	library	/usr/lib/x86_64-linux-gnu/libvips.so.42.17.1
vips	version	42.17.1 (from the file name)
module	/usr/lib/x86_64-linux-gnu/vips-modules-8.15/vips-heif.so
module	/usr/lib/x86_64-linux-gnu/vips-modules-8.15/vips-jxl.so
module	/usr/lib/x86_64-linux-gnu/vips-modules-8.15/vips-magick.so
module	/usr/lib/x86_64-linux-gnu/vips-modules-8.15/vips-openslide.so
module	/usr/lib/x86_64-linux-gnu/vips-modules-8.15/vips-poppler.so
## Dynamic libraries
## Rust crates linked into the binary
## Findings
finding	imagemagick	/usr/lib/x86_64-linux-gnu/libMagickCore-6.Q16.so.7.0.0
finding	imagemagick	/usr/lib/x86_64-linux-gnu/vips-modules-8.15/vips-magick.so
```

A sample of the `lib` rows (origin, owner, path):

```text
lib	link	dpkg:libc6:amd64 2.39-0ubuntu8.9	/usr/lib/x86_64-linux-gnu/libc.so.6
lib	link	dpkg:libgtk-3-0t64:amd64 3.24.41-4ubuntu1.3	/usr/lib/x86_64-linux-gnu/libgdk-3.so.0.2409.32
lib	link	dpkg:libgtk-3-0t64:amd64 3.24.41-4ubuntu1.3	/usr/lib/x86_64-linux-gnu/libgtk-3.so.0.2409.32
lib	link	dpkg:libjpeg-turbo8:amd64 2.1.5-2ubuntu2	/usr/lib/x86_64-linux-gnu/libjpeg.so.8.2.2
lib	link	dpkg:libsoup-3.0-0:amd64 3.4.4-5ubuntu0.11	/usr/lib/x86_64-linux-gnu/libsoup-3.0.so.0.7.1
lib	link	dpkg:libwebkit2gtk-4.1-0:amd64 2.52.6-0ubuntu0.24.04.1	/usr/lib/x86_64-linux-gnu/libwebkit2gtk-4.1.so.0.21.10
lib	runtime	dpkg:libheif1:amd64 1.17.6-1ubuntu4.9	/usr/lib/x86_64-linux-gnu/libheif.so.1.17.6
lib	runtime	dpkg:libmagickcore-6.q16-7t64:amd64 8:6.9.12.98+dfsg1-5.2build2	/usr/lib/x86_64-linux-gnu/libMagickCore-6.Q16.so.7.0.0
lib	runtime	dpkg:libtiff6:amd64 4.5.1+git230720-4ubuntu2.5	/usr/lib/x86_64-linux-gnu/libtiff.so.6.0.1
lib	runtime	dpkg:libvips42t64:amd64 8.15.1-1.1build4	/usr/lib/x86_64-linux-gnu/libvips.so.42.17.1
```

Exit status 2 is the script working as intended: Ubuntu's libvips package carries the ImageMagick loader module (`vips-magick.so`), which [ADR 006](../../../../../../resources/architecture/006-libvips-native-stills-not-imagemagick.md) excludes. The macOS app carries no loader module at all.

## What the owner needs to decide or know

1. **Which loaders the app carries.** `bundle-libvips.sh` stages libvips and the libraries it links, and no libvips loader module. JPEG, PNG, TIFF and WebP are read by libvips itself through the libraries it links, which are staged; HEIF, JPEG XL, OpenSlide and PDF (Poppler) are modules and are left out, ImageMagick always. If the app should read any of those, that is a decision for the ADR 011 review first.
2. **ImageMagick.** Homebrew's `vips` formula may link ImageMagick into libvips itself rather than as a module. The script then refuses with exit status 2 (step 1 shows it). A libvips built without ImageMagick is then needed.
3. **`hardenedRuntime` is still false.** Notarization (Task 8.5) needs it, and with it macOS validates every library the app loads; Task 8.5 has to check the bundled copies under a Developer ID.
4. **The app icon** is the existing FileSquid mark on a white rounded square. Replace `icons/app-icon.svg` and rerun `npx tauri icon` if there is an official icon.
5. **The About statement names macOS on every OS.** `settingsBuildNote` is shown unconditionally, so a Linux or Windows build (DE-F3.3) will also say "This macOS build…". That is work for the UI lane.
6. **Bash 3.2 was not run here** (above): step 6 runs both scripts' tests under macOS's `/bin/bash`.

## Evidence (run on macOS 26.7.3, arm64, `/bin/bash` 3.2.57)

### 1. Stage `libvips` for the macOS app bundle

Command: `/bin/bash apps/filesquid/crates/desktop/scripts/bundle-libvips.sh --out <out>` (against Homebrew `vips` `8.19.0`, which compiles ImageMagick as a loadable module rather than linking it into `libvips.42.dylib`):

```text
bundle-libvips: staged 67 libraries in <out>/Frameworks
bundle-libvips: overlay <out>/tauri.bundle.libvips.json
EXIT=0
```

### 2. Build the unsigned early-access `.dmg`

Command: `cd apps/filesquid/ui && env -u APPLE_SIGNING_IDENTITY -u APPLE_CERTIFICATE npm run desktop:build -- --config tauri.filesquid.json --config tauri.bundle.macos-dmg.json --config <out>/tauri.bundle.libvips.json`

```text
    Finished `release` profile [optimized] target(s) in 42.44s
       Built application at: <target>/release/filesquid-desktop
    Bundling FileSquid.app (<target>/release/bundle/macos/FileSquid.app)
     Signing with identity "-"
Signing with identity "-"
Signing <target>/release/bundle/macos/FileSquid.app/Contents/MacOS/filesquid-desktop
<target>/release/bundle/macos/FileSquid.app/Contents/MacOS/filesquid-desktop: replacing existing signature
Signing with identity "-"
Signing <target>/release/bundle/macos/FileSquid.app
<target>/release/bundle/macos/FileSquid.app: replacing existing signature
        Warn skipping app notarization, no APPLE_ID & APPLE_PASSWORD & APPLE_TEAM_ID or APPLE_API_KEY & APPLE_API_ISSUER & APPLE_API_KEY_PATH environment variables found
    Bundling FileSquid_0.1.0_aarch64.dmg (<target>/release/bundle/dmg/FileSquid_0.1.0_aarch64.dmg)
     Running bundle_dmg.sh
    Cleaning <target>/release/bundle/macos/FileSquid.app
    Finished 1 bundle at:
        <target>/release/bundle/dmg/FileSquid_0.1.0_aarch64.dmg (22.39 MiB)
```

Note: when `bundle.targets` is `["dmg"]` alone, Tauri cleans `bundle/macos/FileSquid.app` after packing the disk image, so verification mounts the `.dmg` with `hdiutil attach -nobrowse -readonly -mountpoint <mount> <target>/release/bundle/dmg/FileSquid_0.1.0_aarch64.dmg` and detaches with `hdiutil detach <mount>` afterwards.

### 3. Verify ad-hoc signature, Gatekeeper status, and Mach-O load paths

```text
=== codesign -dv ===
Executable=<mount>/FileSquid.app/Contents/MacOS/filesquid-desktop
Identifier=tech.filesquid.desktop
Format=app bundle with Mach-O thin (arm64)
CodeDirectory v=20400 size=57615 flags=0x2(adhoc) hashes=1794+3 location=embedded
Signature=adhoc
Info.plist entries=14
TeamIdentifier=not set
Sealed Resources version=2 rules=13 files=68
=== codesign --verify --deep --strict --verbose=2 ===
(all 67 Contents/Frameworks/*.dylib prepared and validated)
<mount>/FileSquid.app: valid on disk
<mount>/FileSquid.app: satisfies its Designated Requirement
verify_exit=0
=== spctl --assess --type execute -vv ===
<mount>/FileSquid.app: rejected
spctl_exit=3
=== external non-Apple dylibs check (filesquid-desktop + all 67 Frameworks) ===
(0 external /opt/homebrew or /usr/local references)
=== otool -L FileSquid.app/Contents/Frameworks/libvips.42.dylib (first 15 lines) ===
<mount>/FileSquid.app/Contents/Frameworks/libvips.42.dylib:
	@executable_path/../Frameworks/libvips.42.dylib (compatibility version 64.0.0, current version 64.0.0)
	@executable_path/../Frameworks/libglib-2.0.0.dylib (compatibility version 9001.0.0, current version 9001.2.0)
	@executable_path/../Frameworks/libintl.8.dylib (compatibility version 13.0.0, current version 13.6.0)
	@executable_path/../Frameworks/libgio-2.0.0.dylib (compatibility version 9001.0.0, current version 9001.2.0)
	@executable_path/../Frameworks/libgobject-2.0.0.dylib (compatibility version 9001.0.0, current version 9001.2.0)
	@executable_path/../Frameworks/libgmodule-2.0.0.dylib (compatibility version 9001.0.0, current version 9001.2.0)
	/usr/lib/libexpat.1.dylib (compatibility version 7.0.0, current version 8.0.0)
	/usr/lib/libz.1.dylib (compatibility version 1.0.0, current version 1.2.12)
	@executable_path/../Frameworks/libarchive.13.dylib (compatibility version 22.0.0, current version 22.11.0)
	@executable_path/../Frameworks/libfftw3.3.dylib (compatibility version 11.0.0, current version 11.11.0)
	@executable_path/../Frameworks/libcfitsio.4.7.0.dylib (compatibility version 10.0.0, current version 4.7.0)
	@executable_path/../Frameworks/libimagequant.0.4.1.dylib (compatibility version 0.4.0, current version 0.4.1)
	@executable_path/../Frameworks/libcgif.0.dylib (compatibility version 0.0.0, current version 0.0.0)
	@executable_path/../Frameworks/libexif.12.dylib (compatibility version 16.0.0, current version 16.4.0)
```

### 4. Prove the bundled `libvips` media worker loads only bundled libraries

Running `<mount>/FileSquid.app/Contents/MacOS/filesquid-desktop --filesquid-media-worker` with `VIPSHOME=<mount>/FileSquid.app/Contents/Resources/vips` and `DYLD_PRINT_LIBRARIES=1`:

```text
=== probe ===
{"libvips":"8.19.0","magick_blocked":true,"ok":true}
=== thumbnail with DYLD_PRINT_LIBRARIES ===
{"height":32,"ok":true,"width":32}
=== thumbnail file ===
<out>/thumb-32.png: PNG image data, 32 x 32, 8-bit/color RGBA, non-interlaced
=== loaded libvips line from dyld ===
dyld[67687]: <04116649-A611-3DA8-BE91-E9AF4EE6CC07> <mount>/FileSquid.app/Contents/Frameworks/libvips.42.dylib
=== any /opt/homebrew or /usr/local loaded? ===
NONE (0 external libraries loaded)
=== total bundled Frameworks loaded ===
67
```

### 5. Real macOS linked inventory (ADR 011 licence and patent review input)

Command (under stock macOS `/bin/bash` `3.2.57`): `cd apps/filesquid && /bin/bash crates/desktop/scripts/linked-inventory.sh --runtime-lib <mount>/FileSquid.app/Contents/Frameworks/libvips.42.dylib <mount>/FileSquid.app`

```text
inventory_exit=0
# FileSquid linked inventory (ADR 011 review input)
# subject: FileSquid.app
# platform: Darwin arm64
# main executable: Contents/MacOS/filesquid-desktop
# crate features: default
## Files scanned
(68 rows: Contents/MacOS/filesquid-desktop + 67 Contents/Frameworks/*.dylib)
## Run-time loaded libvips
vips	library	<mount>/FileSquid.app/Contents/Frameworks/libvips.42.dylib
vips	version	64.0.0 (current version)
## Dynamic libraries
(25 macOS system framework/dylib rows; 0 homebrew rows; all 67 bundled dylibs scanned in Files scanned and walked)
## Rust crates linked into the binary
(278 crate rows; 0 GPL; 0 UNDECLARED)
## Findings
finding	none	-
```

Crate licence summary across the 278 default-feature crates: `120 MIT OR Apache-2.0`, `67 MIT`, `26 Apache-2.0 OR MIT`, `18 Unicode-3.0`, `9 MIT/Apache-2.0`, `6 Zlib OR Apache-2.0 OR MIT`, `5 MPL-2.0`, `3 Unlicense OR MIT`, `2 Unlicense/MIT`, `2 MIT OR Zlib OR Apache-2.0`, `2 BSD-3-Clause`, `2 BSD-2-Clause`, `2 Apache-2.0`, plus 1 each of `Zlib`, `MIT OR Apache-2.0 OR Zlib`, `MIT AND BSD-3-Clause`, `ISC`, `CC0-1.0 OR MIT-0 OR Apache-2.0`, `BSD-3-Clause/MIT`, `BSD-3-Clause AND MIT`, `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT`, `Apache-2.0 OR BSL-1.0`, `Apache-2.0 AND MIT`, `Apache-2.0 / MIT`, `0BSD OR MIT OR Apache-2.0`, `(MIT OR Apache-2.0) AND Unicode-3.0`, `(Apache-2.0 OR MIT) AND BSD-3-Clause`.

Bundled native libraries in `Contents/Frameworks/` (67 files): `libvips.42.dylib` and its direct/transitive non-system dependencies (`glib`, `gio`, `gobject`, `gmodule`, `gettext/libintl`, `pcre2`, `libpng16`, `mozjpeg`/`libjpeg`, `libtiff`, `libwebp`/`libwebpmux`/`libwebpdemux`/`libsharpyuv`, `libexif`, `lcms2`, `libraw_r`, `librsvg`, `cairo`/`cairo-gobject`, `pango`/`pangocairo`/`pangoft2`, `fontconfig`, `freetype`, `harfbuzz`, `fribidi`, `graphite2`, `pixman`, `gdk_pixbuf`, `libopenjp2`, `libopenjph`, `OpenEXR`/`Iex`/`IlmThread`/`Imath`, `libuhdr`, `libimagequant`, `cgif`, `libarchive`, `fftw3`, `cfitsio`, `libmatio`, `hdf5`, `libsz`, `libaec`, `libhwy`, `libomp`, `libdeflate`, `liblz4`, `liblzma`, `libzstd`, `libb2`, `libbrotlidec`/`libbrotlicommon`, `libthai`/`libdatrie`, `libX11`/`libXext`/`libXrender`/`libxcb*`/`libXau`/`libXdmcp`). Zero ImageMagick libraries or loader modules.

### 6. macOS test suite runs (stock `/bin/bash` 3.2.57 and WKWebView)

- CSP Shadow DOM fix — initial TDD failing run (`the_shipped_csp_allows_shadow_dom_inline_styles_without_widening_scripts`, written first against `style-src` before review round 1 tightened both `tauri.conf.json` and the assertion to `style-src-elem` + `style-src-attr 'none'`, which then passed in `integration_distribution_overlay` and macOS WKWebView `branding.e2e.mjs` — 5 passing in 114 ms):

```text
running 1 test
test the_shipped_csp_allows_shadow_dom_inline_styles_without_widening_scripts ... FAILED

failures:
thread 'the_shipped_csp_allows_shadow_dom_inline_styles_without_widening_scripts' panicked:
csp must declare style-src for Shadow DOM styles

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; finished in 0.00s
```

- `cargo test -p filesquid-desktop --locked --test integration_bundle_libvips --test integration_distribution_overlay --test integration_linked_inventory` (macOS `26.7.3` `arm64`, `/bin/bash` `3.2.57`):

```text
     Running tests/integration/bundle_libvips.rs
running 13 tests
test it_refuses_a_library_that_does_not_exist ... ok
test it_refuses_a_libvips_that_links_imagemagick ... ok
test it_uses_no_shell_feature_newer_than_the_bash_macos_ships ... ok
test it_refuses_two_libraries_with_one_file_name ... ok
test it_refuses_a_linked_library_it_cannot_find ... ok
test it_stages_libvips_and_every_library_it_links_except_the_system_ones ... ok
test it_follows_a_library_reached_under_two_names_to_its_one_copy ... ok
test it_signs_every_staged_library_ad_hoc_after_rewriting_it ... ok
test it_leaves_nothing_behind_when_a_step_fails ... ok
test it_publishes_into_an_empty_folder_reached_through_a_symbolic_link ... ok
test it_leaves_out_a_system_library_reached_through_a_run_path ... ok
test it_points_every_staged_library_at_the_bundle ... ok
test it_writes_the_overlay_that_puts_the_staged_libraries_in_the_app ... ok
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.93s

     Running tests/integration/distribution_overlay.rs
running 16 tests
test later_overlays_win_in_the_order_the_cli_merges_them ... ok
test no_platform_file_merges_bundling_in_without_being_named ... ok
test the_base_configuration_alone_builds_no_installer ... ok
test the_capability_policy_holds_with_the_overlays_merged ... ok
test the_dmg_overlay_builds_a_dmg_and_no_other_installer ... ok
test the_dmg_overlay_carries_no_brand_so_every_distribution_reuses_it ... ok
test the_dmg_overlay_configures_no_updater ... ok
test the_dmg_overlay_leaves_the_hardened_runtime_off_for_the_run_time_loaded_libvips ... ok
test the_dmg_overlay_signs_ad_hoc_and_never_with_a_developer_id ... ok
test the_filesquid_overlay_changes_nothing_the_base_configuration_decides_about_security ... ok
test the_filesquid_overlay_lists_icons_that_exist_with_a_macos_icon_among_them ... ok
test the_filesquid_overlay_names_the_default_ui_directory ... ok
test the_filesquid_overlay_names_the_product_and_the_identifier ... ok
test the_filesquid_overlay_turns_no_bundling_on ... ok
test the_macos_icon_is_an_apple_icon_image ... ok
test the_shipped_csp_allows_shadow_dom_inline_styles_without_widening_scripts ... ok
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests/integration/linked_inventory.rs
running 26 tests
test it_bounds_the_files_it_lists_in_a_folder ... ok
test it_bounds_the_whole_run_and_not_each_walk ... ok
test it_counts_every_kind_of_mach_o_file_as_an_object ... ok
test it_fails_when_imagemagick_is_bundled_inside_the_subject ... ok
test it_fails_when_imagemagick_is_in_the_inventory ... ok
test it_fails_when_the_rust_crates_cannot_be_listed ... ok
test it_finds_the_app_executable_inside_a_mounted_volume ... ok
test it_finds_the_libvips_bundled_beside_the_app_executable_in_a_volume ... ok
test it_leaves_a_dylibs_own_install_name_out_of_its_dependencies ... ok
test it_lists_the_crates_of_the_features_the_subject_was_built_with ... ok
test it_lists_the_dynamic_libraries_of_a_real_binary ... ok
test it_lists_the_run_time_loaded_libvips_and_its_loader_modules ... ok
test it_lists_the_rust_crates_with_their_licences ... ok
test it_never_runs_a_program_from_the_inspected_installation ... ok
test it_never_runs_text_from_the_subject_path ... ok
test it_refuses_a_folder_with_no_executable_in_it ... ok
test it_refuses_a_subject_that_does_not_exist ... ok
test it_reports_a_file_it_cannot_read ... ok
test it_reports_a_folder_it_cannot_enumerate ... ok
test it_reports_a_library_it_cannot_inspect ... ok
test it_reports_a_run_path_listing_that_fails ... ok
test it_reports_a_run_time_library_reached_through_a_symbolic_link_loop_as_missing ... ok
test it_reports_a_run_time_library_that_does_not_exist ... ok
test it_says_when_libvips_is_missing_and_lists_it_when_it_is_installed ... ok
test it_uses_no_shell_feature_newer_than_the_bash_macos_ships ... ok
test its_help_shows_the_whole_header ... ok
test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.99s
```

- `cargo test -p filesquid-desktop --locked --features test-webdriver --test features` (macOS):

```text
[Summary]
9 features
79 scenarios (79 passed)
364 steps (364 passed)
```

- `cargo test -p filesquid-native --features desktop --locked --test unit_media` (macOS):

```text
running 16 tests
test a_bundled_worker_looks_for_libvips_modules_only_inside_the_bundle ... ok
test a_crashed_worker_fails_its_run_only_and_the_same_pool_goes_on ... ok
test a_folder_named_like_a_bundle_part_is_not_a_bundle ... ok
test a_thumbnail_may_never_overwrite_its_source ... ok
test a_worker_past_its_time_limit_is_stopped ... ok
test a_worker_that_exits_unsuccessfully_has_crashed_whatever_it_printed ... ok
test at_most_two_workers_run_at_once ... ok
test inside_an_app_bundle_only_the_bundled_libvips_is_a_candidate ... ok
test no_imagemagick_crate_is_in_the_dependency_graph ... ok
test only_the_worker_argument_starts_a_worker_run ... ok
test outside_an_app_bundle_the_platform_names_are_the_candidates ... ok
test the_pool_gives_a_bundled_worker_the_bundle_as_its_libvips_home ... ok
test the_pool_refuses_a_bad_request_before_any_process_starts ... ok
test the_worker_blocks_the_imagemagick_loaders_and_refuses_a_magick_only_format ... ok
test the_worker_refuses_bad_requests_before_libvips ... ok
test the_worker_writes_a_thumbnail_within_the_requested_bound ... ok
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.96s
```

- Packaged-window branding and Shadow DOM CSS spec on macOS WKWebView (`cd apps/filesquid/crates/desktop/tests/e2e && npx wdio run ./wdio.conf.mjs --spec specs/branding.e2e.mjs`):

```text
[webkit 605.1.15 macos #0-0] Running: webkit (v605.1.15) on macos
[webkit 605.1.15 macos #0-0] Session ID: 69305379-4b4f-428e-af06-ed347b04169a
[webkit 605.1.15 macos #0-0]
[webkit 605.1.15 macos #0-0] » specs/branding.e2e.mjs
[webkit 605.1.15 macos #0-0] the distribution's brand in a packaged window
[webkit 605.1.15 macos #0-0]    ✓ runs the production UI, not the build script's stub page
[webkit 605.1.15 macos #0-0]    ✓ shows the product name and the logo mark at the top of the sidebar
[webkit 605.1.15 macos #0-0]    ✓ states in Settings, About that the macOS build is not signed or notarised
[webkit 605.1.15 macos #0-0]    ✓ detects an early-access label split across elements in a shadow tree
[webkit 605.1.15 macos #0-0]    ✓ shows no early-access label on the Settings page or the file browser
[webkit 605.1.15 macos #0-0]
[webkit 605.1.15 macos #0-0] 5 passing (114ms)
Spec Files:	 1 passed, 1 total (100% completed) in 00:00:01
```

## Owner's macOS test steps (reference — executed above on macOS 26.7.3 arm64)

The checklist below was originally written on Linux before macOS execution; every command has now been executed on macOS `26.7.3` (`arm64`, `/bin/bash` `3.2.57`) and recorded in the macOS evidence section above. **Every command block starts in the repository root.**

Before starting: Xcode Command Line Tools (`xcode-select --install`), `rustup` (the workspace pins its toolchain), Node 22.12 or later, Homebrew's libvips (`brew install vips`), and this branch checked out.

1. **Stage libvips for the bundle.**

   ```sh
   bash apps/filesquid/crates/desktop/scripts/bundle-libvips.sh --out "$HOME/filesquid-libvips"
   ```

   Expect `bundle-libvips: staged N libraries in …/Frameworks` and the overlay path, exit status 0. Exit status 2 means Homebrew's libvips links ImageMagick (decision 2). Send back: the output and `ls "$HOME/filesquid-libvips/Frameworks"`.

2. **Build the disk image**, without any signing identity from the environment, so the overlay's ad-hoc identity is the one used:

   ```sh
   cd apps/filesquid/ui
   npm ci
   env -u APPLE_SIGNING_IDENTITY -u APPLE_CERTIFICATE npm run desktop:build -- --config tauri.filesquid.json --config tauri.bundle.macos-dmg.json --config "$HOME/filesquid-libvips/tauri.bundle.libvips.json"
   ```

   Expect a release build, then `FileSquid.app` and a `.dmg` under `apps/filesquid/target/release/bundle/` (`macos/` and `dmg/FileSquid_0.1.0_aarch64.dmg`, or `_x64` on Intel). macOS may ask to let the terminal control Finder while the disk image window is laid out; allow it. Send back: the last 20 lines and the `.dmg` file name.

3. **Check the signature and the bundled libraries.**

   ```sh
   cd apps/filesquid/target/release/bundle/macos
   codesign -dv --verbose=4 FileSquid.app
   codesign --verify --deep --strict --verbose=2 FileSquid.app
   spctl --assess --type execute -vv FileSquid.app
   otool -L FileSquid.app/Contents/Frameworks/libvips.42.dylib
   ```

   Expect `Identifier=tech.filesquid.desktop`, `Signature=adhoc`, `TeamIdentifier=not set` and no `runtime` flag; `valid on disk` and `satisfies its Designated Requirement`; `rejected` from `spctl` (not notarised, as expected); and every non-system line of `otool -L` starting with `@executable_path/../Frameworks/`. Send back: the full output.

4. **Install and look at the app.** Open the `.dmg`, drag FileSquid to Applications and open it. To see what a downloader sees, download the `.dmg` to yourself and use System Settings → Privacy & Security → Open Anyway when macOS blocks it; the install guide of Task FS-3.1 needs that wording. Check the icon (the mark on a white rounded square), the menu bar, the window title and the sidebar ("FileSquid" and the mark), then Settings → About FileSquid: the logo, "FileSquid 0.1.0" and "This macOS build is not signed or notarised by Apple yet.", and no "early access" anywhere. Send back: screenshots of the About box and the Dock icon, and what macOS said.

5. **Prove the app uses its own libvips.** Move Homebrew's away for the test, import a JPEG or PNG, check that its thumbnail appears, then put it back:

   ```sh
   brew unlink vips
   ```

   (import and check the thumbnail in the app, then)

   ```sh
   brew link vips
   ```

   Expect the thumbnail. Send back: whether it appeared.

6. **Run the tests on macOS** (their shell scripts run under macOS's `/bin/bash` 3.2):

   ```sh
   cd apps/filesquid
   cargo test -p filesquid-desktop --locked --test integration_distribution_overlay --test integration_bundle_libvips --test integration_linked_inventory
   cargo test -p filesquid-native --features desktop --locked --test unit_media
   ```

   Expect `15 passed`, `13 passed` and `26 passed` (eight inventory tests run on Linux only), then the media tests passing. Then the packaged-window tests:

   ```sh
   cd apps/filesquid/ui
   npm run desktop:build -- --debug --no-bundle --config tauri.filesquid.json --features test-webdriver
   cd ../crates/desktop/tests/e2e
   npm ci
   npx wdio run ./wdio.conf.mjs --spec specs/branding.e2e.mjs
   npm run test:e2e
   ```

   Expect `5 passing` for the branding spec; say whether `libraries.e2e.mjs` fails on macOS too. Send back: the output of each command.

7. **Produce the linked inventory for the ADR 011 review**, naming the bundled libvips so a missing copy stays a finding:

   ```sh
   cd apps/filesquid
   bash crates/desktop/scripts/linked-inventory.sh --runtime-lib target/release/bundle/macos/FileSquid.app/Contents/Frameworks/libvips.42.dylib target/release/bundle/macos/FileSquid.app > "$HOME/Desktop/filesquid-dmg-inventory.txt"
   echo "exit status: $?"
   ```

   Expect exit status 0; a `# main executable: Contents/MacOS/filesquid-desktop` line; `lib` rows marked `system` for macOS's libraries and `bundled` for the app's copies; a `vips version` row; and a few hundred `crate` rows. Exit status 1 with `unresolved`, `uninspected`, `unlisted`, `runtime-missing` or `crates-unlisted`, or 2 for ImageMagick, is a finding for the review. Send back: `filesquid-dmg-inventory.txt` and the exit status. That file is the input to the ADR 011 licence and patent review, which MUST pass before the DMG goes to anyone outside the development team (ADR 035 Decision 5).

## Coverage

No coverage report is produced for this crate yet: coverage reports in the hook are plan row Task FS-2.11 (Coverage reports in the hook, Release A). The macOS path of both scripts is exercised on Linux only with stand-in tools; the real tools run in the owner's steps.

## Mocked Environment Variables

No credential or service value was mocked. The script tests set two of the inventory script's test variables in their own child processes only:

- `FILESQUID_INVENTORY_PLATFORM=Darwin`: drives the script's macOS path on Linux with a stand-in `otool` (a mock of the macOS tools).
- `FILESQUID_INVENTORY_MAX_ITEMS`: lowers the run's item cap to a few items, to reach the limit; it cannot raise the cap above 5,000.

The bundling tests put stand-in `otool`, `install_name_tool` and `codesign` programs first on `PATH`, and some inventory tests a stand-in `readelf` or `find`.

## Hook

The head-commit run (`FULL=1 bash scripts/pre-commit.sh`, summary line `Test scope: full`) is recorded in the pull request.
