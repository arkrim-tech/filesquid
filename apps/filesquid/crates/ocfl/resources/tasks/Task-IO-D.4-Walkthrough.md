# Task IO-D.4 Walkthrough: `fsquid` OCFL commands and Linux release binary

Branch `feat/io-d.4-fsquid-ocfl-cli-linux-binaries`. Module task [IO-D.4](../plan.md), the one row of global Task FS-3.3 that Task AN-1.9 needs ([implementation plan](../../../../../../resources/implementation-plan.md#task-fs-3.3)). Global Task FS-3.3 stays open.

Not done here, and moved to the new row [IO-D.5](../plan.md): the macOS and Windows binaries and the publication of a GitHub Release. The owner tied the Windows binary to Release 0.5.0 or later on 2026-12-12 (verbatim: "tie IO-D.5 Windows to Release 0.5.0 or later"), and the row says so. No release was published, no hosted workflow was added, nothing is signed, and no built binary is committed.

## SRS-F-051: OCFL module

[SRS-F-051](../../../../../../resources/srs.md#srs-f-051-ocfl-module), [PRD F-051](../../../../../../resources/prd.md#f-051-ocfl-module). The module's commands now run in `fsquid`. This crate still ships no binary.

## OCFL-S-015: Change-model API (stage, status, diff, commit, log, checkout, revert and reinstate; one version per publication; staging and checkout outside the storage root; `fsquid` uses only the public API)

`src/cli/` holds the command runner, `filesquid_ocfl::cli::run`. Before this task `main` had no OCFL command, so all eleven are new.

| Constraint | Implementation | Test |
|---|---|---|
| stage, status, diff (staged, and two versions), commit, log, checkout, revert, reinstate | `cli/change.rs` over `ChangeModel`; `log` in `cli/read.rs` over `Object::history` | `status_and_diff_show_the_staged_changes`, `diff_compares_two_versions`, `log_lists_versions_newest_first_with_user_and_message`, `checkout_writes_a_version_outside_the_object`, `revert_publishes_one_new_version_and_keeps_the_earlier_ones`, `reinstate_brings_a_path_of_an_earlier_version_back`, `one_file_can_be_staged_removed_renamed_and_the_staging_reset` |
| list, cat and `fsquid ocfl validate` (row text) | `cli/read.rs` over `Object::state`, `Object::stream_file`, `validate_object` and `StorageRoot` | `list_prints_the_digest_and_path_of_each_logical_file`, `cat_prints_the_bytes_of_a_logical_file`, `validate_reports_each_broken_rule_and_exits_1`, `warnings_are_printed_and_do_not_fail_validation`, `validate_and_list_cover_every_object_of_a_storage_root`, `a_directory_that_is_not_a_storage_root_is_refused` |
| One version per commit, revert or reinstate; none when the state is unchanged | `report_publication`: exit code 1 and `nothing to commit` for `ChangeError::NothingToCommit` | `revert_publishes_one_new_version_and_keeps_the_earlier_ones` (a second revert publishes no `v4`), `a_commit_with_nothing_staged_publishes_nothing` |
| Revert and reinstate never modify earlier versions | the change model; the runner adds nothing | `revert_...`: the `v1` and `v2` inventories are byte-identical afterwards and `v3` has no content directory |
| Staging and checkout output outside the storage root; staging is not an OCFL extension | staging under `ocfl-changes/<sha256 of the object directory>` in the work directory of the system temporary directory; `checkout` refuses a destination inside the object directory before the change model's own guard | `stage_and_commit_create_an_object_the_validator_accepts` (the object directory holds only the declaration, the inventory, its sidecar and `v1`), `checkout_into_an_ocfl_root_is_refused_before_anything_is_written` |
| Reading needs no staging data | `log`, `list`, `cat` and `validate` open only the object directory | the read tests above |
| `fsquid` uses only the public API | `src/cli/` calls `ChangeModel`, `Object`, `StorageRoot`, `validate_object`, `FsBackend`, `LeaseStore` and `reject_git_in_ocfl_root` | the existing scenario "Storage goes through one async backend interface" scans every source file outside `storage/fs/` and `logical_file.rs`, so it now also fails if `src/cli/` names `std::fs` or `std::process` |

Staging area: the format of the change model ([README "Change model"](../../README.md#change-model)) under one prefix per object directory, so `stage` and `commit` can be separate runs.

Decisions in the runner:

- A directory with no files, or one that equals, contains or lies inside the object root, is refused by `stage <directory>`, so a mistyped path cannot stage the removal of every file or stage the object's own internals (`stage_refuses_an_empty_directory_and_any_overlap_with_the_object`).
- `--id` is needed on every command that opens a directory without an object, the first `commit` included (`a_new_object_needs_an_identifier_and_an_existing_one_checks_it`).
- Control characters in paths, messages, findings and error chains are printed escaped (`control_characters_in_a_logical_path_are_escaped_when_printed`, `error_text_escapes_control_characters_in_the_chain`).
- `--` ends option parsing so positional arguments starting with `-` can be passed, and unknown `--`-prefixed tokens are refused as flag values (`double_dash_ends_options_for_dash_prefixed_positionals`, `unknown_double_dash_tokens_are_refused_as_flag_values`, `cat_emits_no_bytes_for_a_corrupted_file_and_accepts_dash_prefixed_paths`).
- `cat` verifies the file's digest before emitting bytes so a corrupted object never writes partial bytes to stdout (`cat_emits_no_bytes_for_a_corrupted_file_and_accepts_dash_prefixed_paths`).

## OCFL-S-016: Concurrent commits (every commit through the `vN` reservation and head compare-and-swap)

The runner reserves versions in `leases/<sha256 of the object directory>` of the work directory `filesquid-metadata` in the system temporary directory. That is the place the metadata commands of `fsquid` already use, so every `fsquid` writer of one object directory is refused while another writer holds the reservation. `a_held_version_reservation_refuses_the_commit` (this crate) and `a_held_reservation_refuses_ocfl_and_metadata_writers_alike` (`filesquid-cli`, with the built binary) hold a reservation there: `fsquid ocfl commit` and `fsquid set` are both refused, nothing is published, and the commit succeeds once the reservation is released.

## OCFL-S-006: `fsquid` binaries are built by `filesquid-cli`; this crate ships no binary

`filesquid-cli` registers the `ocfl` group in `MODULES` and gains `fsquid --version` (`-V`), which needs no journal. The existing guard `fsquid_is_the_only_cli_binary_in_the_workspace` still passes.

## OCFL-S-011: Fixture pinning and handling (fixtures are test data, never loaded by the library or CLI at runtime)

The command runner reads no fixture. The tests and the check step of the build script copy the pinned `good-objects` into a temporary storage root.

## SRS-F-050: FileSquid platform and distributions (one `fsquid` CLI, ADR 036)

[SRS-F-050](../../../../../../resources/srs.md#srs-f-050-filesquid-platform-and-distributions), [ADR 036](../../../../../../resources/architecture/036-single-fsquid-cli.md).

| Decision of ADR 036 | Test (`filesquid-cli`) |
|---|---|
| 3 and 4: a unique command runs at the top level and in its group | `ocfl_commands_run_at_top_level_and_in_their_group`, `every_ocfl_command_of_adr_036_is_routed` |
| 5: `validate` always needs its group | `validate_names_both_grouped_forms`, `validate_without_its_module_names_both_grouped_forms` |
| 6: collision guard | the existing `shared_command_names_are_qualifier_only` and `module_names_are_not_command_names`; the OCFL group does not list `help` as a command, so no name is shared but `validate` |
| 8: journaled commands | `stage_and_commit_are_journaled_with_opaque_ids_only` (`cli.ocfl.stage` and `cli.ocfl.commit`, the object identifier and version, no path), `an_invalid_object_fails_validation_and_is_journaled`, `the_binary_validates_a_fixture_storage_root` (a clean validation writes no entry) |

`stage` and `checkout` are listed as file writers, because they write outside the object; the publishing commands are seen through the object's committed head.

No daemon and no listening socket: `fsquid_starts_no_listener_and_no_background_process` fails when a source file of `filesquid-cli`, `filesquid-ocfl`, or `filesquid-metadata` names a network listener, a spawned thread or process, or an async runtime.

## TDD

The command runner's tests were written first and run before the module existed:

```text
error[E0432]: unresolved import `filesquid_ocfl::cli`
  --> crates/ocfl/tests/integration/cli_commands.rs:12:21
   |
12 | use filesquid_ocfl::cli::{lease_prefix, object_dirs, run_to, COMMANDS, USAGE, WORK_DIR};
   |                     ^^^ could not find `cli` in `filesquid_ocfl`
error: could not compile `filesquid-ocfl` (test "integration_cli_commands") due to 1 previous error
```

The first run against the implementation failed 17 of 23 tests. Two causes were in the tests (they expected a sha512 sidecar and a warning-free `valid`; the engine writes sha256 objects, which carry W004) and were corrected. One was a design point: the first `commit` of a new object needs `--id`, which the tests and the documentation now say. The `filesquid-cli` tests and the Cucumber steps were written before the registration, but their failing state was not run separately.

## Test runs

Paths are shortened: `<target>` is the Cargo target directory, `<repo>` the checkout and `<tmp>` the temporary directory.

Pre-commit gate scope (`bash scripts/changed_scope.sh`): `Test scope: full` (`apps/filesquid/Cargo.lock` and `scripts/build-fsquid-release.sh` changed).

Targeted gates verified on the Round 1 review-fix commit:
- `cargo fmt --all -- --check`: passed
- `cargo clippy -p filesquid-ocfl -p filesquid-cli --all-targets --locked -- -D warnings`: passed
- `cargo test -p filesquid-ocfl -p filesquid-cli --locked`: passed (full raw output below)
- `bash scripts/verify_docs.sh`: passed
- `bash scripts/verify_changed_scope.sh`: passed (181 assertions)
- `bash scripts/verify_srs_traceability.sh`: passed (102 PRD requirements, 91 resolved SRS references)
- `bash scripts/verify_relative_links.sh`: passed
- `FULL=1 bash scripts/pre-commit.sh`: `✅ All Pre-Commit Hooks Passed! Test scope: full` (head commit verified before push).

Full raw output of `cargo test -p filesquid-ocfl -p filesquid-cli --locked`:

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.57s
     Running unittests src/lib.rs (<target>/debug/deps/filesquid_cli-bf1dc8ea655f6c29)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (<target>/debug/deps/fsquid-6ecfbfb71afc3c9b)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/features.rs (<target>/debug/deps/features-d3f1fce63f9a5629)
Feature: Every fsquid command that changes something or fails is journaled
  Scenario: A command that commits is journaled once with opaque IDs only
fsquid ocfl — OCFL 1.1 objects and storage roots (via filesquid-ocfl)

Usage:
  fsquid <command> [args] [--object <dir>] [--id <object-id>]
  fsquid ocfl <command> [args] [--object <dir>] [--id <object-id>]

Commands:
  stage <directory>       Stage a directory as the whole working state
  stage --file <file> --path <logical-path>
                          Stage one file as a logical path
  stage --remove <logical-path>
                          Stage the removal of a logical path
  stage --rename <from> <to>
                          Stage the rename of a logical path
  stage --reset           Discard everything staged
  status                  Print the staged changes, their base and the head
  diff [<from> <to>]      Print the staged changes, or the changes between
                          two versions
  commit [-m <message>] [--user-name <name>] [--user-address <uri>]
                          Publish the staged changes as one new version
  log                     Print the versions, newest first: version, created,
                          user and message, separated by tabs
  checkout <version> <directory>
                          Write a version's files to a directory outside
                          every OCFL root
  revert <version>        Publish a new version with the state of <version>
  reinstate <version> <logical-path>...
                          Publish a new version that brings paths of
                          <version> back
  list [<version>]        Print the sha256 digest and logical path of each
                          file (the head by default)
  list --root <dir>       Print the objects of a storage root: directory,
                          identifier and head, separated by tabs
  cat <logical-path> [--version <version>]
                          Write a logical file to standard output
  validate                Check the object against OCFL 1.1 and print each
                          finding (always run as `fsquid ocfl validate`)
  validate --root <dir>   Check every object of a storage root
  help                    Show this help

--object is an OCFL object directory (default `.`). --id names the object:
required to create one in a directory without an object, and checked
against an existing object's identifier. revert and reinstate take the
version flags of commit.

Staged changes are kept outside the object, in the system temporary
directory, until `commit` publishes them as one version. Earlier versions
are never modified. validate exits with 1 when it finds an error.
fsquid 0.1.0
dcterms:title is a valid term
fsquid metadata — metadata CRUD (via filesquid-ocfl)

Usage:
  fsquid <command> [args] [--object <dir>] [--id <object-id>]
  fsquid metadata <command> [args] [--object <dir>] [--id <object-id>]

Commands:
  extract <file>          Extract EXIF/ID3/XMP from a media file into metadata.md
  extract --file <logical-path>
                          Extract from a logical file of the object
  get [prefix:term]       Print populated statements (or one CURIE)
  set <prefix:term> <val> Set a statement and commit metadata.md
  export csv|xmp|json <path>  Write CSV, XMP or JSON sidecar interchange
  import csv|xmp|json <path>  Read CSV, XMP or JSON sidecar into metadata.md
  validate [prefix:term]  Check a term against the /terms/ register and the
                          namespace registry, or, without a term, every
                          statement of metadata.md; names each unregistered
                          prefix (always run as `fsquid metadata validate`)
  namespace register <prefix> <iri> [--terms a,b,...] [--custom]
                          Register an extension namespace (optional term
                          list) or, with --custom, declare a custom namespace
                          of free keys
  namespace list          Print the registered namespaces
  help                    Show this help

--object is an OCFL object directory (default `.`). --id names the object:
required to create one in a directory without an object, and checked
against an existing object's identifier.

--registry is the OCFL object directory that keeps the namespace registry
(namespaces.md); without it, the registry is the one in --object.
dcterms:, dc:, schema: and exif: are built in and cannot be registered.

JSON sidecars also take --file <logical-path>: the logical file of the
object's head whose SHA-256 digest binds the sidecar with the object
identifier. Import rejects a sidecar whose identifier or digest differs.

Canonical store: metadata.md (YAML front matter + Markdown body), a logical
file of the OCFL object. Each edit commits a new OCFL version; earlier
versions are never modified.
   ✔> Given a fresh FileSquid data directory
   ✔  When I set a title on a new object with fsquid
   ✔  Then the journal should hold one "cli.metadata.set" entry that "succeeded"
   ✔  And that entry should name the object and its version but no path or value
  Scenario: A command that changes nothing is not journaled
   ✔> Given a fresh FileSquid data directory
   ✔  When I set a title on a new object with fsquid
   ✔  And I set the same title again with fsquid
   ✔  And I read the title with fsquid
   ✔  Then the journal should hold 1 entry
  Scenario: A successful export writes a file outside the object and is journaled
   ✔> Given a fresh FileSquid data directory
   ✔  When I set a title on a new object with fsquid
   ✔  And I export the object's metadata as CSV with fsquid
   ✔  Then the journal should hold 2 entries
   ✔  And the last entry should be a "cli.metadata.export" entry that "succeeded"
  Scenario: fsquid writes beside a running desktop host
   ✔> Given a fresh FileSquid data directory
   ✔  Given another connection holds the journal open
   ✔  When I set a title on a new object with fsquid
   ✔  Then that connection should see the "cli.metadata.set" entry
  Scenario: A command line that names no module command is journaled as a failed route
   ✔> Given a fresh FileSquid data directory
   ✔  When I run the fsquid binary with "validate dcterms:title"
   ✔  Then the journal should hold one "cli.route" entry that "failed" with "module_required"
  Scenario: A journal that cannot be opened refuses the command
   ✔> Given a fresh FileSquid data directory
   ✔  Given a data directory that cannot hold a journal
   ✔  When I set a title on a new object with fsquid
   ✔  Then fsquid should refuse with one journal_unavailable line naming "cli.metadata.set"
   ✔  And no object should have been written
Feature: One command-line tool named fsquid
  Scenario: A command that only one module defines runs without the module name
   ✔  When I run fsquid with "get dcterms:title"
   ✔  Then the metadata module should handle it
  Scenario: Any command also runs with its module name
   ✔  When I run fsquid with "metadata get dcterms:title"
   ✔  Then the metadata module should handle it
  Scenario: validate always needs the module name
   ✔  When I run fsquid with "validate dcterms:title"
   ✔  Then fsquid should refuse and suggest "fsquid metadata validate"
  Scenario: validate names the OCFL group too
   ✔  When I run fsquid with "validate"
   ✔  Then fsquid should refuse and suggest "fsquid ocfl validate"
  Scenario: An OCFL command runs without the module name
   ✔  When I run fsquid with "log --object no-such-object"
   ✔  Then the ocfl module should handle it
  Scenario: An OCFL command also runs with its module name
   ✔  When I run fsquid with "ocfl help"
   ✔  Then the ocfl module should handle it
   ✔  And the command should succeed
   ✔  And the routed help should list stage, status, diff, commit, log, checkout, revert, reinstate, list, cat, and validate
  Scenario: fsquid prints its version
   ✔  When I run fsquid with "--version"
   ✔  Then the command should succeed
   ✔  And fsquid should resolve it to its version
  Scenario: validate runs with the module name
   ✔  When I run fsquid with "metadata validate dcterms:title"
   ✔  Then the command should succeed
  Scenario: A module name alone with help lists its commands
   ✔  When I run fsquid with "metadata help"
   ✔  Then the metadata module should handle it
   ✔  And the command should succeed
   ✔  And the routed help should list extract, get, set, export, import, and validate
  Scenario: An unknown command is reported
   ✔  When I run fsquid with "mods"
   ✔  Then fsquid should report an unknown command
  Scenario: fsquid is the only CLI binary
   ✔  When I list the CLI binaries the workspace builds
   ✔  Then the only CLI binary should be fsquid
[Summary]
2 features
17 scenarios (17 passed)
53 steps (53 passed)
     Running tests/integration/binary.rs (<target>/debug/deps/integration_binary-b879ed176b0156a0)

running 3 tests
test an_unopenable_journal_refuses_the_command_and_changes_nothing ... ok
test filesquid_data_dir_selects_the_journal ... ok
test a_command_runs_while_another_connection_holds_the_journal_in_wal_mode ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s

     Running tests/integration/ocfl_binary.rs (<target>/debug/deps/integration_ocfl_binary-f4712f63977a0d11)

running 6 tests
test the_binary_prints_its_version_without_a_journal ... ok
test validate_without_its_module_names_both_grouped_forms ... ok
test an_invalid_object_fails_validation_and_is_journaled ... ok
test stage_and_commit_are_journaled_with_opaque_ids_only ... ok
test the_binary_validates_a_fixture_storage_root ... ok
test a_held_reservation_refuses_ocfl_and_metadata_writers_alike ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

     Running tests/unit/journal.rs (<target>/debug/deps/unit_journal-c96d6602d0ae6366)

running 12 tests
test an_inventory_that_cannot_be_read_counts_as_unobserved ... ok
test an_unknown_command_leaves_one_failed_route_entry ... ok
test a_failed_file_writer_whose_entry_cannot_be_written_keeps_its_own_code ... ok
test validate_without_its_module_leaves_one_failed_route_entry ... ok
test a_refused_command_leaves_one_failed_entry_with_its_error_code ... ok
test a_journal_write_that_fails_after_a_commit_exits_non_zero_with_the_entry ... ok
test a_command_that_changes_nothing_leaves_no_entry ... ok
test a_command_that_commits_leaves_one_redacted_entry ... ok
test a_successful_export_writes_a_file_and_is_journaled ... ok
test a_failed_command_leaves_one_failed_entry ... ok
test a_failed_command_whose_entry_cannot_be_written_keeps_its_own_code ... ok
test a_registry_that_is_the_object_is_named_once ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.44s

     Running tests/unit/route.rs (<target>/debug/deps/unit_route-08496d922400113e)

running 17 tests
test module_names_are_not_command_names ... ok
test every_ocfl_command_of_adr_036_is_routed ... ok
test unique_command_runs_at_top_level ... ok
test bare_module_name_shows_module_help ... ok
test module_group_strips_the_module_name ... ok
test ocfl_commands_run_at_top_level_and_in_their_group ... ok
test the_ocfl_objects_a_command_names_are_read_for_the_journal ... ok
test shared_command_names_are_qualifier_only ... ok
test help_forms_resolve_to_help ... ok
test unknown_command_is_an_error ... ok
test usage_names_fsquid_and_both_forms ... ok
test validate_without_module_needs_the_module ... ok
test validate_names_both_grouped_forms ... ok
test version_forms_resolve_to_the_version ... ok
test validate_with_module_runs ... ok
test fsquid_is_the_only_cli_binary_in_the_workspace ... ok
test fsquid_starts_no_listener_and_no_background_process ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running unittests src/lib.rs (<target>/debug/deps/filesquid_ocfl-37468b7ee7e8fa5c)

running 55 tests
test cli::args::tests::a_flag_is_never_taken_as_a_value ... ok
test cli::args::tests::double_dash_ends_options_for_dash_prefixed_positionals ... ok
test change::index::tests::unknown_keys_and_bad_digests_are_refused ... ok
test change::index::tests::a_new_object_index_has_a_null_base ... ok
test cli::args::tests::positionals_and_flags_are_split ... ok
test cli::args::tests::unknown_and_repeated_flags_are_refused ... ok
test cli::args::tests::unknown_double_dash_tokens_are_refused_as_flag_values ... ok
test cli::change::tests::a_user_address_needs_a_user_name ... ok
test cli::text::tests::control_characters_are_escaped_and_other_text_is_kept ... ok
test cli::change::tests::stage_takes_exactly_one_action ... ok
test cli::text::tests::each_kind_of_change_has_its_line ... ok
test cli::text::tests::error_text_escapes_control_characters_in_the_chain ... ok
test change::delta::tests::a_change_back_to_older_content_writes_no_bytes ... ok
test guard::tests::only_outermost_object_roots_are_discovered ... ok
test change::delta::tests::digests_compare_without_case ... ok
test guard::tests::an_object_declared_at_the_storage_root_contains_everything_below ... ok
test change::delta::tests::an_unchanged_state_has_no_changes ... ok
test change::index::tests::staging_what_the_base_holds_unstages_the_path ... ok
test guard::tests::only_proper_ancestors_make_content ... ok
test change::delta::tests::several_paths_of_one_digest_pair_in_path_order ... ok
test change::index::tests::an_index_round_trips ... ok
test guard::tests::root_declaration_names_are_bounded ... ok
test guard::tests::the_outermost_git_segment_is_recorded ... ok
test inventory::paths::tests::conflicts_include_parents_that_sort_apart ... ok
test inventory::paths::tests::faults_are_classified ... ok
test logical_file::tests::dots_inside_a_name_are_allowed ... ok
test logical_file::tests::missing_git_is_ok ... ok
test storage::drive::tests::pending_futures_are_reported ... ok
test storage::drive::tests::ready_futures_return_their_output ... ok
test storage::fs::paths::tests::a_drive_segment_never_replaces_the_root ... ok
test storage::fs::paths::tests::windows_accepts_ordinary_names ... ok
test storage::fs::paths::tests::windows_rejects_device_names_and_trailing_dots ... ok
test storage::fs::paths::tests::windows_rejects_drive_prefixes_and_streams ... ok
test storage::fs::paths::tests::windows_rules_apply_only_on_windows ... ok
test storage::fs::paths::tests::missing_components_resolve_lexically ... ok
test storage::fs::internal::tests::cleanup_removes_the_file_it_created ... ok
test storage::fs::internal::tests::create_new_checked_creates_a_regular_file ... ok
test storage::whole::tests::a_change_and_change_back_during_a_read_is_not_mixed ... ok
test storage::whole::tests::a_missing_object_is_not_found ... ok
test storage::whole::tests::a_read_never_mixes_two_versions ... ok
test storage::whole::tests::a_stable_object_reads_in_one_pass ... ok
test storage::whole::tests::invalid_chunks_fail_even_for_empty_objects ... ok
test storage::whole::tests::an_object_that_keeps_changing_is_reported ... ok
test storage::fs::internal::tests::create_new_checked_never_follows_a_link ... ok
test storage::whole::tests::opaque_entity_tags_are_accepted ... ok
test validate::warnings::tests::malformed_characters_and_escapes_are_not_uris ... ok
test storage::fs::internal::tests::cleanup_never_removes_a_link ... ok
test storage::fs::internal::tests::create_new_checked_never_reuses_an_existing_entry ... ok
test validate::warnings::tests::uris_need_a_scheme_and_a_rest ... ok
test storage::fs::internal::tests::cleanup_never_removes_a_replacement ... ok
test storage::fs::tests::fresh_instances_on_one_root_never_share_a_sequence_number ... ok
test storage::fs::uploads::tests::a_part_racing_an_abort_never_brings_the_upload_back ... ok
test storage::fs::tests::concurrent_instances_on_one_root_never_repeat_a_suffix ... ok
test storage::whole::tests::large_buffers_are_written_through_multipart ... ok
test storage::fs::uploads::tests::an_abort_that_cannot_remove_its_directory_stops_and_stays_closed ... ok

test result: ok. 55 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s

     Running tests/features.rs (<target>/debug/deps/features-8319e6739e7e43c9)
Feature: OCFL 1.1 community fixture conformance
  Scenario: Valid OCFL 1.1 fixture objects pass validation
   ✔  Given the pinned OCFL 1.1 community fixtures
SKIPPED community OCFL validation (OCFL-S-010 (b)): no validator found; install ocfl-py (`pip install ocfl-py`, provides ocfl-validate.py) or rocfl (`cargo install rocfl`), or name one in FILESQUID_OCFL_COMMUNITY_VALIDATOR
   ✔  When I validate every object in good-objects
   ✔  Then every object should validate with zero errors
  Scenario: Warning OCFL 1.1 fixture objects report their warning codes
   ✔  Given the pinned OCFL 1.1 community fixtures
   ✔  When I validate every object in warn-objects
   ✔  Then every object should validate with zero errors
   ✔  And every object should report each warning code in its directory prefix
  Scenario: Invalid OCFL 1.1 fixture objects are rejected
   ✔  Given the pinned OCFL 1.1 community fixtures
   ✔  When I validate every object in bad-objects
   ✔  Then every object should be rejected as invalid
   ✔  And each error code in a directory prefix that was not reported should be listed in the Walkthrough
  Scenario: Valid OCFL 1.1 fixture objects are readable at every version
   ✔  Given the pinned OCFL 1.1 community fixtures
   ✔  When I resolve every version of every object in good-objects
   ✔  Then every streamed logical file should match its inventory digest
  Scenario: Objects written from OCFL 1.1 content fixtures pass independent validation
   ✔  Given the pinned OCFL 1.1 community fixtures
   ✔  When I write one object version per version directory of every content fixture
   ✔  Then every written object should validate with zero errors in filesquid-ocfl
   ✔  And every written object should validate with zero errors in an independent community validator
   ✔  And the logical state of every written version should equal its source content
  Scenario: Community fixtures are pinned test data only
   ✔  When I inspect the OCFL fixture pin
   ✔  Then the fixtures should be pinned to one OCFL/fixtures commit
   ✔  And the fixtures should not be packaged in or loaded by the filesquid-ocfl library or CLI
Feature: Forward-delta change model
  Scenario: A staged change set is classified and stores only new bytes
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  When writer "writer-a" stages new bytes for "a.txt", renames "b.txt" to "docs/b.txt" and deletes "c.txt"
   ✔  Then the status should list "changed a.txt", "deleted c.txt" and "renamed b.txt -> docs/b.txt"
   ✔  When writer "writer-a" commits the staged changes
   ✔  Then the object head should be "v2" through the change model
   ✔  And the commit should have written only "v2/content/a.txt"
   ✔  And the change-model object should validate with zero errors
  Scenario: Reinstating deleted content copies no bytes
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  Given writer "writer-a" committed "v2" deleting "c.txt"
   ✔  When writer "writer-a" stages the original bytes of "c.txt"
   ✔  Then the status should list "reinstated c.txt"
   ✔  When writer "writer-a" commits the staged changes
   ✔  Then the commit should have written nothing
   ✔  And "c.txt" at "v3" should point at "v1/content/c.txt"
  Scenario: Revert and reinstate each add a version and keep history
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  Given writer "writer-a" committed "v2" deleting "c.txt"
   ✔  When writer "writer-a" reverts to "v1"
   ✔  Then the object head should be "v3" through the change model
   ✔  And the state of "v3" should equal the state of "v1"
   ✔  And no file of "v1" or "v2" should have changed
   ✔  And the commit should have written nothing
  Scenario: Reinstate restores chosen paths in a new version
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  Given writer "writer-a" committed "v2" deleting "c.txt"
   ✔  When writer "writer-a" reinstates "c.txt" from "v1"
   ✔  Then the object head should be "v3" through the change model
   ✔  And "c.txt" at "v3" should point at "v1/content/c.txt"
   ✔  And no file of "v1" or "v2" should have changed
   ✔  And the commit should have written nothing
  Scenario: A moved head is rebased onto when no staged path changed
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  Given writer "writer-a" staged new bytes for "a.txt"
   ✔  And writer "writer-b" committed "v2" with new bytes for "b.txt"
   ✔  When writer "writer-a" commits the staged changes
   ✔  Then the object head should be "v3" through the change model
   ✔  And "v3" should hold the changes of both writers
  Scenario: A moved head that changed a staged path is a conflict
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  Given writer "writer-a" staged new bytes for "a.txt"
   ✔  And writer "writer-b" committed "v2" with new bytes for "a.txt"
   ✔  When writer "writer-a" commits the staged changes
   ✔  Then the commit should be refused as a conflict on "a.txt"
   ✔  And the object head should be "v2" through the change model
  Scenario: An empty change set publishes nothing
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  When writer "writer-a" commits the staged changes
   ✔  Then the commit should be refused as nothing to commit
   ✔  And the object head should be "v1" through the change model
  Scenario: A head without its version inventory stays refused and is not repaired
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  Given the head version inventory of "v1" was removed
   ✔  And writer "writer-a" staged new bytes for "a.txt"
   ✔  When writer "writer-a" commits the staged changes
   ✔  Then the commit should be refused for the missing version inventory
   ✔  And the head version inventory of "v1" should still be missing
  Scenario: Staging inside the object root is refused
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  When a writer stages a file in a staging area inside the object root
   ✔  Then staging should be refused as inside an OCFL root
Feature: Copy-guard warnings name the object
  Scenario: A refused file copy names the source object and version
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  When I copy "b.txt" of "v1" into "obj/v1/content/c.txt" while warnings are recorded
   ✔  Then the copy should be refused and one copy-guard warning recorded
   ✔  And the warning should name the destination "obj/v1/content/c.txt" and the root "obj"
   ✔  And the warning should name the object "urn:example:obj" at version "v1"
  Scenario: A refused checkout names the object and version
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  When I check out "v1" under "obj/out" while warnings are recorded
   ✔  Then the copy should be refused and one copy-guard warning recorded
   ✔  And the warning should name the destination "obj/out/a.txt" and the root "obj"
   ✔  And the warning should name the object "urn:example:obj" at version "v1"
  Scenario: A refused staging write names the object without a version
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  When I stage "d.txt" in a staging area under "obj/staging" while warnings are recorded
   ✔  Then the copy should be refused and one copy-guard warning recorded
   ✔  And the warning should name a destination under "obj/staging/" and the root "obj"
   ✔  And the warning should name the object "urn:example:obj" without a version
Feature: Enumerate committed logical state
  Scenario: Each committed file at head is enumerated with its locator
   ✔> Given an OCFL storage root in memory holding the objects "ab/obj1" with three versions and "cd/obj2" with one
   ✔  When I enumerate the committed logical state at each object's head
   ✔  Then the enumeration should be:
       | event   | object          | version | path     | content locator             |
       | object  | urn:example:one | v3      |          | ab/obj1                     |
       | version | urn:example:one | v3      |          |                             |
       | file    | urn:example:one | v3      | a.txt    | ab/obj1/v3/content/a.txt    |
       | file    | urn:example:one | v3      | c.txt    | ab/obj1/v1/content/b.txt    |
       | object  | urn:example:two | v1      |          | cd/obj2                     |
       | version | urn:example:two | v1      |          |                             |
       | file    | urn:example:two | v1      | only.txt | cd/obj2/v1/content/only.txt |
   ✔  And every enumerated locator should hold bytes that match the file's digest
  Scenario: Every committed version is enumerated oldest first
   ✔> Given an OCFL storage root in memory holding the objects "ab/obj1" with three versions and "cd/obj2" with one
   ✔  When I enumerate the committed logical state of every version
   ✔  Then the versions enumerated for "urn:example:one" should be "v1, v2, v3"
   ✔  And version "v2" of "urn:example:one" should list "a.txt, c.txt, d.txt"
  Scenario: Files the inventory does not list are not enumerated
   ✔> Given an OCFL storage root in memory holding the objects "ab/obj1" with three versions and "cd/obj2" with one
   ✔  Given a stray file "v3/content/stray.txt" in the object "ab/obj1"
   ✔  When I enumerate the committed logical state of every version
   ✔  Then no enumerated file should be "stray.txt"
  Scenario: A version above the committed head is not enumerated
   ✔> Given an OCFL storage root in memory holding the objects "ab/obj1" with three versions and "cd/obj2" with one
   ✔  Given version "v4" content and a version inventory exist in "ab/obj1" while its root head is "v3"
   ✔  When I enumerate the committed logical state of every version
   ✔  Then the versions enumerated for "urn:example:one" should be "v1, v2, v3"
  Scenario: A broken object is reported and the others are still enumerated
   ✔> Given an OCFL storage root in memory holding the objects "ab/obj1" with three versions and "cd/obj2" with one
   ✔  Given the object "b/broken" in the storage root has no root inventory
   ✔  When I enumerate the committed logical state at each object's head
   ✔  Then the enumeration should report "b/broken" with OCFL code "E063"
   ✔  And the objects enumerated should be "ab/obj1, cd/obj2"
Feature: Git guard and plain storage hierarchy
  Scenario Outline: A plain storage root passes the guard
   ✔  Given an empty in-memory storage backend
   ✔  And an OCFL storage root with the object "ab/obj-1"
   ✔  When I run the storage root guard
   ✔  Then the guard should pass
  Scenario Outline: A plain storage root passes the guard
   ✔  Given an empty local filesystem storage backend
   ✔  And an OCFL storage root with the object "ab/obj-1"
   ✔  When I run the storage root guard
   ✔  Then the guard should pass
  Scenario Outline: Git metadata in a storage root or object root is refused
   ✔  Given an empty in-memory storage backend
   ✔  And an OCFL storage root with the object "ab/obj-1"
   ✔  And a stored file at ".git/HEAD"
   ✔  When I run the storage root guard
   ✔  Then the guard should refuse a .git directory in ""
  Scenario Outline: Git metadata in a storage root or object root is refused
   ✔  Given an empty in-memory storage backend
   ✔  And an OCFL storage root with the object "ab/obj-1"
   ✔  And a stored file at "ab/obj-1/.git/config"
   ✔  When I run the storage root guard
   ✔  Then the guard should refuse a .git directory in "ab/obj-1"
  Scenario Outline: Git metadata in a storage root or object root is refused
   ✔  Given an empty local filesystem storage backend
   ✔  And an OCFL storage root with the object "ab/obj-1"
   ✔  And a stored file at ".git/HEAD"
   ✔  When I run the storage root guard
   ✔  Then the guard should refuse a .git directory in ""
  Scenario Outline: Git metadata in a storage root or object root is refused
   ✔  Given an empty local filesystem storage backend
   ✔  And an OCFL storage root with the object "ab/obj-1"
   ✔  And a stored file at "ab/obj-1/.git/config"
   ✔  When I run the storage root guard
   ✔  Then the guard should refuse a .git directory in "ab/obj-1"
  Scenario Outline: Git metadata in a storage root or object root is refused
   ✔  Given an empty local filesystem storage backend
   ✔  And an OCFL storage root with the object "ab/obj-1"
   ✔  And a stored file at "ab/.git"
   ✔  When I run the storage root guard
   ✔  Then the guard should refuse a .git directory in "ab"
  Scenario Outline: A Git repository preserved as object content is allowed
   ✔  Given an empty in-memory storage backend
   ✔  And an OCFL storage root with the object "ab/obj-1"
   ✔  And a stored file at "ab/obj-1/v1/content/repo/.git/HEAD"
   ✔  When I run the storage root guard
   ✔  Then the guard should pass
  Scenario Outline: A Git repository preserved as object content is allowed
   ✔  Given an empty local filesystem storage backend
   ✔  And an OCFL storage root with the object "ab/obj-1"
   ✔  And a stored file at "ab/obj-1/v1/content/repo/.git/HEAD"
   ✔  When I run the storage root guard
   ✔  Then the guard should pass
  Scenario: An empty .git directory is refused
   ✔  Given an empty local filesystem storage backend
   ✔  And an OCFL storage root with the object "ab/obj-1"
   ✔  And an empty directory at "ab/obj-1/.git"
   ✔  When I run the storage root guard
   ✔  Then the guard should refuse an empty directory at "ab/obj-1/.git"
  Scenario: An empty directory in the storage hierarchy is refused
   ✔  Given an empty local filesystem storage backend
   ✔  And an OCFL storage root with the object "ab/obj-1"
   ✔  And an empty directory at "ab/obj-1/v1/content/empty"
   ✔  When I run the storage root guard
   ✔  Then the guard should refuse an empty directory at "ab/obj-1/v1/content/empty"
  Scenario: A soft link in the storage hierarchy is refused
   ✔  Given an empty local filesystem storage backend
   ✔  And an OCFL storage root with the object "ab/obj-1"
   ✔  And a soft link at "ab/obj-1/v1/content/link.txt" to a file outside the root
   ✔  When I run the storage root guard
   ✔  Then the guard should refuse a soft link at "ab/obj-1/v1/content/link.txt"
  Scenario: A hard link in the storage hierarchy is refused
   ✔  Given an empty local filesystem storage backend
   ✔  And an OCFL storage root with the object "ab/obj-1"
   ✔  And the file "ab/obj-1/inventory.json" is hard linked from outside the root
   ✔  When I run the storage root guard
   ✔  Then the guard should refuse a hard link at "ab/obj-1/inventory.json"
Feature: Independent recovery of a completed snapshot
  Scenario: The copy opens, validates and enumerates like the source
   ✔> Given a completed snapshot written by the engine
   ✔> And I copy the storage root with ordinary filesystem tools
   ✔  When the engine opens, validates and enumerates the copy
   ✔  Then every object of the copy should validate with zero errors
   ✔  And the copy should enumerate the same files as the source
   ✔  And the copy should hold only OCFL files
  Scenario: An independent reader rebuilds files, folders and sidecar pairs
   ✔> Given a completed snapshot written by the engine
   ✔> And I copy the storage root with ordinary filesystem tools
   ✔  When an independent reader recovers the copy with only a JSON parser and SHA-2
   ✔  Then every logical file of every version should be recovered with its original bytes
   ✔  And the folders and the sidecar pairs of "v2" should be rebuilt
  Scenario: Inspecting the copy changes nothing
   ✔> Given a completed snapshot written by the engine
   ✔> And I copy the storage root with ordinary filesystem tools
   ✔  When the engine opens, validates and enumerates the copy
   ✔  Then the copy should be byte-identical to before
   ✔  And the source should be byte-identical to before
  Scenario: A changed preserved original is detected
   ✔> Given a completed snapshot written by the engine
   ✔> And I copy the storage root with ordinary filesystem tools
   ✔  Given a stored byte of "IMG_0001.jpg" in the copy is changed
   ✔  When the engine opens, validates and enumerates the copy
   ✔  Then validation should report "E092"
   ✔  And streaming "IMG_0001.jpg" of "v1" should stop with "E092"
   ✔  And the independent reader should refuse the copy as a digest mismatch
  Scenario: A changed root inventory is refused when its sidecar is untouched
   ✔> Given a completed snapshot written by the engine
   ✔> And I copy the storage root with ordinary filesystem tools
   ✔  Given the root inventory in the copy is edited
   ✔  When the engine opens, validates and enumerates the copy
   ✔  Then validation should report "E060"
   ✔  And opening the object should be refused with "E060"
  Scenario: A changed inventory is detected even with a recomputed sidecar
   ✔> Given a completed snapshot written by the engine
   ✔> And I copy the storage root with ordinary filesystem tools
   ✔  Given the root inventory and its sidecar in the copy are forged together
   ✔  When the engine opens, validates and enumerates the copy
   ✔  Then validation should report "E092"
   ✔  And the independent reader should refuse the copy as a digest mismatch
  Scenario: A changed earlier version inventory is detected
   ✔> Given a completed snapshot written by the engine
   ✔> And I copy the storage root with ordinary filesystem tools
   ✔  Given the version 1 inventory in the copy is edited
   ✔  When the engine opens, validates and enumerates the copy
   ✔  Then validation should report "E060"
  Scenario: A copy without a head version inventory stays refused
   ✔> Given a completed snapshot written by the engine
   ✔> And I copy the storage root with ordinary filesystem tools
   ✔  Given the head version inventory is missing from the copy
   ✔  When the engine opens, validates and enumerates the copy
   ✔  Then validation should warn "W010" with no errors
   ✔  And a commit on the copy should be refused for the missing version inventory
   ✔  And the copy should be byte-identical to before
Feature: SHA-256 digests and OCFL 1.1 inventory types
  Scenario: SHA-256 is the engine's digest algorithm
   ✔  When I digest "abc" with the engine's digest algorithm
   ✔  Then the algorithm should be named "sha256"
   ✔  And the digest should be "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
  Scenario: A valid OCFL 1.1 inventory becomes typed data
   ✔  Given the example OCFL 1.1 inventory
   ✔  When I parse the inventory
   ✔  Then the head should be "v2"
   ✔  And the content directory should be "content"
   ✔  And the inventory should have 2 versions
  Scenario: A valid sha512 inventory is read
   ✔  Given the example OCFL 1.1 inventory rewritten to use sha512
   ✔  When I parse the inventory
   ✔  Then the inventory's digest algorithm should be "sha512"
   ✔  And the head should be "v2"
  Scenario Outline: An inventory that breaks an OCFL rule is refused with its code
   ✔  Given the example OCFL 1.1 inventory
   ✔  And the inventory is changed so that it has an unknown key
   ✔  When I parse the inventory
   ✔  Then the inventory should be refused with "E102"
  Scenario Outline: An inventory that breaks an OCFL rule is refused with its code
   ✔  Given the example OCFL 1.1 inventory
   ✔  And the inventory is changed so that it has no id
   ✔  When I parse the inventory
   ✔  Then the inventory should be refused with "E036"
  Scenario Outline: An inventory that breaks an OCFL rule is refused with its code
   ✔  Given the example OCFL 1.1 inventory
   ✔  And the inventory is changed so that its digest algorithm is md5
   ✔  When I parse the inventory
   ✔  Then the inventory should be refused with "E025"
  Scenario Outline: An inventory that breaks an OCFL rule is refused with its code
   ✔  Given the example OCFL 1.1 inventory
   ✔  And the inventory is changed so that its head is not the highest version
   ✔  When I parse the inventory
   ✔  Then the inventory should be refused with "E040"
  Scenario Outline: An inventory that breaks an OCFL rule is refused with its code
   ✔  Given the example OCFL 1.1 inventory
   ✔  And the inventory is changed so that its versions skip a number
   ✔  When I parse the inventory
   ✔  Then the inventory should be refused with "E010"
  Scenario Outline: An inventory that breaks an OCFL rule is refused with its code
   ✔  Given the example OCFL 1.1 inventory
   ✔  And the inventory is changed so that a version was created without a time zone
   ✔  When I parse the inventory
   ✔  Then the inventory should be refused with "E049"
  Scenario Outline: An inventory that breaks an OCFL rule is refused with its code
   ✔  Given the example OCFL 1.1 inventory
   ✔  And the inventory is changed so that a content path ends with a slash
   ✔  When I parse the inventory
   ✔  Then the inventory should be refused with "E100"
  Scenario Outline: An inventory that breaks an OCFL rule is refused with its code
   ✔  Given the example OCFL 1.1 inventory
   ✔  And the inventory is changed so that a state digest differs in case from the manifest
   ✔  When I parse the inventory
   ✔  Then the inventory should be refused with "E050"
  Scenario Outline: An inventory that breaks an OCFL rule is refused with its code
   ✔  Given the example OCFL 1.1 inventory
   ✔  And the inventory is changed so that two logical paths in a version conflict
   ✔  When I parse the inventory
   ✔  Then the inventory should be refused with "E095"
  Scenario Outline: An inventory that breaks an OCFL rule is refused with its code
   ✔  Given the example OCFL 1.1 inventory
   ✔  And the inventory is changed so that a digest appears twice in the manifest
   ✔  When I parse the inventory
   ✔  Then the inventory should be refused with "E096"
  Scenario: An oversized inventory is refused before it is parsed
   ✔  Given an inventory one byte larger than the parser's bound
   ✔  When I parse the inventory
   ✔  Then the inventory should be refused as too large
  Scenario: The inventory digest sidecar must match the inventory
   ✔  Given the example OCFL 1.1 inventory
   ✔  When I write its sha256 sidecar
   ✔  Then the sidecar should verify against the inventory
   ✔  And a sidecar for different bytes should be refused with "E060"
  Scenario: An OCFL 1.1 object declares itself with NAMASTE
   ✔  When I make the OCFL 1.1 object declaration
   ✔  Then its file name should be "0=ocfl_object_1.1"
   ✔  And its contents should be "ocfl_object_1.1" and a newline
Feature: The engine stores opaque bytes and the dual profile is a caller
  Scenario: A sealed object stays structurally readable OCFL
   ✔  When a caller writes the content fixture "spec-ex-full" sealed with its own key
   ✔  Then the written object should validate with zero errors in filesquid-ocfl
   ✔  And its inventory should parse with sha256 digests of the stored bytes
   ✔  And the caller should recover the plaintext of every version
  Scenario: The owner-readable profile uses the same engine calls
   ✔  When a caller writes the content fixture "spec-ex-full" as plaintext
   ✔  Then the written object should validate with zero errors in filesquid-ocfl
   ✔  And its inventory should parse with sha256 digests of the stored bytes
   ✔  And every version should read back as its plaintext source
  Scenario: Bytes that look like OCFL files or are not text are stored as content
   ✔  When a caller writes files holding every byte value, no bytes, bytes that are not UTF-8 and an OCFL inventory
   ✔  Then the written object should validate with zero errors in filesquid-ocfl
   ✔  And every version should read back as its plaintext source
  Scenario: A sealed object shows no plaintext
   ✔  When a caller writes the content fixture "spec-ex-full" sealed with its own key
   ✔  Then no stored key, inventory text or content file should show the plaintext
  Scenario: A changed sealed file is refused without a key
   ✔  Given a caller wrote the content fixture "spec-ex-minimal" sealed with its own key
   ✔  When one byte of its sealed content file changes
   ✔  Then reading that file should be refused with OCFL code "E092"
  Scenario: The engine has no profile or encryption types
   ✔  When I inspect filesquid-ocfl library dependencies
   ✔  Then no profile or encryption type or encryption crate should be part of the engine
Feature: Read and browse OCFL objects
  Scenario: Logical state is resolved through the inventory at a pinned version
   ✔> Given an OCFL object "obj" with three versions in an in-memory storage backend
   ✔  When I resolve the logical state of version "v2"
   ✔  Then the logical paths should be "a.txt, c.txt, d.txt"
   ✔  And "c.txt" should be read from the content path "v1/content/b.txt"
  Scenario: Every logical file streams with bytes that match its inventory digest
   ✔> Given an OCFL object "obj" with three versions in an in-memory storage backend
   ✔  When I stream every logical file of every version in chunks of 2 bytes
   ✔  Then every streamed logical file should match its inventory digest
  Scenario: Version history comes from the inventory
   ✔> Given an OCFL object "obj" with three versions in an in-memory storage backend
   ✔  When I read the version history
   ✔  Then the history should be:
       | version | created              | message    | user     | address              |
       | v1      | 2026-10-11T00:00:00Z | Version v1 | A Person | mailto:a@example.org |
       | v2      | 2026-10-11T00:00:01Z | Version v2 | A Person | mailto:a@example.org |
       | v3      | 2026-10-11T00:00:02Z | Version v3 | A Person | mailto:a@example.org |
  Scenario: Two versions are compared
   ✔> Given an OCFL object "obj" with three versions in an in-memory storage backend
   ✔  When I compare version "v1" with version "v2"
   ✔  Then the changes should be "renamed b.txt to c.txt, added d.txt"
  Scenario: Files that the inventory does not list are not logical state
   ✔> Given an OCFL object "obj" with three versions in an in-memory storage backend
   ✔  Given a stray file "v3/content/stray.txt" in the object
   ✔  When I resolve the logical state of version "v3"
   ✔  Then the logical paths should be "a.txt, c.txt"
  Scenario: A version above the root head is unpublished
   ✔> Given an OCFL object "obj" with three versions in an in-memory storage backend
   ✔  Given version "v4" content and a version inventory exist while the root head is "v3"
   ✔  When I open the object
   ✔  Then its head should be "v3"
   ✔  And pinning version "v4" should be refused as an unknown version
  Scenario: A storage root lists its outermost objects
   ✔> Given an OCFL object "obj" with three versions in an in-memory storage backend
   ✔  Given the storage root that holds it also holds the objects "ab/obj1" and "cd/ef/obj2"
   ✔  And a stray file "v1/content/inner/0=ocfl_object_1.1" in the object
   ✔  When I open the storage root
   ✔  Then the discovered objects should be "ab/obj1, cd/ef/obj2, obj"
  Scenario: Content that does not match its digest is refused
   ✔> Given an OCFL object "obj" with three versions in an in-memory storage backend
   ✔  Given the content file "v1/content/b.txt" is altered
   ✔  When I stream "c.txt" of version "v3"
   ✔  Then the read should be refused with OCFL code "E092"
  Scenario Outline: An object whose root files are broken is refused when opened
   ✔> Given an OCFL object "obj" with three versions in an in-memory storage backend
   ✔  Given the object file "0=ocfl_object_1.1" is removed
   ✔  When I open the object
   ✔  Then the read should be refused with OCFL code "E003"
  Scenario Outline: An object whose root files are broken is refused when opened
   ✔> Given an OCFL object "obj" with three versions in an in-memory storage backend
   ✔  Given the object file "0=ocfl_object_1.1" is replaced with "ocfl_object"
   ✔  When I open the object
   ✔  Then the read should be refused with OCFL code "E007"
  Scenario Outline: An object whose root files are broken is refused when opened
   ✔> Given an OCFL object "obj" with three versions in an in-memory storage backend
   ✔  Given the object file "inventory.json" is removed
   ✔  When I open the object
   ✔  Then the read should be refused with OCFL code "E063"
  Scenario Outline: An object whose root files are broken is refused when opened
   ✔> Given an OCFL object "obj" with three versions in an in-memory storage backend
   ✔  Given the object file "inventory.json.sha256" is removed
   ✔  When I open the object
   ✔  Then the read should be refused with OCFL code "E058"
  Scenario Outline: An object whose root files are broken is refused when opened
   ✔> Given an OCFL object "obj" with three versions in an in-memory storage backend
   ✔  Given the object file "inventory.json.sha256" is replaced with "x inventory.json"
   ✔  When I open the object
   ✔  Then the read should be refused with OCFL code "E060"
  Scenario Outline: An object whose root files are broken is refused when opened
   ✔> Given an OCFL object "obj" with three versions in an in-memory storage backend
   ✔  Given the object file "v3/inventory.json" is replaced with "{}"
   ✔  When I open the object
   ✔  Then the read should be refused with OCFL code "E064"
Feature: Inspection and copy never edit a completed object
  Scenario: A logical file copies out to another backend
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  When I copy "b.txt" of "v1" to "export/b.txt" on another backend
   ✔  Then the copy should hold the bytes of "b.txt"
   ✔  And the source object should be byte-identical to before the copy
  Scenario Outline: A copy into the object root is refused
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  When I copy "b.txt" of "v1" to "obj/inventory.json" in the same storage
   ✔  Then the copy should be refused as a write into an OCFL root
   ✔  And "obj/inventory.json" should be unchanged
   ✔  And the source object should be byte-identical to before the copy
   ✔  And the object should validate with zero errors
  Scenario Outline: A copy into the object root is refused
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  When I copy "b.txt" of "v1" to "obj/v1/content/a.txt" in the same storage
   ✔  Then the copy should be refused as a write into an OCFL root
   ✔  And "obj/v1/content/a.txt" should be unchanged
   ✔  And the source object should be byte-identical to before the copy
   ✔  And the object should validate with zero errors
  Scenario Outline: A copy into the object root is refused
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  When I copy "b.txt" of "v1" to "obj/v2/content/b.txt" in the same storage
   ✔  Then the copy should be refused as a write into an OCFL root
   ✔  And "obj/v2/content/b.txt" should be unchanged
   ✔  And the source object should be byte-identical to before the copy
   ✔  And the object should validate with zero errors
  Scenario: A copy into a storage root is refused
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  Given the storage holds an OCFL storage root declaration
   ✔  When I copy "b.txt" of "v1" to "export/b.txt" in the same storage
   ✔  Then the copy should be refused as a write into an OCFL root
   ✔  And "export/b.txt" should be unchanged
Feature: OCFL module (filesquid-ocfl)
  Scenario: Core API is generic OCFL 1.1
   ✔  When I inspect the filesquid-ocfl public API
   ✔  Then FileSquid catalog, recipe, C2PA, and collection-snapshot types should be absent
  Scenario: Default dependencies exclude analytical engines
   ✔  When I inspect filesquid-ocfl library dependencies
   ✔  Then Arrow, Parquet, DuckDB, and Iceberg should be absent from default features
  Scenario: Stand-alone FOSS product
   ✔  When I inspect filesquid-ocfl product identity
   ✔  Then it should remain installable without the FileSquid app
   ✔  And it should build and publish without other FileSquid crates
   ✔  And community OCFL programs should not be the engine
  Scenario: FileSquid hosts link the engine library
   ✔  When I inspect the desktop crate
   ✔  Then desktop Cargo should depend on filesquid-ocfl
   ✔  And FileSquid should not shell out to fsquid for canonical writes
  Scenario: Storage goes through one async backend interface
   ✔  When I inspect the filesquid-ocfl public API
   ✔  Then a storage backend trait with local filesystem and in-memory backends should be available
   ✔  And the engine core should not call std::fs directly
  Scenario: Committed logical state is enumerated without a database or catalog types
   ✔  When I inspect the filesquid-ocfl public API
   ✔  Then a committed logical-state enumerator should be available
   ✔  And it should need no SQLite, PostgreSQL or FileSquid catalog types
  Scenario: Engine builds for the browser
   ✔  When I build filesquid-ocfl for wasm32-unknown-unknown with default features off
   ✔  Then the build should succeed
  Scenario: The ciphertext-only hosted service never links the engine
   ?  When I inspect the hosted backup and sync service crate
      Step skipped: tests/features/reusable_ocfl_engine_F-051.feature:42:5
  Scenario: Drive-style browser shows storage facts only
   ?  Given an OCFL object with two versions
      Step skipped: tests/features/reusable_ocfl_engine_F-051.feature:46:5
  Scenario: Browser exposes sidebar panel slots
   ?  When I inspect the filesquid-ocfl UI package dependencies
      Step skipped: tests/features/reusable_ocfl_engine_F-051.feature:53:5
  Scenario: fsquid stages and commits a directory as one valid version
   ✔  Given a working directory with two files for fsquid
   ✔  When I stage the directory and commit it with the fsquid OCFL commands
   ✔  Then fsquid should report that it committed "v1"
   ✔  And fsquid ocfl validate should find no error in the object
   ✔  And the object directory should hold no staging data
  Scenario: An fsquid revert that changes nothing publishes no version
   ✔  Given a working directory with two files for fsquid
   ✔  When I stage the directory and commit it with the fsquid OCFL commands
   ✔  And I revert the object to "v1" with fsquid
   ✔  Then fsquid should publish nothing and exit with 1
  Scenario: fsquid refuses a checkout into the object
   ✔  Given a working directory with two files for fsquid
   ✔  When I stage the directory and commit it with the fsquid OCFL commands
   ✔  And I check "v1" out into the object directory with fsquid
   ✔  Then fsquid should refuse the checkout
Feature: Storage backend interface
  Scenario Outline: Bytes written through a backend read back unchanged
   ✔  Given an empty in-memory storage backend
   ✔  When I put "hello OCFL" at "objects/a/inventory.json"
   ✔  Then "objects/a/inventory.json" should exist with size 10
   ✔  And streaming "objects/a/inventory.json" should return "hello OCFL"
  Scenario Outline: Bytes written through a backend read back unchanged
   ✔  Given an empty local filesystem storage backend
   ✔  When I put "hello OCFL" at "objects/a/inventory.json"
   ✔  Then "objects/a/inventory.json" should exist with size 10
   ✔  And streaming "objects/a/inventory.json" should return "hello OCFL"
  Scenario Outline: A stale compare-and-swap does not overwrite the head
   ✔  Given an empty in-memory storage backend
   ✔  And "objects/a/inventory.json" holds "v1" and I remember its entity tag
   ✔  When another writer replaces "objects/a/inventory.json" with "v2"
   ✔  And I replace "objects/a/inventory.json" with "v3" only if it still matches the remembered entity tag
   ✔  Then the write should be rejected as a precondition failure
   ✔  And streaming "objects/a/inventory.json" should return "v2"
  Scenario Outline: A stale compare-and-swap does not overwrite the head
   ✔  Given an empty local filesystem storage backend
   ✔  And "objects/a/inventory.json" holds "v1" and I remember its entity tag
   ✔  When another writer replaces "objects/a/inventory.json" with "v2"
   ✔  And I replace "objects/a/inventory.json" with "v3" only if it still matches the remembered entity tag
   ✔  Then the write should be rejected as a precondition failure
   ✔  And streaming "objects/a/inventory.json" should return "v2"
  Scenario Outline: Creating a key that already exists is rejected
   ✔  Given an empty in-memory storage backend
   ✔  And "objects/a/v2/reservation" holds "writer-1" and I remember its entity tag
   ✔  When I create "objects/a/v2/reservation" with "writer-2" only if it is absent
   ✔  Then the write should be rejected as a precondition failure
   ✔  And streaming "objects/a/v2/reservation" should return "writer-1"
  Scenario Outline: Creating a key that already exists is rejected
   ✔  Given an empty local filesystem storage backend
   ✔  And "objects/a/v2/reservation" holds "writer-1" and I remember its entity tag
   ✔  When I create "objects/a/v2/reservation" with "writer-2" only if it is absent
   ✔  Then the write should be rejected as a precondition failure
   ✔  And streaming "objects/a/v2/reservation" should return "writer-1"
  Scenario Outline: Multipart objects are read back in bounded chunks
   ✔  Given an empty in-memory storage backend
   ✔  And a 3 MiB file at "objects/a/v1/content/big.bin" uploaded in 1 MiB multipart parts
   ✔  When I stream "objects/a/v1/content/big.bin" in 256 KiB chunks
   ✔  Then every chunk should be at most 256 KiB
   ✔  And the streamed bytes should equal the uploaded bytes
  Scenario Outline: Multipart objects are read back in bounded chunks
   ✔  Given an empty local filesystem storage backend
   ✔  And a 3 MiB file at "objects/a/v1/content/big.bin" uploaded in 1 MiB multipart parts
   ✔  When I stream "objects/a/v1/content/big.bin" in 256 KiB chunks
   ✔  Then every chunk should be at most 256 KiB
   ✔  And the streamed bytes should equal the uploaded bytes
  Scenario Outline: Listing pages through keys in lexical order
   ✔  Given an empty in-memory storage backend
   ✔  And 5 files under "objects/"
   ✔  When I list "objects/" with a page size of 2
   ✔  Then I should receive 3 pages of at most 2 keys each
   ✔  And the listed keys should be "objects/file-0, objects/file-1, objects/file-2, objects/file-3, objects/file-4"
  Scenario Outline: Listing pages through keys in lexical order
   ✔  Given an empty local filesystem storage backend
   ✔  And 5 files under "objects/"
   ✔  When I list "objects/" with a page size of 2
   ✔  Then I should receive 3 pages of at most 2 keys each
   ✔  And the listed keys should be "objects/file-0, objects/file-1, objects/file-2, objects/file-3, objects/file-4"
  Scenario Outline: Keys that escape the storage root are rejected
   ✔  Given an empty in-memory storage backend
   ✔  When I put "x" at "../outside.txt"
   ✔  Then the write should be rejected as an invalid key
  Scenario Outline: Keys that escape the storage root are rejected
   ✔  Given an empty local filesystem storage backend
   ✔  When I put "x" at "../outside.txt"
   ✔  Then the write should be rejected as an invalid key
  Scenario Outline: A chunk larger than the maximum chunk size is refused
   ✔  Given an empty in-memory storage backend
   ✔  When I request a read chunk one byte larger than the maximum chunk size
   ✔  Then the read should be rejected as over the limit
  Scenario Outline: A chunk larger than the maximum chunk size is refused
   ✔  Given an empty local filesystem storage backend
   ✔  When I request a read chunk one byte larger than the maximum chunk size
   ✔  Then the read should be rejected as over the limit
Feature: Streamed single-file stage
  Scenario Outline: A file larger than one chunk is staged in bounded chunks from the memory backend
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  Given a source file of three chunks on the memory backend
   ✔  When writer "writer-a" stages it as "big.raw" with stage_file
   ✔  Then stage_file should answer the sha256 digest of the source file
   ✔  And the source should have been read in chunks of at most 8 MiB, once to hash it and once to copy it
   ✔  When writer "writer-a" commits the streamed file
   ✔  Then the committed "big.raw" should hold the source file's bytes
   ✔  And the commit should keep the OCFL-S-018 write order for "big.raw"
  Scenario Outline: A file larger than one chunk is staged in bounded chunks from the filesystem backend
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  Given a source file of three chunks on the filesystem backend
   ✔  When writer "writer-a" stages it as "big.raw" with stage_file
   ✔  Then stage_file should answer the sha256 digest of the source file
   ✔  And the source should have been read in chunks of at most 8 MiB, once to hash it and once to copy it
   ✔  When writer "writer-a" commits the streamed file
   ✔  Then the committed "big.raw" should hold the source file's bytes
   ✔  And the commit should keep the OCFL-S-018 write order for "big.raw"
  Scenario: Bytes the object already holds are not copied
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  Given a source file holding the bytes of "a.txt" on the memory backend
   ✔  When writer "writer-a" stages it as "copy-of-a.txt" with stage_file
   ✔  Then stage_file should answer the sha256 digest of the source file
   ✔  And the source should have been read once, to hash it
   ✔  And no blob should have been copied into the staging area
  Scenario: A corrupt or stale staged blob is replaced with the source's bytes
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  Given a source file of three chunks on the memory backend
   ✔  And the staging area already holds other bytes under the source file's digest
   ✔  When writer "writer-a" stages it as "big.raw" with stage_file
   ✔  Then stage_file should answer the sha256 digest of the source file
   ✔  And the staged blob should hold the source file's bytes
  Scenario: An invalid logical path is refused before the source is read
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  Given a source file of three chunks on the memory backend
   ✔  When writer "writer-a" stages it as "../escape" with stage_file
   ✔  Then stage_file should be refused as an invalid logical path
   ✔  And the source should not have been read
  Scenario: A source that changes between its two reads is refused
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  Given a source file of three chunks on the memory backend that changes after it is hashed
   ✔  When writer "writer-a" stages it as "big.raw" with stage_file
   ✔  Then stage_file should be refused because the source changed
   ✔  And no staged blob should be left under either digest
Feature: Structural validation of OCFL 1.1 objects
  Scenario: A valid object validates with zero errors and zero warnings
   ✔> Given a valid OCFL 1.1 object "obj" with three versions in an in-memory storage backend
   ✔  When I validate the object
   ✔  Then the object should be valid
   ✔  And no warning should be reported
  Scenario: A missing version inventory is a warning, not an error
   ✔> Given a valid OCFL 1.1 object "obj" with three versions in an in-memory storage backend
   ✔  Given the file "v1/inventory.json" is removed
   ✔  And the file "v1/inventory.json.sha512" is removed
   ✔  When I validate the object
   ✔  Then the object should be valid
   ✔  And warning "W010" should be reported
  Scenario: A version directory that the root inventory does not list is not a commit
   ✔> Given a valid OCFL 1.1 object "obj" with three versions in an in-memory storage backend
   ✔  Given a version directory "v4" with its own inventory and sidecar
   ✔  When I validate the object
   ✔  Then the object should be invalid
   ✔  And error "E046" should be reported
  Scenario: An unregistered object extension is a warning
   ✔> Given a valid OCFL 1.1 object "obj" with three versions in an in-memory storage backend
   ✔  Given the file "extensions/unregistered/config.json" is added
   ✔  When I validate the object
   ✔  Then the object should be valid
   ✔  And warning "W013" should be reported
  Scenario Outline: A broken rule is reported with its OCFL 1.1 validation code
   ✔> Given a valid OCFL 1.1 object "obj" with three versions in an in-memory storage backend
   ✔  Given the file "extra.txt" is added
   ✔  When I validate the object
   ✔  Then the object should be invalid
   ✔  And error "E001" should be reported
  Scenario Outline: A broken rule is reported with its OCFL 1.1 validation code
   ✔> Given a valid OCFL 1.1 object "obj" with three versions in an in-memory storage backend
   ✔  Given the file "0=ocfl_object_1.1" is removed
   ✔  When I validate the object
   ✔  Then the object should be invalid
   ✔  And error "E003" should be reported
  Scenario Outline: A broken rule is reported with its OCFL 1.1 validation code
   ✔> Given a valid OCFL 1.1 object "obj" with three versions in an in-memory storage backend
   ✔  Given the file "inventory.json" is removed
   ✔  When I validate the object
   ✔  Then the object should be invalid
   ✔  And error "E063" should be reported
  Scenario Outline: A broken rule is reported with its OCFL 1.1 validation code
   ✔> Given a valid OCFL 1.1 object "obj" with three versions in an in-memory storage backend
   ✔  Given the file "inventory.json.sha512" is removed
   ✔  When I validate the object
   ✔  Then the object should be invalid
   ✔  And error "E058" should be reported
  Scenario Outline: A broken rule is reported with its OCFL 1.1 validation code
   ✔> Given a valid OCFL 1.1 object "obj" with three versions in an in-memory storage backend
   ✔  Given the file "v1/extra.txt" is added
   ✔  When I validate the object
   ✔  Then the object should be invalid
   ✔  And error "E015" should be reported
  Scenario Outline: A broken rule is reported with its OCFL 1.1 validation code
   ✔> Given a valid OCFL 1.1 object "obj" with three versions in an in-memory storage backend
   ✔  Given the file "v1/content/extra.txt" is added
   ✔  When I validate the object
   ✔  Then the object should be invalid
   ✔  And error "E023" should be reported
  Scenario Outline: A broken rule is reported with its OCFL 1.1 validation code
   ✔> Given a valid OCFL 1.1 object "obj" with three versions in an in-memory storage backend
   ✔  Given the file "v1/content/b.txt" is removed
   ✔  When I validate the object
   ✔  Then the object should be invalid
   ✔  And error "E092" should be reported
  Scenario Outline: A broken rule is reported with its OCFL 1.1 validation code
   ✔> Given a valid OCFL 1.1 object "obj" with three versions in an in-memory storage backend
   ✔  Given the file "v1/content/a.txt" is replaced
   ✔  When I validate the object
   ✔  Then the object should be invalid
   ✔  And error "E092" should be reported
  Scenario Outline: A broken rule is reported with its OCFL 1.1 validation code
   ✔> Given a valid OCFL 1.1 object "obj" with three versions in an in-memory storage backend
   ✔  Given the file "extensions/extra_file" is added
   ✔  When I validate the object
   ✔  Then the object should be invalid
   ✔  And error "E067" should be reported
Feature: Version-bound logical files
  Scenario: A commit carries a record named after its reserved version
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  Given writer "writer-a" staged new bytes for "a.txt"
   ✔  When writer "writer-a" commits the staged changes with a version-bound record
   ✔  Then the object head should be "v2" through the change model
   ✔  And "v2" should hold the record "record/v2.txt" naming "v2" and its created time
  Scenario: A record-only commit adds one version holding only the record
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  When writer "writer-a" commits only a version-bound record
   ✔  Then the object head should be "v2" through the change model
   ✔  And "v2" should hold the record "record/v2.txt" naming "v2" and its created time
  Scenario: A rebased commit binds its record to the new version
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  Given writer "writer-a" staged new bytes for "a.txt"
   ✔  And writer "writer-b" committed "v2" with new bytes for "b.txt"
   ✔  When writer "writer-a" commits the staged changes with a version-bound record
   ✔  Then the object head should be "v3" through the change model
   ✔  And "v3" should hold the record "record/v3.txt" naming "v3" and its created time
  Scenario: A failing record function publishes nothing
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  Given writer "writer-a" staged new bytes for "a.txt"
   ✔  When writer "writer-a" commits the staged changes with a failing record function
   ✔  Then the commit should be refused for its version-bound files
   ✔  And the object head should be "v1" through the change model
  Scenario Outline: A version-bound record follows the write order on the memory backend
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  Given an object committed at "v1" through the change model on the memory backend
   ✔  And a writer staged new bytes for "b.txt" on that backend
   ✔  When the writer commits the staged changes with a version-bound record on that backend
   ✔  Then the version should be reserved before the record function ran and before any "v2" byte
   ✔  And "v2" content should be written before its version inventory and the root inventory last
   ✔  And the backend's object should validate with zero errors
  Scenario Outline: A version-bound record follows the write order on the filesystem backend
   ✔> Given an object committed at "v1" with "a.txt", "b.txt" and "c.txt" through the change model
   ✔  Given an object committed at "v1" through the change model on the filesystem backend
   ✔  And a writer staged new bytes for "b.txt" on that backend
   ✔  When the writer commits the staged changes with a version-bound record on that backend
   ✔  Then the version should be reserved before the record function ran and before any "v2" byte
   ✔  And "v2" content should be written before its version inventory and the root inventory last
   ✔  And the backend's object should validate with zero errors
Feature: Version-inventory repair for heads without one
  Scenario: The pinned W010 fixture is repaired and stays closed to commits as sha512
   ✔  Given a copy of the pinned W010 fixture object
   ✔  And a commit on it is refused for the missing version inventory
   ✔  When the version-inventory repair runs
   ✔  Then the repair should have written "v1/inventory.json" and "v1/inventory.json.sha512"
   ✔  And the repaired head files should be byte-identical to the root inventory and root sidecar
   ✔  And no other file of the object should have changed
   ✔  And the repaired object should validate with zero errors and without W010
   ✔  And a commit on the repaired object should be refused as not sha256 without writing
  Scenario: A repaired sha256 object becomes editable
   ✔  Given a sha256 object committed at "v2" whose head version inventory was removed
   ✔  When the version-inventory repair runs
   ✔  Then the repair should have written "v2/inventory.json" and "v2/inventory.json.sha256"
   ✔  And the logical state should be unchanged by the repair
   ✔  And the repaired object should validate with zero errors and without W010
   ✔  And a commit of "v3" on the repaired object should succeed
  Scenario Outline: The repair refuses an object it must not touch
   ✔  Given a sha256 object committed at "v2" whose head version inventory was removed
   ✔  And the object was then changed by restoring the head version inventory
   ✔  When the version-inventory repair runs
   ✔  Then the repair should be refused as nothing to repair
   ✔  And the repair should have written nothing
  Scenario Outline: The repair refuses an object it must not touch
   ✔  Given a sha256 object committed at "v2" whose head version inventory was removed
   ✔  And the object was then changed by a content file whose digest no longer matches
   ✔  When the version-inventory repair runs
   ✔  Then the repair should be refused as invalid
   ✔  And the repair should have written nothing
  Scenario Outline: The repair refuses an object it must not touch
   ✔  Given a sha256 object committed at "v2" whose head version inventory was removed
   ✔  And the object was then changed by a root sidecar that does not match
   ✔  When the version-inventory repair runs
   ✔  Then the repair should be refused as a root sidecar mismatch
   ✔  And the repair should have written nothing
  Scenario Outline: The repair refuses an object it must not touch
   ✔  Given a sha256 object committed at "v2" whose head version inventory was removed
   ✔  And the object was then changed by an unlisted file in the head version directory
   ✔  When the version-inventory repair runs
   ✔  Then the repair should be refused as not repairable
   ✔  And the repair should have written nothing
  Scenario Outline: The repair refuses an object it must not touch
   ✔  Given a sha256 object committed at "v2" whose head version inventory was removed
   ✔  And the object was then changed by a head version inventory that differs
   ✔  When the version-inventory repair runs
   ✔  Then the repair should be refused as not repairable
   ✔  And the repair should have written nothing
  Scenario Outline: The repair refuses an object it must not touch
   ✔  Given a sha256 object committed at "v2" whose head version inventory was removed
   ✔  And the object was then changed by a reservation held by another writer
   ✔  When the version-inventory repair runs
   ✔  Then the repair should be refused as a held reservation
   ✔  And the repair should have written nothing
  Scenario: A repair whose reservation is lost writes nothing more
   ✔  Given a sha256 object committed at "v2" whose head version inventory was removed
   ✔  And the reservation passes to another writer after "obj/v2/inventory.json" is written
   ✔  When the version-inventory repair runs
   ✔  Then the repair should be refused as a lost reservation
   ✔  And "obj/v2/inventory.json.sha256" should not be in the repaired object
   ✔  And the logical state should be unchanged by the repair
  Scenario: An interrupted repair is completed by running it again
   ✔  Given a sha256 object committed at "v2" whose head version inventory was removed
   ✔  And a repair crashed before writing "obj/v2/inventory.json.sha256"
   ✔  Then the logical state should be unchanged by the repair
   ✔  And a commit of "v3" on the repaired object should be refused for the missing head version sidecar
   ✔  When the version-inventory repair runs again
   ✔  Then the repair should have written only "v2/inventory.json.sha256"
   ✔  And the repaired object should validate with zero errors and without W010
   ✔  And a commit of "v3" on the repaired object should succeed
  Scenario Outline: An interrupted repair on a damaged object is refused
   ✔  Given a sha256 object committed at "v2" whose head version inventory was removed
   ✔  And a repair crashed before writing "obj/v2/inventory.json.sha256"
   ✔  And the object was then changed by a content file whose digest no longer matches
   ✔  When the version-inventory repair runs again
   ✔  Then the repair should be refused as invalid
   ✔  And the repair should have written nothing
  Scenario Outline: An interrupted repair on a damaged object is refused
   ✔  Given a sha256 object committed at "v2" whose head version inventory was removed
   ✔  And a repair crashed before writing "obj/v2/inventory.json.sha256"
   ✔  And the object was then changed by a root sidecar that does not match
   ✔  When the version-inventory repair runs again
   ✔  Then the repair should be refused as a root sidecar mismatch
   ✔  And the repair should have written nothing
  Scenario Outline: An interrupted repair on a damaged object is refused
   ✔  Given a sha256 object committed at "v2" whose head version inventory was removed
   ✔  And a repair crashed before writing "obj/v2/inventory.json.sha256"
   ✔  And the object was then changed by an unlisted file in the head version directory
   ✔  When the version-inventory repair runs again
   ✔  Then the repair should be refused as not repairable
   ✔  And the repair should have written nothing
  Scenario Outline: An interrupted repair on a damaged object is refused
   ✔  Given a sha256 object committed at "v2" whose head version inventory was removed
   ✔  And a repair crashed before writing "obj/v2/inventory.json.sha256"
   ✔  And the object was then changed by a head version inventory that differs
   ✔  When the version-inventory repair runs again
   ✔  Then the repair should be refused as not repairable
   ✔  And the repair should have written nothing
  Scenario Outline: An interrupted repair on a damaged object is refused
   ✔  Given a sha256 object committed at "v2" whose head version inventory was removed
   ✔  And a repair crashed before writing "obj/v2/inventory.json.sha256"
   ✔  And the object was then changed by a reservation held by another writer
   ✔  When the version-inventory repair runs again
   ✔  Then the repair should be refused as a held reservation
   ✔  And the repair should have written nothing
  Scenario: Opening, reading and validating a W010 object never repairs it
   ✔  Given a copy of the pinned W010 fixture object
   ✔  When the object is opened, read and validated
   ✔  Then nothing should have been written to the storage root
Feature: UI view API
  Scenario: The root lists implied folders before files
   ✔> Given an object whose "v1" holds "readme.md" and "docs/a.txt" and whose "v2" changes "docs/a.txt"
   ✔  When the root folder of "v2" is listed
   ✔  Then the listing should show "docs/" then "readme.md"
   ✔  And "docs/a.txt" should show its size, digest and the version that last changed it
  Scenario: Adding a file beneath a new folder persists the folder
   ✔> Given an object whose "v1" holds "readme.md" and "docs/a.txt" and whose "v2" changes "docs/a.txt"
   ✔  When a file "pending/first.txt" is added through the view API
   ✔  Then the object head should be "v3" through the view API
   ✔  And the root folder of "v3" should show "pending/"
  Scenario: Moving a folder commits one version and writes no bytes
   ✔> Given an object whose "v1" holds "readme.md" and "docs/a.txt" and whose "v2" changes "docs/a.txt"
   ✔  When the folder "docs" is moved to "archive/docs" through the view API
   ✔  Then the object head should be "v3" through the view API
   ✔  And the view write should have written nothing
   ✔  And "archive/docs/a.txt" should exist at "v3"
  Scenario: A listing is paged with an opaque cursor
   ✔> Given an object whose "v1" holds "readme.md" and "docs/a.txt" and whose "v2" changes "docs/a.txt"
   ✔  When the root folder of "v2" is listed one entry per page
   ✔  Then the first page should show "docs/" and give a cursor
   ✔  And the next page should show "readme.md" and give no cursor
  Scenario: A view write on a head without its version inventory is refused and not repaired
   ✔> Given an object whose "v1" holds "readme.md" and "docs/a.txt" and whose "v2" changes "docs/a.txt"
   ✔  Given the head version inventory was removed
   ✔  When a file "x.txt" is added through the view API
   ✔  Then the view write should be refused for the missing version inventory
   ✔  And the staging area should be empty
  Scenario: Ranged reads are bounded
   ✔> Given an object whose "v1" holds "readme.md" and "docs/a.txt" and whose "v2" changes "docs/a.txt"
   ✔  When a range larger than the read bound is requested
   ✔  Then the read should be refused as an invalid request
Feature: Local write order and unpublished versions
  Scenario: A new version is published in write order
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  When writer "writer-a" commits "v2" adding "d.txt"
   ✔  Then the commit receipt should report no reservation takeover
   ✔  And the reservation should come before every "v2" byte
   ✔  And the writes should end with the version inventory, the root inventory and the root sidecar
   ✔  And the object head should be "v2"
   ✔  And the object should validate with zero errors
  Scenario: Unchanged and renamed files reuse their stored bytes
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  When writer "writer-a" commits "v2" renaming "b.txt" to "c.txt"
   ✔  Then no content should be written under "v2"
   ✔  And "c.txt" should resolve to the content path "v1/content/b.txt"
  Scenario Outline: A crash leaves the new version unpublished until it is recovered
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  Given writer "writer-a" crashed while writing "obj/v2/content/d.txt" during the commit of "v2"
   ✔  When I open the written object
   ✔  Then the object head should be "v1"
   ✔  And pinning "v2" should be refused as an unknown version
   ✔  When the crashed writer's lease lapses and writer "writer-b" retries the commit
   ✔  Then the object head should be "v2"
   ✔  And the commit receipt should report a reservation takeover
   ✔  And the history should list "v1, v2"
   ✔  And the object should validate with zero errors
  Scenario Outline: A crash leaves the new version unpublished until it is recovered
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  Given writer "writer-a" crashed while writing "obj/v2/inventory.json.sha256" during the commit of "v2"
   ✔  When I open the written object
   ✔  Then the object head should be "v1"
   ✔  And pinning "v2" should be refused as an unknown version
   ✔  When the crashed writer's lease lapses and writer "writer-b" retries the commit
   ✔  Then the object head should be "v2"
   ✔  And the commit receipt should report a reservation takeover
   ✔  And the history should list "v1, v2"
   ✔  And the object should validate with zero errors
  Scenario Outline: A crash leaves the new version unpublished until it is recovered
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  Given writer "writer-a" crashed while writing "obj/inventory.json" during the commit of "v2"
   ✔  When I open the written object
   ✔  Then the object head should be "v1"
   ✔  And pinning "v2" should be refused as an unknown version
   ✔  When the crashed writer's lease lapses and writer "writer-b" retries the commit
   ✔  Then the object head should be "v2"
   ✔  And the commit receipt should report a reservation takeover
   ✔  And the history should list "v1, v2"
   ✔  And the object should validate with zero errors
  Scenario Outline: A crash leaves the new version unpublished until it is recovered
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  Given writer "writer-a" crashed while writing "obj/inventory.json.sha256" during the commit of "v2"
   ✔  When I open the written object
   ✔  Then the object head should be "v1"
   ✔  And pinning "v2" should be refused as an unknown version
   ✔  When the crashed writer's lease lapses and writer "writer-b" retries the commit
   ✔  Then the object head should be "v2"
   ✔  And the commit receipt should report a reservation takeover
   ✔  And the history should list "v1, v2"
   ✔  And the object should validate with zero errors
  Scenario: A second writer cannot reserve a version that is held
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  Given writer "writer-b" holds the reservation for "v2"
   ✔  When writer "writer-a" commits "v2" adding "d.txt"
   ✔  Then the commit should be refused because the reservation is held
   ✔  And no byte should be written under "v2"
  Scenario: A stale lease holder cannot write content after reassignment
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  Given the lease passes to writer "writer-b" after "obj/v2/content/d.txt" is written
   ✔  When writer "writer-a" commits "v2" adding "d.txt" and "e.txt"
   ✔  Then the commit should be refused because the reservation was lost
   ✔  And "obj/v2/content/e.txt" should not be stored
   ✔  And the object head should be "v1"
  Scenario: A stale lease holder cannot publish the head after reassignment
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  Given the lease passes to writer "writer-b" after "obj/v2/inventory.json.sha256" is written
   ✔  When writer "writer-a" commits "v2" adding "d.txt"
   ✔  Then the commit should be refused because the reservation was lost
   ✔  And the root inventory should be unchanged
   ✔  And the object head should be "v1"
  Scenario: A moved head is refused without publishing
   ✔> Given an OCFL object "obj" committed at "v1" through the engine writer
   ✔  Given writer "writer-b" has committed "v2" adding "d.txt"
   ✔  When writer "writer-a" commits on top of "v1" adding "e.txt"
   ✔  Then the commit should be refused because the head moved to "v2"
   ✔  And the object head should be "v2"
[Summary]
18 features
169 scenarios (166 passed, 3 skipped)
806 steps (803 passed, 3 skipped)
     Running tests/integration/bound_files.rs (<target>/debug/deps/integration_bound_files-f84cb23c0ddeb256)

running 15 tests
test a_bound_file_may_not_replace_a_staged_one ... ok
test a_bound_only_commit_with_no_files_publishes_nothing ... ok
test bound_files_over_the_commit_byte_bound_publish_nothing ... ok
test a_bound_only_commit_adds_a_version_holding_only_the_bound_files ... ok
test too_many_bound_files_are_refused ... ok
test a_failing_function_publishes_nothing_and_keeps_the_staging_area ... ok
test bound_bytes_the_object_holds_are_not_written_again ... ok
test bound_files_follow_the_publication_order ... ok
test bound_files_carry_the_reserved_version_and_created_time ... ok
test the_function_runs_under_the_version_reservation ... ok
test a_bound_only_commit_leaves_staged_changes_alone ... ok
test the_function_is_told_when_the_reservation_took_over_a_lease ... ok
test a_rebased_commit_binds_its_files_to_the_new_version ... ok
test version_user_and_message_pass_through_unchanged ... ok
test revert_and_reinstate_also_carry_bound_files ... ok

test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s

     Running tests/integration/change_model.rs (<target>/debug/deps/integration_change_model-da88926887fb6ce8)

running 30 tests
test a_path_that_conflicts_with_a_directory_is_refused_when_staged ... ok
test a_damaged_or_foreign_staging_index_is_refused ... ok
test a_head_without_its_version_inventory_stays_refused_and_unrepaired ... ok
test a_staged_tree_conflicts_with_a_path_a_newer_version_added ... ok
test a_tree_at_the_root_of_a_backend_is_staged ... ok
test a_damaged_staged_blob_is_staged_again ... ok
test a_reverse_diff_reports_restored_content_as_reinstated ... ok
test a_staging_area_inside_an_object_cannot_be_reset ... ok
test an_uncommitted_first_version_of_another_object_is_refused ... ok
test an_object_root_holding_git_metadata_is_refused ... ok
test an_empty_change_set_publishes_nothing ... ok
test checkout_to_the_root_of_a_backend_uses_the_logical_paths ... ok
test checkout_writes_a_version_to_a_caller_location ... ok
test changes_staged_during_a_commit_are_kept ... ok
test checkout_writes_nothing_when_any_destination_is_inside_an_ocfl_root ... ok
test compute_delta_without_an_inventory_has_an_empty_base ... ok
test compute_delta_classifies_a_working_state_against_a_base ... ok
test removing_or_renaming_an_invalid_path_is_refused_as_invalid ... ok
test reinstate_refuses_a_path_the_version_does_not_hold ... ok
test log_and_diff_read_the_inventory ... ok
test staging_and_checkout_inside_an_ocfl_root_are_refused ... ok
test staging_is_never_inside_the_object_and_reads_need_none_of_it ... ok
test a_moved_head_that_touched_a_staged_path_reports_a_conflict ... ok
test a_working_directory_is_staged_as_one_change_set ... ok
test a_reinstated_path_copies_no_bytes ... ok
test reinstate_commits_a_new_version_with_the_chosen_paths ... ok
test a_commit_writes_only_bytes_the_manifest_lacks ... ok
test revert_commits_a_new_version_without_touching_earlier_ones ... ok
test a_moved_head_is_rebased_onto ... ok
test committed_objects_pass_the_engine_and_community_validators ... ok

test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.82s

     Running tests/integration/cli_commands.rs (<target>/debug/deps/integration_cli_commands-12fc47fa8a6089b9)

running 25 tests
test a_commit_with_nothing_staged_publishes_nothing ... ok
test a_directory_that_is_not_a_storage_root_is_refused ... ok
test a_new_object_needs_an_identifier_and_an_existing_one_checks_it ... ok
test object_dirs_names_the_object_directory_a_command_edits ... ok
test checkout_into_an_ocfl_root_is_refused_before_anything_is_written ... ok
test control_characters_in_a_logical_path_are_escaped_when_printed ... ok
test cat_prints_the_bytes_of_a_logical_file ... ok
test cat_emits_no_bytes_for_a_corrupted_file_and_accepts_dash_prefixed_paths ... ok
test diff_compares_two_versions ... ok
test checkout_writes_a_version_outside_the_object ... ok
test list_prints_the_digest_and_path_of_each_logical_file ... ok
test the_command_table_matches_adr_036 ... ok
test usage_errors_are_reported_and_help_is_printed ... ok
test stage_and_commit_create_an_object_the_validator_accepts ... ok
test validate_reports_each_broken_rule_and_exits_1 ... ok
test warnings_are_printed_and_do_not_fail_validation ... ok
test status_and_diff_show_the_staged_changes ... ok
test a_held_version_reservation_refuses_the_commit ... ok
test reinstate_brings_a_path_of_an_earlier_version_back ... ok
test revert_publishes_one_new_version_and_keeps_the_earlier_ones ... ok
test validate_and_list_cover_every_object_of_a_storage_root ... ok
test stage_refuses_an_empty_directory_and_any_overlap_with_the_object ... ok
test status_of_an_unchanged_object_says_nothing_is_staged ... ok
test log_lists_versions_newest_first_with_user_and_message ... ok
test one_file_can_be_staged_removed_renamed_and_the_staging_reset ... ok

test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.44s

     Running tests/integration/content_fixtures.rs (<target>/debug/deps/integration_content_fixtures-22a6a5337e935749)

running 8 tests
test a_non_executable_validator_on_path_is_passed_over ... ok
test the_pinned_content_fixtures_are_all_written ... ok
test spec_ex_full_keeps_the_callers_version_metadata ... ok
test written_objects_use_sha256_and_its_sidecar ... ok
test unchanged_and_reinstated_bytes_are_not_written_again ... ok
test every_content_fixture_is_written_one_version_per_directory_in_memory ... ok
test earlier_versions_are_never_changed_by_later_commits ... ok
test every_content_fixture_written_to_a_directory_passes_the_engine_and_community_validators ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s

     Running tests/integration/copy_guard_warnings.rs (<target>/debug/deps/integration_copy_guard_warnings-c92436a568290062)

running 4 tests
test the_warning_comes_from_the_engine_target ... ok
test a_refused_copy_file_names_the_source_object_and_version ... ok
test a_refused_checkout_names_the_object_and_version ... ok
test a_refused_staging_write_names_the_object_without_a_version ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s

     Running tests/integration/enumerate_state.rs (<target>/debug/deps/integration_enumerate_state-e66fe42e25e79d0c)

running 14 tests
test an_empty_storage_root_enumerates_nothing ... ok
test a_git_directory_in_an_object_root_stops_the_storage_root_from_opening ... ok
test every_committed_version_is_enumerated_oldest_first ... ok
test a_broken_object_yields_one_error_and_the_next_object_is_still_enumerated ... ok
test files_the_inventory_does_not_list_are_not_enumerated ... ok
test an_object_whose_sidecar_or_head_inventory_is_wrong_is_refused_with_its_code ... ok
test a_version_above_the_committed_head_is_not_enumerated ... ok
test the_pinned_fixture_tree_is_present ... ok
test a_root_inventory_its_sidecar_does_not_commit_reports_an_unpublished_head ... ok
test head_events_name_every_field_of_each_committed_file_in_memory ... ok
test bad_fixtures_among_good_ones_are_reported_and_the_good_ones_still_enumerate ... ok
test every_good_and_warning_fixture_enumerates_as_its_inventory_says_in_memory ... ok
test head_events_name_every_field_of_each_committed_file_on_a_filesystem ... ok
test every_good_and_warning_fixture_enumerates_as_its_inventory_says_on_a_filesystem ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.13s

     Running tests/integration/fixture_conformance.rs (<target>/debug/deps/integration_fixture_conformance-5b4d016cb6dfa6e5)

running 4 tests
test the_tree_is_the_pinned_one_with_no_object_left_out ... ok
test every_warning_fixture_has_zero_errors_and_its_prefix_warnings ... ok
test every_good_fixture_validates_with_zero_errors ... ok
test every_bad_fixture_is_rejected ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s

     Running tests/integration/fixture_inventories.rs (<target>/debug/deps/integration_fixture_inventories-c555500ebc92a238)

running 3 tests
test inventory_level_bad_fixtures_are_refused ... ok
test other_bad_fixtures_report_how_their_root_inventory_reads ... ok
test valid_and_warning_fixtures_parse_and_verify ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests/integration/fixture_reads.rs (<target>/debug/deps/integration_fixture_reads-19aa431b22c2fd90)

running 3 tests
test bad_fixtures_a_reader_meets_are_refused_with_their_codes ... ok
test every_warning_fixture_reads_with_matching_digests ... ok
test every_version_of_every_good_fixture_reads_with_matching_digests ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s

     Running tests/integration/fs_conformance.rs (<target>/debug/deps/integration_fs_conformance-e6349eacb9c08d6d)

running 48 tests
test filesystem::missing_key_is_not_found ... ok
test filesystem::listing_under_a_file_is_empty ... ok
test filesystem::chunk_reader_never_returns_bytes_past_the_limit ... ok
test filesystem::chunk_reader_stops_exactly_at_the_limit ... ok
test filesystem::key_below_a_file_is_not_found ... ok
test filesystem::chunk_reader_bounds ... ok
test filesystem::lookalike_temporary_names_are_listed ... ok
test filesystem::delete_is_idempotent ... ok
test filesystem::multipart_abort_leaves_nothing ... ok
test filesystem::put_get_head_exists ... ok
test filesystem::single_put_is_bounded ... ok
test filesystem::put_replaces ... ok
test filesystem::compare_and_swap ... ok
test filesystem::list_pages_in_lexical_order ... ok
test filesystem::multipart_complete_honours_cas ... ok
test fs_abort_removes_the_upload_staging_directory ... ok
test filesystem::multipart_rejects_bad_parts ... ok
test fs_complete_refuses_an_oversized_key_record ... ok
test fs_complete_closes_the_upload_durably ... ok
test fs_create_multipart_refuses_a_key_larger_than_its_record_cap ... ok
test fs_backend_leaves_no_temporary_files_or_staging ... ok
test fs_default_staging_is_outside_a_root_that_holds_the_temp_dir ... ok
test fs_backend_writes_plain_files_under_the_root ... ok
test fs_complete_refuses_a_symlinked_key_record ... ok
test fs_create_multipart_refuses_a_symlinked_uploads_directory ... ok
test fs_complete_refuses_a_fifo_part_without_blocking ... ok
test fs_keys_cannot_escape_through_a_symlinked_parent ... ok
test fs_delete_prunes_empty_directories ... ok
test fs_keys_cannot_read_through_a_symlinked_file ... ok
test fs_listing_returns_only_regular_files ... ok
test filesystem::multipart_round_trip_streams_in_chunks ... ok
test fs_prefix_listing_skips_a_partial_name_sibling ... ok
test fs_reserved_internal_names_are_rejected ... ok
test fs_root_is_reported_canonical ... ok
test fs_staging_aliased_into_the_root_is_rejected ... ok
test fs_part_open_errors_are_not_reported_as_part_mismatch ... ok
test fs_staging_must_be_outside_the_storage_root ... ok
test fs_staging_reached_through_a_symlink_into_the_root_is_rejected ... ok
test fs_upload_ids_cannot_follow_a_symlink_out_of_staging ... ok
test fs_writes_refuse_a_symlinked_lock_file ... ok
test fs_upload_ids_do_not_cross_roots_sharing_staging ... ok
test filesystem::parts_above_the_read_chunk_are_accepted ... ok
test fs_prefix_listing_skips_unrelated_subtrees ... ok
test fs_walk_depth_bound_is_exact ... ok
test fs_create_only_has_one_winner_across_instances_sharing_staging ... ok
test fs_head_swap_has_one_winner_across_instances ... ok
test fs_create_only_has_one_winner_across_instances_with_separate_staging ... ok
test fs_abort_and_upload_part_never_resurrect_an_upload ... ok

test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.96s

     Running tests/integration/hierarchy_guard.rs (<target>/debug/deps/integration_hierarchy_guard-c898899a688fdfeb)

running 18 tests
test a_root_that_was_never_written_passes ... ok
test a_root_that_is_a_regular_file_is_rejected ... ok
test a_root_written_through_the_backend_passes ... ok
test a_prefix_below_a_regular_file_is_rejected ... ok
test deletes_leave_no_empty_directories ... ok
test an_empty_git_directory_is_rejected ... ok
test a_missing_prefix_passes ... ok
test a_hierarchy_check_below_a_prefix_skips_the_rest ... ok
test an_empty_directory_is_rejected ... ok
test a_populated_git_directory_is_rejected ... ok
test unix::a_dangling_symlink_is_rejected ... ok
test unix::a_fifo_is_rejected ... ok
test unix::a_hard_link_is_rejected ... ok
test unix::a_symlinked_directory_is_rejected ... ok
test unix::a_link_with_a_reserved_name_is_rejected ... ok
test unix::a_symlinked_prefix_is_rejected ... ok
test unix::a_symlinked_file_is_rejected ... ok
test unix::links_and_empty_directories_inside_a_preserved_git_are_rejected ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s

     Running tests/integration/independent_recovery.rs (<target>/debug/deps/integration_independent_recovery-b73c4b4ae9872fbb)

running 10 tests
test a_community_validator_accepts_the_copy_and_rejects_a_tampered_one ... ok
test a_changed_earlier_version_inventory_is_detected ... ok
test a_changed_root_inventory_with_its_sidecar_untouched_is_refused_on_open ... ok
test the_copy_holds_only_ocfl_files_no_database_staging_or_git ... ok
test a_changed_inventory_with_a_recomputed_sidecar_is_still_detected ... ok
test an_independent_reader_rebuilds_files_folders_and_sidecar_pairs_from_the_copy ... ok
test a_changed_original_is_reported_as_a_digest_error_and_never_served ... ok
test a_copy_without_a_head_version_inventory_stays_refused_and_is_not_repaired ... ok
test a_copy_made_with_ordinary_tools_opens_validates_and_enumerates_like_the_source ... ok
test inspecting_the_copy_changes_neither_the_copy_nor_the_source ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.52s

     Running tests/integration/logical_file.rs (<target>/debug/deps/integration_logical_file-ee01afe6aa49a4ae)

running 7 tests
test git_directory_blocks_reads_and_writes ... ok
test invalid_paths_are_rejected_before_the_git_guard ... ok
test escaping_paths_are_rejected ... ok
test write_then_read_round_trips_on_a_real_directory ... ok
test missing_file_is_io_not_found ... ok
test names_containing_two_dots_are_allowed ... ok
test large_files_round_trip_through_bounded_chunks ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s

     Running tests/integration/memory_conformance.rs (<target>/debug/deps/integration_memory_conformance-8474383d99ec4528)

running 18 tests
test memory::listing_under_a_file_is_empty ... ok
test memory::lookalike_temporary_names_are_listed ... ok
test memory::missing_key_is_not_found ... ok
test memory::chunk_reader_stops_exactly_at_the_limit ... ok
test memory::chunk_reader_never_returns_bytes_past_the_limit ... ok
test memory::key_below_a_file_is_not_found ... ok
test memory::chunk_reader_bounds ... ok
test memory::delete_is_idempotent ... ok
test memory::list_pages_in_lexical_order ... ok
test memory::compare_and_swap ... ok
test memory::multipart_abort_leaves_nothing ... ok
test memory::multipart_complete_honours_cas ... ok
test memory::multipart_rejects_bad_parts ... ok
test memory::put_get_head_exists ... ok
test memory::put_replaces ... ok
test memory::single_put_is_bounded ... ok
test memory::multipart_round_trip_streams_in_chunks ... ok
test memory::parts_above_the_read_chunk_are_accepted ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.23s

     Running tests/integration/opaque_bytes.rs (<target>/debug/deps/integration_opaque_bytes-4dc598c52d061256)

running 9 tests
test the_profile_scan_finds_profile_code_and_encryption_crates ... ok
test a_changed_sealed_file_is_refused_with_e092 ... ok
test the_plaintext_check_finds_an_owner_readable_object ... ok
test unchanged_sealed_bytes_are_not_written_again ... ok
test both_profiles_use_the_same_engine_calls ... ok
test the_engine_has_no_profile_or_encryption_types ... ok
test every_byte_value_and_ocfl_lookalike_content_round_trips ... ok
test sealed_content_fixtures_validate_and_only_the_caller_recovers_them ... ok
test a_file_above_one_chunk_streams_back_in_bounded_chunks ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.14s

     Running tests/integration/read_objects.rs (<target>/debug/deps/integration_read_objects-bd0cdc0a99b7c173)

running 36 tests
test a_head_version_inventory_removed_during_open_counts_as_missing ... ok
test a_head_published_during_open_is_read_again ... ok
test a_head_version_inventory_that_differs_from_the_root_is_e064 ... ok
test a_missing_head_version_inventory_is_allowed ... ok
test a_storage_root_with_too_many_0_files_is_refused ... ok
test a_file_that_grows_during_a_read_is_never_buffered_past_its_bound ... ok
test an_object_at_the_backend_root_opens ... ok
test an_oversized_declaration_is_refused_before_it_is_read ... ok
test an_oversized_sidecar_is_refused_before_it_is_read ... ok
test an_unknown_ocfl_version_is_refused_as_unsupported ... ok
test a_copy_into_a_storage_root_is_refused ... ok
test a_copy_into_its_own_object_root_is_refused ... ok
test declaration_faults_have_their_codes ... ok
test declaration_listings_with_a_bad_continuation_are_refused ... ok
test a_copy_under_an_unknown_version_declaration_is_refused ... ok
test a_copy_that_fails_its_digest_is_never_published ... ok
test content_missing_from_storage_is_e092 ... ok
test files_under_a_0_prefixed_directory_are_not_declarations ... ok
test a_copy_beside_a_declaration_lookalike_succeeds ... ok
test inventory_and_sidecar_faults_have_their_codes ... ok
test objects_with_ten_or_more_versions_open ... ok
test a_logical_file_copies_into_another_key ... ok
test opening_a_storage_root_runs_the_guard ... ok
test a_copy_into_another_object_root_is_refused ... ok
test roots_declared_as_another_ocfl_version_are_refused ... ok
test content_that_does_not_match_its_digest_is_e092 ... ok
test a_storage_root_discovers_its_outermost_objects ... ok
test storage_root_declaration_faults_have_their_codes ... ok
test every_logical_file_streams_in_bounded_chunks ... ok
test every_version_resolves_through_state_and_manifest ... ok
test files_outside_the_inventory_are_not_logical_state ... ok
test history_and_diff_come_from_the_inventory ... ok
test only_versions_and_paths_in_the_inventory_can_be_pinned ... ok
test a_version_above_the_root_head_is_unpublished ... ok
test opening_an_object_runs_the_git_guard ... ok
test sha512_objects_with_uppercase_digests_read ... ok

test result: ok. 36 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.11s

     Running tests/integration/stage_file.rs (<target>/debug/deps/integration_stage_file-59a33c5df84591b8)

running 9 tests
test an_invalid_logical_path_is_refused_before_the_source_is_read ... ok
test a_path_under_a_logical_file_is_refused_before_the_source_is_read ... ok
test stage_file_answers_the_digest_and_stages_the_blob_stage_bytes_would ... ok
test a_corrupt_or_stale_staged_blob_is_replaced_with_the_source_bytes ... ok
test a_blob_the_staging_area_holds_is_not_copied_again ... ok
test a_file_whose_digest_the_manifest_holds_is_not_copied ... ok
test a_file_that_changes_between_the_two_reads_is_refused ... ok
test the_commit_of_a_streamed_file_keeps_the_write_order ... ok
test a_file_larger_than_one_chunk_is_read_in_bounded_chunks ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.16s

     Running tests/integration/validate_objects.rs (<target>/debug/deps/integration_validate_objects-783e1288205572a1)

running 40 tests
test a_missing_version_directory_is_e010 ... ok
test a_missing_version_inventory_is_w010 ... ok
test a_missing_content_file_is_e092 ... ok
test a_changed_content_directory_is_e019 ... ok
test a_missing_root_inventory_is_e063 ... ok
test a_content_file_missing_from_the_manifest_is_e023 ... ok
test a_root_that_is_not_a_key_prefix_is_refused ... ok
test a_manifest_path_outside_a_content_directory_is_e042 ... ok
test a_root_inventory_of_another_specification_is_e038 ... ok
test a_missing_content_path_that_has_fixity_is_e092_and_e093 ... ok
test a_head_version_inventory_that_differs_from_the_root_is_e064 ... ok
test a_prior_version_state_that_differs_is_e066 ... ok
test a_version_inventory_manifest_path_outside_a_content_directory_is_e042 ... ok
test a_sidecar_without_its_version_inventory_is_e015 ... ok
test a_version_inventory_must_name_its_own_version_as_head ... ok
test a_version_directory_holds_only_its_own_inventorys_sidecar ... ok
test a_valid_object_has_no_errors_or_warnings ... ok
test a_version_inventory_with_another_id_is_e037 ... ok
test a_sha256_object_is_valid_with_w004 ... ok
test a_version_directory_inventory_alone_is_not_a_commit ... ok
test a_version_inventory_of_an_older_specification_is_e103 ... ok
test an_ocfl_1_0_object_is_outside_the_validators_scope ... ok
test an_unparsable_root_inventory_reports_its_code ... ok
test an_unparsable_version_inventory_reports_its_code ... ok
test content_that_does_not_match_its_digest_is_e092 ... ok
test every_finding_carries_an_ocfl_code_and_its_location ... ok
test declaration_faults_are_e003_and_e007 ... ok
test extensions_hold_only_extension_directories ... ok
test fixity_values_are_verified_and_unknown_algorithms_ignored ... ok
test prior_version_metadata_that_differs_is_w011 ... ok
test version_inventory_sidecars_are_checked ... ok
test root_sidecar_faults_are_e058_e060_and_e061 ... ok
test version_directory_entries_are_e015_and_w002 ... ok
test unknown_entries_in_the_object_root_are_e001 ... ok
test inventory_warnings_have_their_codes ... ok
test a_soft_link_is_e090 ... ok
test a_valid_object_on_a_filesystem_has_no_errors ... ok
test validation_goes_on_after_an_empty_directory ... ok
test an_empty_directory_is_e024 ... ok
test an_object_listed_in_short_pages_validates ... ok

test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.04s

     Running tests/integration/version_inventory_repair.rs (<target>/debug/deps/integration_version_inventory_repair-ed580e8af1ea84fa)

running 15 tests
test a_head_that_already_has_its_version_inventory_is_refused ... ok
test a_reservation_held_by_another_writer_refuses_the_repair ... ok
test a_head_with_an_unlisted_file_is_refused ... ok
test a_repair_reports_whether_it_took_over_a_lapsed_reservation ... ok
test a_head_version_inventory_that_differs_from_the_root_is_refused ... ok
test opening_reading_and_validating_never_repair ... ok
test an_interrupted_repair_on_damaged_content_is_refused ... ok
test an_interrupted_repair_whose_root_sidecar_does_not_match_is_refused ... ok
test a_lost_reservation_stops_the_repair_before_its_next_write ... ok
test the_w010_fixture_is_repaired_and_stays_closed_to_commits_as_sha512 ... ok
test a_repaired_sha256_object_becomes_editable ... ok
test an_interrupted_repair_with_another_unlisted_file_is_refused ... ok
test an_object_whose_root_sidecar_does_not_match_is_refused ... ok
test an_interrupted_repair_is_completed_by_running_it_again ... ok
test an_object_with_a_validator_error_is_refused ... ok

test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.52s

     Running tests/integration/view_api.rs (<target>/debug/deps/integration_view_api-2f15a13ea4d65a15)

running 18 tests
test file_details_carry_storage_facts_only ... ok
test a_cursor_from_another_listing_is_refused ... ok
test an_empty_folder_is_persisted_only_by_a_file_beneath_it ... ok
test a_write_is_refused_while_other_changes_are_staged ... ok
test a_write_refused_by_the_change_model_leaves_staging_clean ... ok
test fixity_values_and_digest_spelling_come_from_the_inventory ... ok
test a_fixity_check_reports_every_digest_it_verifies ... ok
test listing_a_missing_folder_or_a_file_is_refused ... ok
test a_file_history_lists_the_versions_that_changed_it ... ok
test ranged_reads_return_the_requested_bytes_within_the_bound ... ok
test a_leftover_empty_index_does_not_cause_a_false_conflict ... ok
test listing_pages_with_an_opaque_cursor ... ok
test view_results_serialize_to_json ... ok
test the_root_of_an_empty_version_is_an_empty_page ... ok
test reads_and_writes_refuse_invalid_paths_and_ranges ... ok
test a_folder_lists_implied_folders_and_files_at_a_pinned_version ... ok
test objects_written_through_the_view_api_pass_the_community_validator ... ok
test add_move_and_remove_commit_one_version_each_through_the_change_model ... ok

test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.69s

     Running tests/integration/write_order.rs (<target>/debug/deps/integration_write_order-3d19051896594637)

running 25 tests
test a_crash_before_the_first_root_sidecar_publishes_nothing ... ok
test a_git_directory_in_the_object_root_refuses_the_commit ... ok
test a_head_without_its_version_inventory_is_refused ... ok
test a_head_version_inventory_that_does_not_match_is_refused ... ok
test a_moved_head_is_refused_without_publishing ... ok
test a_new_object_commits_as_v1_and_validates ... ok
test a_crash_between_content_and_inventories_leaves_vn_unpublished ... ok
test a_crash_before_the_root_sidecar_reads_as_unpublished ... ok
test a_reservation_held_by_another_writer_refuses_the_commit ... ok
test a_crash_before_the_root_inventory_leaves_vn_unpublished ... ok
test a_new_object_is_reserved_before_any_object_root_byte ... ok
test a_commit_reports_whether_it_took_over_a_lapsed_reservation ... ok
test an_object_that_does_not_use_sha256_is_refused ... ok
test a_crash_while_writing_content_leaves_vn_unpublished ... ok
test an_uncommitted_first_version_cannot_be_taken_over_by_another_object ... ok
test a_stale_lease_holder_cannot_publish_the_head_after_reassignment ... ok
test creating_an_object_that_exists_is_refused ... ok
test staged_bytes_that_change_after_assembly_are_refused ... ok
test invalid_drafts_are_refused_before_any_reservation ... ok
test a_stale_lease_holder_cannot_write_content_after_reassignment ... ok
test an_unpublished_vn_is_reported_by_the_validator ... ok
test earlier_versions_and_inventories_are_never_changed ... ok
test the_next_version_writes_only_new_bytes ... ok
test leftovers_of_an_unpublished_vn_are_reconciled_under_the_reservation ... ok
test writes_follow_the_publication_order ... ok

test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.97s

     Running tests/unit/digest.rs (<target>/debug/deps/unit_digest-55dced28da5621c1)

running 6 tests
test sha256_is_the_engine_algorithm ... ok
test only_real_digests_match ... ok
test names_and_lengths_follow_ocfl ... ok
test digests_compare_without_regard_to_case ... ok
test known_vectors_match ... ok
test streaming_matches_one_shot ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/fixity.rs (<target>/debug/deps/unit_fixity-363bb35197244980)

running 5 tests
test algorithms_outside_the_table_are_not_supported ... ok
test digests_match_without_regard_to_case ... ok
test chunked_hashing_equals_one_shot_hashing ... ok
test only_hex_digests_of_the_algorithms_length_match ... ok
test every_fixity_table_algorithm_has_its_known_answer ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/git_guard.rs (<target>/debug/deps/unit_git_guard-ae0e970a4bf715ea)

running 20 tests
test an_empty_storage_root_passes ... ok
test git_in_the_storage_root_is_rejected ... ok
test a_continuation_that_skips_keys_is_refused ... ok
test an_empty_page_with_a_continuation_is_refused ... ok
test a_declaration_inside_content_is_not_an_object_root ... ok
test git_in_a_storage_hierarchy_directory_is_rejected ... ok
test a_continuation_that_makes_no_progress_is_refused ... ok
test a_clean_storage_root_passes ... ok
test a_git_file_in_the_storage_root_is_rejected ... ok
test git_in_an_object_root_is_rejected ... ok
test git_inside_object_content_is_preserved_content ... ok
test object_stores_have_no_links_or_empty_directories ... ok
test reject_git_in_root_checks_one_root ... ok
test reject_git_in_root_refuses_an_escaping_root ... ok
test reject_git_in_root_refuses_invalid_prefixes ... ok
test path_helper::a_root_without_git_passes ... ok
test path_helper::dangling_git_link_is_rejected ... ok
test path_helper::git_directory_is_rejected ... ok
test path_helper::git_file_is_rejected ... ok
test short_pages_do_not_shrink_the_key_bound ... ok

test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s

     Running tests/unit/inventory.rs (<target>/debug/deps/unit_inventory-1d7a20760021e89c)

running 35 tests
test a_non_hex_sha512_digest_is_e031 ... ok
test a_valid_sha512_inventory_parses ... ok
test a_padded_head_outside_the_width_is_refused ... ok
test an_ocfl_1_0_inventory_type_is_recognised ... ok
test a_digest_appears_once_regardless_of_case ... ok
test a_valid_inventory_becomes_typed_data ... ok
test content_directory_defaults_to_content ... ok
test a_repeated_key_is_not_echoed ... ok
test content_directory_must_be_a_direct_child_name ... ok
test deep_nesting_is_refused_without_exhausting_the_stack ... ok
test a_written_inventory_parses_back_to_the_same_data ... ok
test duplicate_json_keys_are_refused ... ok
test every_manifest_digest_is_used_by_a_version ... ok
test errors_name_a_location_only_when_there_is_one ... ok
test malformed_json_is_refused ... ok
test manifest_digests_match_the_algorithm ... ok
test head_must_name_the_highest_version ... ok
test manifest_structure_is_checked ... ok
test mixed_case_digests_are_kept_as_written ... ok
test message_and_user_have_their_shapes ... ok
test content_paths_are_safe_and_unique ... ok
test optional_blocks_may_be_absent_or_empty ... ok
test fixity_follows_the_manifest_structure ... ok
test logical_paths_are_safe_and_unique ... ok
test version_numbers_parse_format_and_advance ... ok
test state_digests_exactly_match_the_manifest ... ok
test unknown_keys_are_refused ... ok
test type_and_digest_algorithm_are_checked ... ok
test version_sequences_start_at_one_without_gaps ... ok
test required_keys_are_enforced ... ok
test versions_must_be_a_non_empty_object ... ok
test version_names_are_v_and_a_positive_integer ... ok
test zero_padded_versions_keep_one_width ... ok
test created_is_an_rfc3339_date_time_to_the_second ... ok
test oversized_input_is_refused_before_parsing ... ok

test result: ok. 35 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running tests/unit/lease.rs (<target>/debug/deps/unit_lease-ae19b74ff43aa35c)

running 19 tests
test a_new_reservation_is_not_a_takeover_unless_marked ... ok
test a_margin_of_half_the_ttl_or_more_is_refused ... ok
test a_held_lease_refuses_every_other_reservation ... ok
test a_record_at_the_largest_token_is_not_wrapped ... ok
test a_lease_within_its_safety_margin_fails_its_fence_check ... ok
test a_corrupt_lease_record_is_reported ... ok
test a_clock_that_cannot_tell_the_time_fails_closed ... ok
test a_reservation_names_its_object_version_holder_and_first_token ... ok
test a_released_lease_is_lost_and_its_token_keeps_growing ... ok
test an_expired_lease_cannot_be_released ... ok
test a_record_too_large_to_read_back_is_not_written ... ok
test a_reservation_reports_whether_it_took_over_an_unreleased_lease ... ok
test an_expired_lease_fails_its_fence_check_even_before_takeover ... ok
test lease_records_live_under_the_store_prefix ... ok
test an_expired_lease_is_taken_over_with_a_higher_token ... ok
test rfc3339_utc_formats_unix_milliseconds ... ok
test objects_are_reserved_independently ... ok
test releasing_a_lost_reservation_is_refused_and_changes_nothing ... ok
test confirming_renews_a_lease_past_half_its_ttl ... ok

test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/namaste_sidecar.rs (<target>/debug/deps/unit_namaste_sidecar-db8be46439a48c38)

running 9 tests
test declaration_file_names_are_recognised ... ok
test an_oversized_sidecar_is_refused_before_it_is_read ... ok
test declarations_have_their_namaste_names_and_contents ... ok
test a_malformed_sidecar_is_refused ... ok
test declaration_contents_must_be_exact ... ok
test a_written_sidecar_verifies ... ok
test sidecar_names_carry_the_algorithm ... ok
test a_sidecar_with_the_wrong_digest_is_refused ... ok
test sidecar_separators_and_case_are_accepted ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/read_state.rs (<target>/debug/deps/unit_read_state-2a6404cb73b35ec0)

running 10 tests
test unchanged_bytes_resolve_to_the_older_version_directory ... ok
test diff_reports_added_and_deleted_paths ... ok
test history_lists_every_version_in_order_with_its_metadata ... ok
test diff_pairs_renames_of_one_digest_in_path_order ... ok
test every_file_is_enumerated_with_its_digest_and_content_path ... ok
test diff_of_an_unknown_version_is_refused ... ok
test diff_reports_renames_and_modifications ... ok
test state_is_resolved_through_the_manifest_at_the_pinned_version ... ok
test a_state_digest_missing_from_the_manifest_is_e050 ... ok
test a_version_the_inventory_does_not_list_is_refused ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests/unit/source_scan.rs (<target>/debug/deps/unit_source_scan-84045df23d3d53df)

running 9 tests
test only_the_fs_backend_and_path_helpers_may_do_io ... ok
test comments_are_ignored_and_line_numbers_kept ... ok
test aliased_imports_are_found ... ok
test grouped_imports_are_found ... ok
test harmless_names_are_not_flagged ... ok
test direct_paths_are_found ... ok
test string_literals_are_not_scanned_as_code ... ok
test names_that_only_contain_a_pattern_are_not_flagged ... ok
test async_runtimes_are_found ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/storage_key.rs (<target>/debug/deps/unit_storage_key-86d48de636a4bd9b)

running 6 tests
test limits_match_the_plan_constraints ... ok
test keys_that_could_escape_the_root_are_rejected ... ok
test entity_tag_is_lowercase_hex_sha256 ... ok
test byte_ranges_are_bounded_by_the_chunk_limit ... ok
test key_segments_are_exposed_in_order ... ok
test relative_slash_separated_keys_are_accepted ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests filesquid_cli

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests filesquid_ocfl

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The three skipped scenarios are in `reusable_ocfl_engine_F-051.feature` (lines 42, 46 and 53: the hosted service crate, the file browser and the UI package). They are skipped on `main` too (166 scenarios, 163 passed, 3 skipped, before this task).

No coverage report: no coverage tool is approved in the ADRs or installed in this repository yet (deferred to Task FS-2.11 in Release 0.4.0), so none was run.

## Release build

`bash scripts/build-fsquid-release.sh`, on x86-64 Linux (Ubuntu 24.04), toolchain 1.99.1 from `rust-toolchain.toml`:

```text
   Compiling filesquid-cli v0.1.0 (<repo>/apps/filesquid/crates/cli)
    Finished `release` profile [optimized] target(s) in 1m 07s
✅ Checked: fsquid --version, and fsquid ocfl validate --root on the fixture storage root (12 objects, 0 invalid)
fsquid 0.1.0
Binary: <target>/fsquid-release/fsquid-0.1.0-x86_64-unknown-linux-gnu
SHA-256: fd886923286393e8d0bcd53bb1ea996db2f483f87eeafbbd8e82385f34d313da  (<target>/fsquid-release/fsquid-0.1.0-x86_64-unknown-linux-gnu.sha256)

real	1m7.636s
```

`bash scripts/build-fsquid-release.sh --target aarch64-unknown-linux-gnu`, cross-built on the same machine with `rustup target add aarch64-unknown-linux-gnu` and Ubuntu's `gcc-aarch64-linux-gnu` (gcc 13.3.0):

```text
    Finished `release` profile [optimized] target(s) in 1m 07s
⚠️  Not checked: a aarch64-unknown-linux-gnu binary does not run on this x86_64-unknown-linux-gnu host. Run 'fsquid --version' and 'fsquid ocfl validate' on the target machine.
fsquid 0.1.0
Binary: <target>/fsquid-release/fsquid-0.1.0-aarch64-unknown-linux-gnu
SHA-256: 2269b4d3ded6151b8a62179fa24c47502cf3af7d913ceaeb2997d7698074aeb8  (<target>/fsquid-release/fsquid-0.1.0-aarch64-unknown-linux-gnu.sha256)
```

The arm64 binary was not run on arm64 hardware. It was run once by hand under user-mode emulation (`qemu-aarch64` 8.2.2 with Ubuntu's arm64 C library): `fsquid --version` printed `fsquid 0.1.0`, and `fsquid ocfl validate --root` on the fixture storage root ended with `12 objects, 0 invalid`, exit code 0. The script does not use the emulator.

The SHA-256 values above are those of this branch at the time of the run; they are not release checksums.

Repeatability was checked once, on this one machine: the feature commit was built by the script from two checkouts at different paths, each with its own Cargo target directory (the second one cold), and both x86-64 binaries had the same SHA-256, `fd886923286393e8d0bcd53bb1ea996db2f483f87eeafbbd8e82385f34d313da`. It was not checked across machines, operating system versions or C compiler versions, and the arm64 binary was built once only.

The script was not run on macOS or Windows.

## Documented commands

Every command added to the READMEs was run as written: the `cargo run -p filesquid-cli` lines of the root README and the `filesquid-cli` README, both forms of the build script, and the fourteen `fsquid` commands of the [OCFL README](../../README.md#fsquid-commands) in a scratch directory (stage, commit, stage, diff, commit, log, list, cat, checkout, revert, reinstate, validate, list of a storage root, validate of a storage root).

## Mocked Environment Variables

None. The tests set `FILESQUID_DATA_DIR` to a scratch directory for the journal, and `TMPDIR` pointed at a scratch directory during the runs.

## Sync Execution Report

- [`ocfl/resources/plan.md`](../plan.md): IO-D.4 narrowed and ticked; IO-D.5 added, unticked.
- [`resources/implementation-plan.md`](../../../../../../resources/implementation-plan.md): IO-D.5 added to the module rows of Task FS-3.3 (description, agent prompt and the two dispatch-table rows). The checklist and the other derived parts are unchanged.
- [`cli/resources/plan.md`](../../../cli/resources/plan.md): the introduction says the OCFL group is registered.
- READMEs: [root](../../../../../../README.md), [`filesquid-ocfl`](../../README.md), [`filesquid-cli`](../../../cli/README.md).
- Feature files: three scenarios in `reusable_ocfl_engine_F-051.feature`, four in `single_fsquid_cli_F-050.feature`.
- No PRD, SRS or ADR change: OCFL-S-015, OCFL-S-006 and ADR 036 already require these commands.
