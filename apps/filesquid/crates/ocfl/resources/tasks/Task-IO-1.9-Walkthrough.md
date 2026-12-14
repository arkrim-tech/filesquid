# Task IO-1.9 Walkthrough: Discover the object roots of a storage root without reading inside the objects

Branch `feat/io-1.9-bounded-object-root-discovery`. Module task [IO-1.9](../plan.md) of global Task FS-2.12 ([implementation plan](../../../../../../resources/implementation-plan.md)).

Tests were written first (`tests/integration/bounded_discovery.rs` and `tests/features/bounded_discovery_OCFL-S-004.feature`), verified to fail before implementation, and then made to pass.

## OCFL-S-004: Logical state MUST be inventory-driven at a caller-pinned version; stream logical files; enumerate committed logical state; bounded paged object-root discovery without reading inside objects

| Constraint | Implementation | Test |
|---|---|---|
| Descend storage hierarchy one directory level at a time and stop at directories holding an object declaration (`0=ocfl_object_*`), never listing or reading inside objects | `StorageBackend::list_dir` and `StorageBackend::check_hierarchy_level` (with `O(k log N)` `BTreeMap::range` jump override on `MemoryBackend` and single-level `fs::read_dir` override on `FsBackend`); `ObjectRootDiscovery` in `src/read/discover.rs` fast-paths `exists("<dir>/0=ocfl_object_1.1")` and stops at any `0=ocfl_object_*` directory | `counting_backend_shows_zero_keys_listed_inside_objects`; BDD `Object roots are discovered in lexical order in pages without reading inside objects` |
| 100,000 one-version objects open and page on both filesystem and in-memory backends in lexical order, every root once | `StorageRoot::discover` / `ObjectRootDiscovery::next_page` and `StorageRoot::open`; prefix-sibling deferral (`defer_if_prefix_sibling`) guarantees exact lexical byte order even for hyphen/dot sibling prefixes (`ab-2 < ab/obj1`) | `hundred_thousand_objects_open_and_page_on_memory_backend`, `hundred_thousand_objects_open_and_page_on_fs_backend`, `lexical_order_handles_prefix_siblings_with_hyphens` |
| Paged discovery call beside `StorageRoot::open`: caller passes previous page's last object root (`Option<&str>`, `None` for first page), engine holds at most one page in memory | `StorageRoot::discover`, `StorageRoot::discover_with_bounds`, `ObjectRootDiscovery::next_page(&mut self, start_after: Option<&str>) -> Result<ObjectRootsPage, ReadError>`, and stateless `StorageRoot::discover_objects_page` / `discover_objects_page_with_bounds` | `hundred_thousand_objects_open_and_page_on_memory_backend`, `hundred_thousand_objects_open_and_page_on_fs_backend`, `stateless_discover_objects_page_and_with_bounds_work`, `object_root_bound_fails_the_page_that_hits_it_and_whole_list_fails_without_partial` |
| Whole-list call fails as a whole at a bound with no partial list | `StorageRoot::open` / `StorageRoot::open_with_bounds` drains pages in a bounded loop and returns `Err` on any bound hit without returning a partial list | `object_root_bound_fails_the_page_that_hits_it_and_whole_list_fails_without_partial` |
| Named constant bounds with test seam (`AGENTS.md` §22) | `MAX_OBJECT_ROOTS_PAGE = 1_000`, `MAX_DIR_ENTRIES = 1_050_000`, `MAX_DISCOVERY_DEPTH = 64`, `MAX_STORAGE_ROOT_OBJECTS = 1_049_000` (leaving headroom below `MAX_DIR_ENTRIES` for root declarations and extensions in a flat root), and `DiscoveryBounds` (validated to allow lowering only, never raising above crate constants) | `named_constants_meet_srs_requirements`, `object_root_bound_fails_the_page_that_hits_it_and_whole_list_fails_without_partial`, `directory_level_entry_bound_is_refused_on_memory_and_fs`, `hierarchy_deeper_than_64_is_refused` |
| Safe path when a bound is hit: failing page returns `StorageError::LimitExceeded` naming the bound, never answered as complete; earlier pages stay valid | `ObjectRootDiscovery::next_page` returns earlier pages intact, keeps `next: Some(...)` while unvisited directories remain, and fails the page reaching `max_objects + 1`, `max_dir_entries + 1`, or `max_depth + 1` | `object_root_bound_fails_the_page_that_hits_it_and_whole_list_fails_without_partial` (both non-multiple `max_objects = 5, max_page = 2` and exact multiple `max_objects = 4, max_page = 2`), `directory_level_entry_bound_is_refused_on_memory_and_fs`, `hierarchy_deeper_than_64_is_refused` |
| `extensions/` at storage root accepted, not searched for objects, never written; file directly in `extensions/` still opens and validation reports `E112`; unknown files directly in storage root ignored (OCFL 1.1 §§4.1, 4.4) | `ObjectRootDiscovery::open` skips `extensions` and ignores unknown root files; `validate_storage_root` (`src/validate/storage_root.rs`) reports `E112` for files directly in `extensions/` and `W016` for unregistered extension sub-directory names | `extensions_directory_is_accepted_not_searched_never_written_and_validated`; BDD `Storage root extensions and unknown files are accepted without being searched or written` and `A file directly in extensions still opens and storage-root validation reports E112` |

