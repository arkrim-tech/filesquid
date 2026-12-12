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

- A directory with no files is refused by `stage <directory>`, so a mistyped path cannot stage the removal of every file (`a_new_object_needs_an_identifier_and_an_existing_one_checks_it`).
- `--id` is needed on every command that opens a directory without an object, the first `commit` included.
- Control characters in paths, messages and findings are printed escaped (`control_characters_in_a_logical_path_are_escaped_when_printed`).

## OCFL-S-016: Concurrent commits (every commit through the `vN` reservation and head compare-and-swap)

The runner reserves versions in `leases/<sha256 of the object directory>` of the work directory `filesquid-metadata` in the system temporary directory. That is the place the metadata commands of `fsquid` already use, so every `fsquid` writer of one object directory waits on one reservation. `a_held_version_reservation_refuses_the_commit` (this crate) and `a_held_reservation_refuses_ocfl_and_metadata_writers_alike` (`filesquid-cli`, with the built binary) hold a reservation there: `fsquid ocfl commit` and `fsquid set` are both refused, nothing is published, and the commit succeeds once the reservation is released.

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

No daemon and no listening socket: `fsquid_starts_no_listener_and_no_background_process` fails when a source file of `filesquid-cli` or of `src/cli/` names a network listener, a spawned thread or process, or an async runtime.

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

`cargo test -p filesquid-ocfl --locked --lib --test integration_cli_commands`:

```text
   Compiling filesquid-ocfl v0.1.0 (<repo>/apps/filesquid/crates/ocfl)
    Finished `test` profile [unoptimized] target(s) in 0.37s
     Running unittests src/lib.rs (<target>/debug/deps/filesquid_ocfl-a29b5086cfbbc27f)

running 52 tests
test change::delta::tests::a_change_back_to_older_content_writes_no_bytes ... ok
test change::delta::tests::an_unchanged_state_has_no_changes ... ok
test change::delta::tests::digests_compare_without_case ... ok
test change::delta::tests::several_paths_of_one_digest_pair_in_path_order ... ok
test change::index::tests::staging_what_the_base_holds_unstages_the_path ... ok
test change::index::tests::a_new_object_index_has_a_null_base ... ok
test change::index::tests::an_index_round_trips ... ok
test cli::args::tests::a_flag_is_never_taken_as_a_value ... ok
test cli::args::tests::positionals_and_flags_are_split ... ok
test cli::args::tests::unknown_and_repeated_flags_are_refused ... ok
test change::index::tests::unknown_keys_and_bad_digests_are_refused ... ok
test cli::change::tests::a_user_address_needs_a_user_name ... ok
test cli::change::tests::stage_takes_exactly_one_action ... ok
test cli::text::tests::control_characters_are_escaped_and_other_text_is_kept ... ok
test cli::text::tests::each_kind_of_change_has_its_line ... ok
test guard::tests::an_object_declared_at_the_storage_root_contains_everything_below ... ok
test guard::tests::only_proper_ancestors_make_content ... ok
test guard::tests::only_outermost_object_roots_are_discovered ... ok
test guard::tests::root_declaration_names_are_bounded ... ok
test inventory::paths::tests::conflicts_include_parents_that_sort_apart ... ok
test inventory::paths::tests::faults_are_classified ... ok
test logical_file::tests::dots_inside_a_name_are_allowed ... ok
test logical_file::tests::missing_git_is_ok ... ok
test storage::drive::tests::pending_futures_are_reported ... ok
test storage::drive::tests::ready_futures_return_their_output ... ok
test guard::tests::the_outermost_git_segment_is_recorded ... ok
test storage::fs::internal::tests::cleanup_never_removes_a_link ... ok
test storage::fs::internal::tests::cleanup_removes_the_file_it_created ... ok
test storage::fs::internal::tests::cleanup_never_removes_a_replacement ... ok
test storage::fs::internal::tests::create_new_checked_never_follows_a_link ... ok
test storage::fs::internal::tests::create_new_checked_never_reuses_an_existing_entry ... ok
test storage::fs::paths::tests::a_drive_segment_never_replaces_the_root ... ok
test storage::fs::internal::tests::create_new_checked_creates_a_regular_file ... ok
test storage::fs::paths::tests::missing_components_resolve_lexically ... ok
test storage::fs::paths::tests::windows_accepts_ordinary_names ... ok
test storage::fs::paths::tests::windows_rejects_device_names_and_trailing_dots ... ok
test storage::fs::paths::tests::windows_rejects_drive_prefixes_and_streams ... ok
test storage::fs::paths::tests::windows_rules_apply_only_on_windows ... ok
test storage::fs::tests::fresh_instances_on_one_root_never_share_a_sequence_number ... ok
test storage::whole::tests::a_change_and_change_back_during_a_read_is_not_mixed ... ok
test storage::whole::tests::a_missing_object_is_not_found ... ok
test storage::whole::tests::a_read_never_mixes_two_versions ... ok
test storage::whole::tests::a_stable_object_reads_in_one_pass ... ok
test storage::whole::tests::an_object_that_keeps_changing_is_reported ... ok
test storage::whole::tests::invalid_chunks_fail_even_for_empty_objects ... ok
test storage::fs::uploads::tests::a_part_racing_an_abort_never_brings_the_upload_back ... ok
test storage::whole::tests::opaque_entity_tags_are_accepted ... ok
test validate::warnings::tests::malformed_characters_and_escapes_are_not_uris ... ok
test validate::warnings::tests::uris_need_a_scheme_and_a_rest ... ok
test storage::fs::tests::concurrent_instances_on_one_root_never_repeat_a_suffix ... ok
test storage::fs::uploads::tests::an_abort_that_cannot_remove_its_directory_stops_and_stays_closed ... ok
test storage::whole::tests::large_buffers_are_written_through_multipart ... ok

test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

     Running tests/integration/cli_commands.rs (<target>/debug/deps/integration_cli_commands-32621d3f30410e25)

running 23 tests
test a_new_object_needs_an_identifier_and_an_existing_one_checks_it ... ok
test a_commit_with_nothing_staged_publishes_nothing ... ok
test checkout_into_an_ocfl_root_is_refused_before_anything_is_written ... ok
test a_directory_that_is_not_a_storage_root_is_refused ... ok
test cat_prints_the_bytes_of_a_logical_file ... ok
test checkout_writes_a_version_outside_the_object ... ok
test a_held_version_reservation_refuses_the_commit ... ok
test list_prints_the_digest_and_path_of_each_logical_file ... ok
test object_dirs_names_the_object_directory_a_command_edits ... ok
test diff_compares_two_versions ... ok
test control_characters_in_a_logical_path_are_escaped_when_printed ... ok
test log_lists_versions_newest_first_with_user_and_message ... ok
test one_file_can_be_staged_removed_renamed_and_the_staging_reset ... ok
test stage_and_commit_create_an_object_the_validator_accepts ... ok
test revert_publishes_one_new_version_and_keeps_the_earlier_ones ... ok
test the_command_table_matches_adr_036 ... ok
test usage_errors_are_reported_and_help_is_printed ... ok
test status_and_diff_show_the_staged_changes ... ok
test validate_reports_each_broken_rule_and_exits_1 ... ok
test warnings_are_printed_and_do_not_fail_validation ... ok
test reinstate_brings_a_path_of_an_earlier_version_back ... ok
test status_of_an_unchanged_object_says_nothing_is_staged ... ok
test validate_and_list_cover_every_object_of_a_storage_root ... ok

test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
```

`cargo test -p filesquid-cli --locked`:

```text
    Finished `test` profile [unoptimized] target(s) in 0.12s
     Running unittests src/lib.rs (<target>/debug/deps/filesquid_cli-e3d06cc862985b1d)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (<target>/debug/deps/fsquid-b7f0ff0e493dd171)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/features.rs (<target>/debug/deps/features-5237b95fb9353848)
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
52 steps (52 passed)
     Running tests/integration/binary.rs (<target>/debug/deps/integration_binary-515798b75fff9327)

running 3 tests
test an_unopenable_journal_refuses_the_command_and_changes_nothing ... ok
test filesquid_data_dir_selects_the_journal ... ok
test a_command_runs_while_another_connection_holds_the_journal_in_wal_mode ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests/integration/ocfl_binary.rs (<target>/debug/deps/integration_ocfl_binary-e077e79162b37c84)

running 6 tests
test the_binary_prints_its_version_without_a_journal ... ok
test an_invalid_object_fails_validation_and_is_journaled ... ok
test validate_without_its_module_names_both_grouped_forms ... ok
test stage_and_commit_are_journaled_with_opaque_ids_only ... ok
test the_binary_validates_a_fixture_storage_root ... ok
test a_held_reservation_refuses_ocfl_and_metadata_writers_alike ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests/unit/journal.rs (<target>/debug/deps/unit_journal-538cdd8ae8787c80)

running 11 tests
test a_failed_command_leaves_one_failed_entry ... ok
test a_journal_write_that_fails_after_a_commit_exits_non_zero_with_the_entry ... ok
test a_refused_command_leaves_one_failed_entry_with_its_error_code ... ok
test a_command_that_commits_leaves_one_redacted_entry ... ok
test a_successful_export_writes_a_file_and_is_journaled ... ok
test an_inventory_that_cannot_be_read_counts_as_unobserved ... ok
test an_unknown_command_leaves_one_failed_route_entry ... ok
test validate_without_its_module_leaves_one_failed_route_entry ... ok
test a_failed_command_whose_entry_cannot_be_written_keeps_its_own_code ... ok
test a_command_that_changes_nothing_leaves_no_entry ... ok
test a_registry_that_is_the_object_is_named_once ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running tests/unit/route.rs (<target>/debug/deps/unit_route-0eaa235f69cad59a)

running 17 tests
test bare_module_name_shows_module_help ... ok
test help_forms_resolve_to_help ... ok
test module_group_strips_the_module_name ... ok
test module_names_are_not_command_names ... ok
test ocfl_commands_run_at_top_level_and_in_their_group ... ok
test shared_command_names_are_qualifier_only ... ok
test fsquid_is_the_only_cli_binary_in_the_workspace ... ok
test the_ocfl_objects_a_command_names_are_read_for_the_journal ... ok
test unique_command_runs_at_top_level ... ok
test unknown_command_is_an_error ... ok
test usage_names_fsquid_and_both_forms ... ok
test validate_names_both_grouped_forms ... ok
test validate_with_module_runs ... ok
test validate_without_module_needs_the_module ... ok
test version_forms_resolve_to_the_version ... ok
test fsquid_starts_no_listener_and_no_background_process ... ok
test every_ocfl_command_of_adr_036_is_routed ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests filesquid_cli

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

`cargo test -p filesquid-ocfl --locked` (the whole crate; result lines, and the three new scenarios of `reusable_ocfl_engine_F-051.feature`):

```text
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
```

```text
     Running unittests src/lib.rs (<target>/debug/deps/filesquid_ocfl-a29b5086cfbbc27f)
test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
     Running tests/features.rs (<target>/debug/deps/features-0fda5bfd931ebb29)
169 scenarios (166 passed, 3 skipped)
806 steps (803 passed, 3 skipped)
     Running tests/integration/bound_files.rs (<target>/debug/deps/integration_bound_files-83f8ec6332dc35fe)
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
     Running tests/integration/change_model.rs (<target>/debug/deps/integration_change_model-0e2a1a08ffa290d7)