## OCFL-S-001: Git MUST NOT be the OCFL library; `.git` MUST NOT appear in an OCFL object or storage root; no hard links, soft links, or empty directories in the storage hierarchy

- `.git` in the storage root, in any intermediate hierarchy directory above object roots, or in an object root is refused at open (`reject_git_entry`, `reject_git_in_root`).
- Soft links, hard links, non-regular entries, and empty directories above object roots are refused at open via `StorageBackend::check_hierarchy_level`.
- `.git`, links, and empty directories inside an object are refused when that object is opened (`Object::open`), validated (`validate_object`), or enumerated (`StorageRoot::enumerate`).
- Covered by `guards_above_objects_fail_at_open_and_guards_inside_objects_fail_on_object_access` and all existing `unit_git_guard`, `integration_hierarchy_guard`, `integration_enumerate_state`, and `git_guard_OCFL-S-001.feature` tests passing unchanged.

## OCFL-S-003: Generic OCFL 1.1 default public API

- Zero FileSquid application-layer or distribution types added.
- Compiles cleanly for `wasm32-unknown-unknown` with `--no-default-features`.

## What changed

- `src/storage/types.rs`, `src/storage/backend.rs`, `src/storage/mod.rs`: added `MAX_DIR_ENTRIES`, `DirEntries`, `check_dir_request`, and default `StorageBackend::{list_dir, check_hierarchy_level}`.
- `src/storage/memory.rs`: implemented `MemoryBackend::list_dir` with `O(k log N)` `BTreeMap::range` jumps past sub-directories; optimized `MemoryBackend::list` to use `BTreeMap::range`.
- `src/storage/fs/{audit.rs, walk.rs, mod.rs}`: implemented single-level `audit_dir_level`, `read_dir_level`, `FsBackend::check_hierarchy_level`, and `FsBackend::list_dir`.
- `src/read/discover.rs`, `src/read/root.rs`, `src/read/mod.rs`, `src/lib.rs`: added `MAX_OBJECT_ROOTS_PAGE`, `MAX_DIR_ENTRIES`, `MAX_DISCOVERY_DEPTH`, `MAX_STORAGE_ROOT_OBJECTS`, `DiscoveryBounds`, `ObjectRootsPage`, `ObjectRootDiscovery`, and `StorageRoot::{discover, discover_with_bounds, open_with_bounds, discover_objects_page, discover_objects_page_with_bounds}`; re-implemented `StorageRoot::open` over bounded paged discovery.
- `src/validate/storage_root.rs`, `src/validate/root.rs`, `src/validate/mod.rs`: added `validate_storage_root` (`E069`, `E080`, `E090`, `E024`, `E112`, `W016`).
- `src/guard.rs`: kept `check_storage_root` intact and narrowed internal-only `Layout` helpers to private/`#[cfg(test)]`.
- `tests/integration/bounded_discovery.rs`, `tests/features/bounded_discovery_OCFL-S-004.feature`, `tests/support/discovery_steps.rs`, `tests/support/counting_backend.rs`, `tests/features.rs`, `Cargo.toml`: added integration and BDD tests.
- `README.md`, `resources/plan.md`: documented bounded paged discovery, `validate_storage_root`, `IO-D.1` trait note, and ticked `IO-1.9`.

## Verification

### `cargo test -p filesquid-ocfl --test integration_bounded_discovery --locked`

```text
running 11 tests
test named_constants_meet_srs_requirements ... ok
test counting_backend_shows_zero_keys_listed_inside_objects ... ok
test extensions_directory_is_accepted_not_searched_never_written_and_validated ... ok
test lexical_order_handles_prefix_siblings_with_hyphens ... ok
test object_root_bound_fails_the_page_that_hits_it_and_whole_list_fails_without_partial ... ok
test stateless_discover_objects_page_and_with_bounds_work ... ok
test hierarchy_deeper_than_64_is_refused ... ok
test guards_above_objects_fail_at_open_and_guards_inside_objects_fail_on_object_access ... ok
test directory_level_entry_bound_is_refused_on_memory_and_fs ... ok
test hundred_thousand_objects_open_and_page_on_memory_backend ... ok
test hundred_thousand_objects_open_and_page_on_fs_backend ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

### `cargo test -p filesquid-ocfl --test features --locked`

```text
[Summary]
19 features
177 scenarios (174 passed, 3 skipped)
842 steps (839 passed, 3 skipped)
```

*(3 skipped scenarios are the community external validator scenarios when neither `ocfl-py` nor `rocfl` is installed in the environment.)*

### `cargo check -p filesquid-ocfl --no-default-features --target wasm32-unknown-unknown --locked`

```text
Finished `dev` profile [unoptimized] target(s) in 1.88s
```

### Full pre-commit gate (`FULL=1 bash scripts/pre-commit.sh`)

```text
changed_scope: full (FULL=1 is set)
✅ Branch Validation passed.
✅ ./apps/filesquid/ui uniquely bound to 5173
✅ ./apps/filesquid/ui uniquely bound to 4173
✅ ./apps/imagesquid uniquely bound to 5174
✅ ./apps/imagesquid uniquely bound to 4174
✅ filesquid-server uniquely bound to 8083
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
⏭️  Skipped: ESLint, TypeScript, Vitest and Playwright e2e in apps/imagesquid (not run by the hook during the MVP (owner decision 2026-10-23); @filesquid/ui's distribution-table test checks its label table and token file)
✅ Clippy passed.
✅ Workspace tests passed.
✅ Module crate alone: filesquid-core passed.
✅ Module crate alone: filesquid-ocfl passed.
✅ Module crate alone: filesquid-metadata passed.
✅ Module crate alone: filesquid-c2pa passed.
✅ Module crate alone: filesquid-prov passed.
✅ Module crate alone: filesquid-api passed.
✅ Module crate alone: filesquid-native passed.
✅ Clippy (filesquid-metadata, all features) passed.
✅ Tests (filesquid-metadata, all features) passed.
✅ wasm32 build (filesquid-metadata, default features off) passed.
✅ wasm32 build (filesquid-metadata, ocfl feature) passed.
✅ Clippy (filesquid-prov, all features) passed.
✅ Tests (filesquid-prov, all features) passed.
✅ wasm32 build (filesquid-prov) passed.
✅ wasm32 build (filesquid-prov, ocfl feature) passed.
✅ Rustdoc passed.
✅ Clippy (desktop, test-instrumented) passed.
✅ Desktop tests (test-instrumented) passed.
✅ ESLint passed.
✅ TypeScript passed.
✅ Vitest passed.
ℹ️  Playwright e2e skipped for apps/filesquid/ui (set FILESQUID_E2E=1 to run).
ℹ️  Desktop packaged-window e2e skipped (set FILESQUID_DESKTOP_E2E=1 to run).
✅ Lint and test validation passed (test scope: full).
========================================
✅ All Pre-Commit Hooks Passed! Test scope: full
========================================
```

*(Rust coverage tools `cargo-llvm-cov` and `cargo-tarpaulin` are not installed in this environment, so a Rust line-coverage report was not run. Structured JUnit reports for `@filesquid/ui` Vitest were generated under `apps/filesquid/ui/tests/allure-results/vitest-junit.xml`.)*