test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
     Running tests/integration/cli_commands.rs (<target>/debug/deps/integration_cli_commands-32621d3f30410e25)
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
     Running tests/integration/content_fixtures.rs (<target>/debug/deps/integration_content_fixtures-b1aa489c59f15ca6)
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.70s
     Running tests/integration/copy_guard_warnings.rs (<target>/debug/deps/integration_copy_guard_warnings-73ea41c238c797a1)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/integration/enumerate_state.rs (<target>/debug/deps/integration_enumerate_state-243d9759bafbedcc)
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
     Running tests/integration/fixture_conformance.rs (<target>/debug/deps/integration_fixture_conformance-fdbb1395f103d789)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
     Running tests/integration/fixture_inventories.rs (<target>/debug/deps/integration_fixture_inventories-ec41e5028684ca4e)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/integration/fixture_reads.rs (<target>/debug/deps/integration_fixture_reads-26bd40bfae5052f9)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
     Running tests/integration/fs_conformance.rs (<target>/debug/deps/integration_fs_conformance-4416d1d743090012)
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s
     Running tests/integration/hierarchy_guard.rs (<target>/debug/deps/integration_hierarchy_guard-691dc6d1f16ddb97)
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/integration/independent_recovery.rs (<target>/debug/deps/integration_independent_recovery-b4f515f2b74d5d18)
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.52s
     Running tests/integration/logical_file.rs (<target>/debug/deps/integration_logical_file-b77fa2248a0882e0)
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
     Running tests/integration/memory_conformance.rs (<target>/debug/deps/integration_memory_conformance-c32d59be96f06d6f)
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
     Running tests/integration/opaque_bytes.rs (<target>/debug/deps/integration_opaque_bytes-31d982e523243a8c)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.81s
     Running tests/integration/read_objects.rs (<target>/debug/deps/integration_read_objects-437f8324c86a7ff9)
test result: ok. 36 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
     Running tests/integration/stage_file.rs (<target>/debug/deps/integration_stage_file-4a8b366cdb3b4125)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.90s
     Running tests/integration/validate_objects.rs (<target>/debug/deps/integration_validate_objects-e0008e8c3a8c5982)
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
     Running tests/integration/version_inventory_repair.rs (<target>/debug/deps/integration_version_inventory_repair-d14d3da8052b0dc1)
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
     Running tests/integration/view_api.rs (<target>/debug/deps/integration_view_api-ff00e02283ddee09)
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
     Running tests/integration/write_order.rs (<target>/debug/deps/integration_write_order-9c03f87a22dd1fd6)
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
     Running tests/unit/digest.rs (<target>/debug/deps/unit_digest-ccf18bb68dddb00c)
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/unit/fixity.rs (<target>/debug/deps/unit_fixity-0dfb96abf96e35d6)
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/unit/git_guard.rs (<target>/debug/deps/unit_git_guard-423a378a59a0a8d1)
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
     Running tests/unit/inventory.rs (<target>/debug/deps/unit_inventory-2fc6b296b68db8a8)
test result: ok. 35 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
     Running tests/unit/lease.rs (<target>/debug/deps/unit_lease-cf225622dbc4cf68)
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/unit/namaste_sidecar.rs (<target>/debug/deps/unit_namaste_sidecar-79ff39c7cae1259d)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/unit/read_state.rs (<target>/debug/deps/unit_read_state-52a6781200456edc)
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/unit/source_scan.rs (<target>/debug/deps/unit_source_scan-3febc9f389f0e454)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/unit/storage_key.rs (<target>/debug/deps/unit_storage_key-7f55b55c6d5c4f7d)
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The three skipped scenarios are in `reusable_ocfl_engine_F-051.feature` (lines 42, 46 and 53: the hosted service crate, the file browser and the UI package). They are skipped on `main` too (166 scenarios, 163 passed, 3 skipped, before this task).

No coverage report: no coverage tool is approved in the ADRs, so none was run.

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
