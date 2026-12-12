# Task AN-1.0: Walkthrough

Global Task AN-1.0, "Archive layer crate, its SRS and plan, and feature files" ([implementation plan](../implementation-plan.md#task-an-1.0)), branch `feat/an-1.0-archive-crate`. The work passed about 3,000 changed lines, so it is delivered in two pull requests, as the run's instructions allow:

1. **This one:** the crate `filesquid-archive` with its eight empty modules, its SRS, the `archive` command group in `fsquid`, the isolation gate, the `AR-S-` prefix in the plan traceability check, and the feature file of the crate skeleton.
2. **The second** (branch `feat/an-1.0-plan-and-features`, after this one merges): the module rows `AR-1.1` to `AR-1.36` of the archive plan, the rows `IO-N.1` to `IO-N.3` of the `ocfl` plan, the ten remaining feature files, and the tick of the task's boxes.

Nothing of the archive node is built. The crate's modules are empty, and `fsquid deposit` and `fsquid sync` answer that they are not built yet.

TDD-ENFORCE: applied to the code and the gate (failing runs below). Not applicable to the SRS, the plan and the ADR note (documentation).

## SRS-F-068: Archive node and sovereign deployments

Crate rows delivered and tested here: AR-S-001 Crate and modules; AR-S-002 Who links it; AR-S-006 Commands; and, as far as an empty crate can meet them, AR-S-003 Engine boundary, AR-S-004 Dependencies and AR-S-005 Process model ([archive SRS](../../apps/filesquid/crates/archive/resources/srs.md)). The SRS also states, as requirements only, the rows that come from [SRS-F-069](../srs.md#srs-f-069-deposit-by-raw-folder-with-a-verified-receipt) to [SRS-F-073](../srs.md#srs-f-073-file-syncing-through-an-archive-deployment).

| Requirement | What was added | Test |
|---|---|---|
| AR-S-001 Crate and modules | `apps/filesquid/crates/archive`: `lib.rs` and the modules `deposit`, `holdings`, `replicate`, `audit`, `restore`, `sync`, `crypto`, `hooks`, each documented and empty; `#![deny(missing_docs)]`, `#![forbid(unsafe_code)]` | `tests/unit/modules.rs`; scenario "The crate holds exactly the eight modules of ADR 043" |
| AR-S-002 Who links it | `filesquid-cli` depends on the crate, optional, in its Linux and macOS target table, behind its default feature `archive`; a `wasm` build of the crate is a compile error; `scripts/verify_archive_isolation.sh` is step 5b of the hook | `scripts/lib/test_archive_isolation.py` (15 tests, one per forbidden edge); `crates/cli/tests/unit/archive.rs`; scenarios tagged `@AR-S-002` |
| AR-S-003 Engine boundary (dependency part) | the crate's only FileSquid dependency is `filesquid-ocfl` | `tests/unit/isolation.rs` |
| AR-S-004 Dependencies (skeleton part) | no OpenSSL, network, database or Automerge crate; no binary | `tests/unit/isolation.rs`, each rule also run on a synthetic manifest that breaks it |
| AR-S-005 Process model (source scan) | no listening-socket API in the source | `tests/unit/isolation.rs` |
| AR-S-006 Commands | group `archive` with `deposit` and `sync`, routed by `filesquid-cli` at the top level and in the group; an unbuilt command exits 2 and is journaled as `cli.archive.<command>` | `tests/unit/commands.rs`; `crates/cli/tests/unit/archive.rs`; `crates/cli/tests/features/archive_commands_F-068.feature` |

Plan traceability: `scripts/docs/check_plan_traceability.py` now reads `AR-S-` rows like every other module prefix (`scripts/docs/test_plan_traceability.py`). Until the second pull request adds the module rows, each of the 63 SRS rows is cited by its global task in the implementation plan.

## Decisions taken without the owner

The owner was not available during this run. Each decision is recorded in the document that owns it and stands until the owner decides otherwise.

1. **Owner instruction for this run:** the dependency of Task AN-1.0 on Task FS-3.9 is lifted, so the archive phases do not wait for the MVP gate. The plan's dependency text is unchanged apart from a dated note.
2. **`AGGREGATES.csv` and `IDENTIFIERS.csv` against U-90** (pull request 201, comment 4894643653). Taken: the two files are control files of the inbox layout, read only at the top level of a deposit, and a stated exception to U-90 (archive SRS, D-1, AR-S-027). Not taken: remove the allowance.
3. **The archive layer's module status in ADR 036** (comment 4894643673). Taken: it is the command group `archive`; `deposit` and `sync` are also top-level short forms; journal operation `cli.archive.<command>` (dated note in ADR 036; D-2, AR-S-006). Not taken: put the two commands outside the grammar and rename the crate's modules.
4. **The archive node against F-056 and `AGENTS.md` section 16** (comment 4894643799). Taken: archive operations are declared in the API contract and called in process by `fsquid`; the node serves no transport (D-3, AR-S-007). Not taken: amend F-056, SRS-F-056 and `AGENTS.md` section 16 with an exception.
5. **"At least three geographies" in `AGENTS.md` section 13 against C-088** (comment 4894643808). Taken: the sentence stays as the principle of the hosted backup product and does not bind an archive deployment (D-4, AR-S-012). Not taken: reword `AGENTS.md` section 13.
6. **How the feature is enabled.** `archive` is a default feature of `filesquid-cli`, and the dependency it turns on exists only in the Linux and macOS target table, so only those builds link the crate and the ordinary hook run tests the wiring. Not taken: a feature that is off by default and passed by release builds, which the hook would not exercise without changing `scripts/verify_tests.sh`.
7. **The gate reads manifests, not `cargo tree`.** It needs no build, no network and no registry cache, and it treats optional, build and dev dependencies as edges. It is stricter than the task's wording: only `filesquid-cli` may depend on the crate.
8. **Row prefix `AR-`.** The implementation plan already has global tasks `Task AR-1.1` to `Task AR-1.5` (the Arkrim distribution). The archive plan uses `AR-1.<n>` as instructed, says so in its introduction, and names branches `feat/ar-1.<n>-archive-<slug>`. The orchestrator may want another prefix before rows are dispatched.

Where the documents differ, the SRS follows the ADRs and lists the differences in its section "Differences between the documents".

## Archive tools in this lane's container

Reported because the environment's setup script is unproven. All were found. Two things to note: the ZFS userland is installed but its kernel module cannot be loaded here, so no pool can be made in this lane; `step` and `step-ca` are development builds without a release number.

```text
$ /opt/openssl-3.5/bin/openssl version
OpenSSL 3.5.10 1 Dec 2026 (Library: OpenSSL 3.5.10 1 Dec 2026)
$ openssl version
OpenSSL 3.0.13 30 Jan 2024 (Library: OpenSSL 3.0.13 30 Jan 2024)
$ ssh -V
OpenSSH_10.6p2, OpenSSL 3.0.13 30 Jan 2024
$ sshd -V
OpenSSH_10.6p2, OpenSSL 3.0.13 30 Jan 2024
$ rsync --version
rsync  version 3.2.8  protocol version 31
Copyright (C) 1996-2026 by Andrew Tridgell, Wayne Davison, and others.
$ age --version
v1.4.0
$ wg --version
wireguard-tools v1.0.20210914 - https://git.zx2c4.com/wireguard-tools/
$ wireguard-go --version
wireguard-go v0.0.20230223
Userspace WireGuard daemon for linux-amd64.
$ rosenpass --version
rosenpass 0.2.3
$ zfs version
The ZFS modules cannot be auto-loaded.
Try running 'modprobe zfs' as root to manually load them.
$ step-ca version
Smallstep CA/0000000-dev (linux/amd64)
Release Date: 2026-12-12 17:31 UTC
$ step version
Smallstep CLI/0000000-dev (linux/amd64)
Release Date: 2026-12-12 17:31 UTC
$ clamscan --version
ClamAV 1.5.5
$ sf -version
siegfried 1.11.9
/root/.local/share/siegfried/default.sig (2026-09-27T12:04:02+10:00)
$ chronyd --version
chronyd (chrony) version 4.5 (+CMDMON +NTP +REFCLOCK +RTC +PRIVDROP +SCFILTER +SIGND +ASYNCDNS +NTS +SECHASH +IPV6 -DEBUG)
$ ssh -Q kex | grep mlkem
mlkem768nistp256-sha256
mlkem768x25519-sha256
$ ssh-keygen (no version flag; part of the OpenSSH above)
/usr/local/bin/ssh
/usr/local/bin/ssh-keygen
/usr/local/sbin/sshd
$ dpkg-query -W zfsutils-linux
zfsutils-linux	2.2.2-0ubuntu9.5
$ /opt/openssl-3.5/bin/openssl list -signature-algorithms | grep -ciE "ml-dsa-65|slh-dsa-sha2-192s|ed25519"
5
```

## Test runs

Commands ran from `apps/filesquid/` unless a `cd` or a `scripts/` path shows otherwise, with `CARGO_TARGET_DIR` set to a shared target and `TMPDIR=/dev/shm/an-1.0`. Lines that only say `Compiling` or `Checking` are left out; nothing else is.

### Failing first

The gate and the traceability tests before the check and the prefix existed:

```text
$ python3 scripts/lib/test_archive_isolation.py
Traceback (most recent call last):
  File "/home/user/filesquid/scripts/lib/test_archive_isolation.py", line 24, in <module>
    import archive_isolation  # noqa: E402
    ^^^^^^^^^^^^^^^^^^^^^^^^
ModuleNotFoundError: No module named 'archive_isolation'
$ python3 -m unittest discover -s scripts/docs -p test_plan_traceability.py
ERROR: test_module_rows_are_checked (test_plan_traceability.ArchivePrefix.test_module_rows_are_checked)
AttributeError: module 'check_plan_traceability' has no attribute 'module_row_problems'
FAIL: test_a_range_expands (test_plan_traceability.ArchivePrefix.test_a_range_expands)
FAIL: test_ids_are_read_from_text (test_plan_traceability.ArchivePrefix.test_ids_are_read_from_text)
Ran 3 tests in 0.002s
FAILED (failures=2, errors=1)
```

The crate's tests before `src/lib.rs` existed:

```text
$ cargo test -p filesquid-archive --test unit_modules
   Compiling tokio v1.53.3
   Compiling filesquid-archive v0.1.0 (/home/user/filesquid/apps/filesquid/crates/archive)
error: couldn't find file `crates/archive/src/lib.rs`

error: could not compile `filesquid-archive` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
```

The `fsquid` wiring tests before the feature and the dependency existed:

```text
$ cargo test -p filesquid-cli --test unit_archive
test the_archive_feature_gates_the_dependency_and_is_on_by_default ... FAILED
test the_archive_layer_is_an_optional_dependency_of_native_targets_only ... FAILED
thread 'the_archive_feature_gates_the_dependency_and_is_on_by_default' (15115) panicked at crates/cli/tests/unit/archive.rs:35:5:
thread 'the_archive_layer_is_an_optional_dependency_of_native_targets_only' (15116) panicked at crates/cli/tests/unit/archive.rs:21:34:
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
error: test failed, to rerun pass `-p filesquid-cli --test unit_archive`
```

### Format and lint

```text
$ cargo fmt --all --check
[exit 0]
$ cargo clippy -p filesquid-archive -p filesquid-cli --all-targets --locked -- -D warnings
    Finished `dev` profile [unoptimized] target(s) in 0.55s
[exit 0]
```

### The gate and the traceability check

```text
$ python3 scripts/lib/test_archive_isolation.py
...............
----------------------------------------------------------------------
Ran 15 tests in 0.019s

OK
[exit 0]
$ python3 scripts/lib/archive_isolation.py
OK: only native fsquid builds link filesquid-archive
[exit 0]
$ python3 -m unittest discover -s scripts/docs -p test_plan_traceability.py
...
----------------------------------------------------------------------
Ran 3 tests in 0.001s

OK
[exit 0]
$ python3 scripts/docs/check_plan_traceability.py
OK: every requirement is accounted for in a plan task
[exit 0]
```

### `filesquid-archive`

Five scenarios are skipped at their first unbound step, because the behaviour is not built: AR-S-003 writes through the engine, AR-S-004 OpenSSL linkage, AR-S-005 refusal to run as root, and the two scenarios of AR-S-007 on the API contract.

```text
$ cargo test -p filesquid-archive --locked
    Finished `test` profile [unoptimized] target(s) in 1.73s
     Running unittests src/lib.rs (/root/.cargo-target-shared/debug/deps/filesquid_archive-8e9640b9d39888af)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/features.rs (/root/.cargo-target-shared/debug/deps/features-3059facf8b4f6093)
Feature: The archive layer crate and its place in the build
  Scenario: The crate holds exactly the eight modules of ADR 043
   ✔  When I list the public modules of the archive layer crate
   ✔  Then they should be "deposit, holdings, replicate, audit, restore, sync, crypto, hooks"
   ✔  And every module should start with its documentation
  Scenario: Only the fsquid crate depends on the archive layer, for Linux and macOS only
   ✔  When I read the manifests of the workspace
   ✔  Then only "filesquid-cli" should name "filesquid-archive" as a dependency
   ✔  And that dependency should sit in the target table for Linux and macOS
   ✔  And it should be optional behind the feature "archive"
  Scenario Outline: A forbidden edge onto the archive layer fails the pre-commit check
   ✔  Given a workspace in which "filesquid-ocfl" depends on the archive layer as a normal dependency
   ✔  When the archive isolation check runs
   ✔  Then it should fail and name "filesquid-ocfl"
  Scenario Outline: A forbidden edge onto the archive layer fails the pre-commit check
   ✔  Given a workspace in which "filesquid-api" depends on the archive layer as a build dependency
   ✔  When the archive isolation check runs
   ✔  Then it should fail and name "filesquid-api"
  Scenario Outline: A forbidden edge onto the archive layer fails the pre-commit check
   ✔  Given a workspace in which "filesquid-server" depends on the archive layer as an optional dependency
   ✔  When the archive isolation check runs
   ✔  Then it should fail and name "filesquid-server"
  Scenario Outline: A forbidden edge onto the archive layer fails the pre-commit check
   ✔  Given a workspace in which "filesquid-desktop" depends on the archive layer as a dev dependency
   ✔  When the archive isolation check runs
   ✔  Then it should fail and name "filesquid-desktop"
  Scenario Outline: A forbidden edge onto the archive layer fails the pre-commit check
   ✔  Given a workspace in which "filesquid-cli" depends on the archive layer as a dependency on every target
   ✔  When the archive isolation check runs
   ✔  Then it should fail and name "filesquid-cli"
  Scenario: A wasm build of the archive layer is refused by the compiler
   ✔  When I read the crate root
   ✔  Then it should refuse to compile for a wasm target
  Scenario: The engine is the only FileSquid crate the archive layer uses
   ✔  When I read the archive layer's manifest
   ✔  Then its only FileSquid dependency should be "filesquid-ocfl"
  Scenario: The archive layer writes to a library only through the engine
   ?  Given a library on a node
      Step skipped: tests/features/archive_crate_F-068.feature:60:5
  Scenario: The skeleton links no cryptography, network or database crate
   ✔  When I read the archive layer's manifest
   ✔  Then it should name no forbidden dependency
   ✔  And it should declare no binary
  Scenario: OpenSSL is linked only by native archive node builds
   ?  Given an fsquid build without the archive node cryptography feature
      Step skipped: tests/features/archive_crate_F-068.feature:75:5
  Scenario: The archive layer names no listening socket
   ✔  When I scan the archive layer's source
   ✔  Then no listening-socket API should be named
  Scenario: An archive command refuses to run as root
   ?  Given an archive command started as root
      Step skipped: tests/features/archive_crate_F-068.feature:88:5
  Scenario: The archive commands run in their group and at the top level
   ✔  Then the archive command group should be "archive" with the commands "deposit, sync"
   ✔  And the group name should not be a command name
   ✔  And the help should name both forms of each command
  Scenario Outline: A command that is not built yet fails and says so
   ✔  When I run the archive command "deposit"
   ✔  Then it should fail with a message that says it is not built
  Scenario Outline: A command that is not built yet fails and says so
   ✔  When I run the archive command "sync"
   ✔  Then it should fail with a message that says it is not built
  Scenario: An unknown archive command is refused without repeating the input
   ✔  When I run the archive command "replicate-now"
   ✔  Then it should fail as an unknown archive command
   ✔  And the message should not repeat "replicate-now"
  Scenario: Every archive command has an operation in the API contract
   ?  When I compare the archive commands with the archive operation group of the API contract
      Step skipped: tests/features/archive_crate_F-068.feature:121:5
  Scenario: An identity without the role is refused before anything is touched
   ?  Given a register identity whose role does not allow the operation
      Step skipped: tests/features/archive_crate_F-068.feature:128:5
[Summary]
1 feature
20 scenarios (15 passed, 5 skipped)
46 steps (41 passed, 5 skipped)
archive features: 41 steps passed, 5 skipped (not built yet)
     Running tests/unit/commands.rs (/root/.cargo-target-shared/debug/deps/unit_commands-fa9b028a8bb69799)

running 7 tests
test a_command_that_is_not_built_fails_and_says_so ... ok
test an_unknown_archive_command_is_an_error_that_repeats_no_input ... ok
test no_arguments_and_help_print_usage_and_succeed ... ok
test the_group_is_archive_with_deposit_and_sync ... ok
test usage_makes_no_claim_the_vision_forbids ... ok
test the_group_name_is_not_a_command ... ok
test usage_names_both_forms_of_each_command ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/isolation.rs (/root/.cargo-target-shared/debug/deps/unit_isolation-abf4aaf0faa24f4e)

running 7 tests
test a_listening_socket_is_reported ... ok
test a_dependent_other_than_the_cli_is_reported ... ok
test dev_dependencies_are_not_library_dependencies ... ok
test the_crate_refuses_a_wasm_build ... ok
test the_manifest_keeps_the_dependency_rules ... ok
test the_source_opens_no_socket ... ok
test a_forbidden_dependency_is_reported ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/modules.rs (/root/.cargo-target-shared/debug/deps/unit_modules-871c3990149a2011)

running 5 tests
test every_module_is_public_and_reachable ... ok
test every_module_file_starts_with_module_documentation ... ok
test the_crate_names_its_eight_modules ... ok
test missing_documentation_and_unsafe_code_are_compile_errors ... ok
test the_crate_declares_no_module_beyond_the_eight ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/traceability.rs (/root/.cargo-target-shared/debug/deps/unit_traceability-8088140ae052160a)

running 3 tests
test every_feature_file_names_its_requirements ... ok
test every_scenario_is_tagged_with_a_row_of_the_srs ... ok
test an_untagged_scenario_and_an_unknown_tag_are_found ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests filesquid_archive

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[exit 0]
```

### `filesquid-cli`

```text
$ cargo test -p filesquid-cli --locked
    Finished `test` profile [unoptimized] target(s) in 0.14s
     Running unittests src/lib.rs (/root/.cargo-target-shared/debug/deps/filesquid_cli-c37afa3e1d0cbab4)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (/root/.cargo-target-shared/debug/deps/fsquid-03ba0fdfbc3379b7)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/features.rs (/root/.cargo-target-shared/debug/deps/features-6f101806b82efa65)
Feature: The archive layer's commands in fsquid
  Scenario Outline: deposit and sync run at the top level and in the archive group
archive: commands of the archive layer (ADR 043). Native Linux and macOS builds only.

  fsquid deposit   (or: fsquid archive deposit)
      Send one folder to an archive node as a deposit and verify the node's
      signed receipt. Not built yet.
  fsquid sync      (or: fsquid archive sync)
      Sync a working set through an archive deployment with rsync inside
      OpenSSH. Not built yet. Sync is not a backup: a file is safe only once
      it is in a deposit with a committed receipt.

Node health will be checked with `fsquid ocfl doctor`, which is not built yet.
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
   ✔  When I run fsquid with "deposit"
   ✔  Then the archive module should handle it
  Scenario Outline: deposit and sync run at the top level and in the archive group
   ✔  When I run fsquid with "sync"
   ✔  Then the archive module should handle it
  Scenario Outline: deposit and sync run at the top level and in the archive group
   ✔  When I run fsquid with "archive deposit"
   ✔  Then the archive module should handle it
  Scenario Outline: deposit and sync run at the top level and in the archive group
   ✔  When I run fsquid with "archive sync"
   ✔  Then the archive module should handle it
  Scenario: The archive group alone prints its help
   ✔  When I run fsquid with "archive help"
   ✔  Then the archive module should handle it
   ✔  And the command should succeed
  Scenario Outline: A command that is not built yet is refused
   ✔  When I run fsquid with "deposit"
   ✔  Then fsquid should refuse and suggest "not built yet"
  Scenario Outline: A command that is not built yet is refused
   ✔  When I run fsquid with "sync"
   ✔  Then fsquid should refuse and suggest "not built yet"
  Scenario: A command that is not built yet is journaled as a failed archive command
   ✔  Given a fresh FileSquid data directory
   ✔  When I run the fsquid binary with "deposit"
   ✔  Then the journal should hold one "cli.archive.deposit" entry that "failed"
Feature: Every fsquid command that changes something or fails is journaled
  Scenario: A command that commits is journaled once with opaque IDs only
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
3 features
21 scenarios (21 passed)
60 steps (60 passed)
     Running tests/integration/binary.rs (/root/.cargo-target-shared/debug/deps/integration_binary-b00bc6f6cae0c0fa)

running 3 tests
test an_unopenable_journal_refuses_the_command_and_changes_nothing ... ok
test filesquid_data_dir_selects_the_journal ... ok
test a_command_runs_while_another_connection_holds_the_journal_in_wal_mode ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests/unit/archive.rs (/root/.cargo-target-shared/debug/deps/unit_archive-779c2646db07ff99)

running 8 tests
test routed::a_command_that_is_not_built_fails ... ok
test routed::deposit_and_sync_run_at_the_top_level ... ok
test routed::archive_commands_name_no_object_and_write_no_file ... ok
test routed::deposit_and_sync_run_in_the_archive_group ... ok
test routed::archive_is_a_module_group ... ok
test routed::the_bare_group_prints_its_help ... ok
test the_archive_feature_gates_the_dependency_and_is_on_by_default ... ok
test the_archive_layer_is_an_optional_dependency_of_native_targets_only ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/journal.rs (/root/.cargo-target-shared/debug/deps/unit_journal-efaa305c9155b29f)

running 11 tests
test a_failed_command_whose_entry_cannot_be_written_keeps_its_own_code ... ok
test a_command_that_commits_leaves_one_redacted_entry ... ok
test a_refused_command_leaves_one_failed_entry_with_its_error_code ... ok
test a_registry_that_is_the_object_is_named_once ... ok
test a_command_that_changes_nothing_leaves_no_entry ... ok
test an_inventory_that_cannot_be_read_counts_as_unobserved ... ok
test an_unknown_command_leaves_one_failed_route_entry ... ok
test validate_without_its_module_leaves_one_failed_route_entry ... ok
test a_failed_command_leaves_one_failed_entry ... ok
test a_journal_write_that_fails_after_a_commit_exits_non_zero_with_the_entry ... ok
test a_successful_export_writes_a_file_and_is_journaled ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests/unit/route.rs (/root/.cargo-target-shared/debug/deps/unit_route-683370311306bfb7)

running 11 tests
test bare_module_name_shows_module_help ... ok
test module_group_strips_the_module_name ... ok
test module_names_are_not_command_names ... ok
test help_forms_resolve_to_help ... ok
test shared_command_names_are_qualifier_only ... ok
test unique_command_runs_at_top_level ... ok
test unknown_command_is_an_error ... ok
test validate_with_module_runs ... ok
test usage_names_fsquid_and_both_forms ... ok
test validate_without_module_needs_the_module ... ok
test fsquid_is_the_only_cli_binary_in_the_workspace ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests filesquid_cli

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[exit 0]
```

### A `wasm` build is refused

```text
$ cargo check -q -p filesquid-archive --target wasm32-unknown-unknown
error: filesquid-archive is native only: no wasm32 build may link the archive layer (ADR 043, AR-S-002)
  --> crates/archive/src/lib.rs:41:1
   |
41 | / compile_error!(
42 | |     "filesquid-archive is native only: no wasm32 build may link the archive layer (ADR 043, AR-S-002)"
43 | | );
   | |_^

error: could not compile `filesquid-archive` (lib) due to 1 previous error
[exit 101]
```

### The commands in `fsquid`

```text
$ cargo run -q -p filesquid-cli --locked -- archive help
archive: commands of the archive layer (ADR 043). Native Linux and macOS builds only.

  fsquid deposit   (or: fsquid archive deposit)
      Send one folder to an archive node as a deposit and verify the node's
      signed receipt. Not built yet.
  fsquid sync      (or: fsquid archive sync)
      Sync a working set through an archive deployment with rsync inside
      OpenSSH. Not built yet. Sync is not a backup: a file is safe only once
      it is in a deposit with a committed receipt.

Node health will be checked with `fsquid ocfl doctor`, which is not built yet.
[exit 0]
$ cargo run -q -p filesquid-cli --locked -- deposit
`fsquid deposit` is not built yet. Run `fsquid archive help` for what is planned.
[exit 2]
```

## Second pull request: plan rows and the remaining feature files

Branch `feat/an-1.0-plan-and-features`. It adds:

- the module rows `AR-1.1` to `AR-1.36` of the [archive plan](../../apps/filesquid/crates/archive/resources/plan.md), grouped under global Tasks AN-1.2 to AN-1.9, each with a description, dependencies, related requirements, related tests, proposed hours and an agent prompt. Every **Estimated Time** is proposed, not confirmed by the owner. No Release 0.3.0 row is written;
- the rows `IO-N.1` to `IO-N.3` of global Task AN-1.1 in the [`ocfl` plan](../../apps/filesquid/crates/ocfl/resources/plan.md);
- ten more feature files (155 scenarios with the first, as the harness counts them, outline rows included), each tagged with its `AR-S-` rows. `tests/unit/traceability.rs` now also fails when an SRS row has neither a scenario nor an entry in its `LATER` list (the 19 rows whose feature files are written with the archive network and the `sync` specification);
- the dispatch lines of Tasks AN-1.1 to AN-1.9 in the implementation plan, and the ticks of Task AN-1.0 and of row AR-1.0.

No code of the crate changed. The harness passes 44 steps (the 41 above and the three of the scenario "The archive help makes no forbidden claim", AR-S-063); every other scenario is skipped at its first unbound step, because the behaviour is not built.

```text
$ cargo test -p filesquid-archive --locked
    Finished `test` profile [unoptimized] target(s) in 1.38s
     Running unittests src/lib.rs (/root/.cargo-target-shared/debug/deps/filesquid_archive-8e9640b9d39888af)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/features.rs (/root/.cargo-target-shared/debug/deps/features-3059facf8b4f6093)
Feature: The archive layer crate and its place in the build
  Scenario: The crate holds exactly the eight modules of ADR 043
   ✔  When I list the public modules of the archive layer crate
   ✔  Then they should be "deposit, holdings, replicate, audit, restore, sync, crypto, hooks"
   ✔  And every module should start with its documentation
  Scenario: Only the fsquid crate depends on the archive layer, for Linux and macOS only
   ✔  When I read the manifests of the workspace
   ✔  Then only "filesquid-cli" should name "filesquid-archive" as a dependency
   ✔  And that dependency should sit in the target table for Linux and macOS
   ✔  And it should be optional behind the feature "archive"
  Scenario Outline: A forbidden edge onto the archive layer fails the pre-commit check
   ✔  Given a workspace in which "filesquid-ocfl" depends on the archive layer as a normal dependency
   ✔  When the archive isolation check runs
   ✔  Then it should fail and name "filesquid-ocfl"
  Scenario Outline: A forbidden edge onto the archive layer fails the pre-commit check
   ✔  Given a workspace in which "filesquid-api" depends on the archive layer as a build dependency
   ✔  When the archive isolation check runs
   ✔  Then it should fail and name "filesquid-api"
  Scenario Outline: A forbidden edge onto the archive layer fails the pre-commit check
   ✔  Given a workspace in which "filesquid-server" depends on the archive layer as an optional dependency
   ✔  When the archive isolation check runs
   ✔  Then it should fail and name "filesquid-server"
  Scenario Outline: A forbidden edge onto the archive layer fails the pre-commit check
   ✔  Given a workspace in which "filesquid-desktop" depends on the archive layer as a dev dependency
   ✔  When the archive isolation check runs
   ✔  Then it should fail and name "filesquid-desktop"
  Scenario Outline: A forbidden edge onto the archive layer fails the pre-commit check
   ✔  Given a workspace in which "filesquid-cli" depends on the archive layer as a dependency on every target
   ✔  When the archive isolation check runs
   ✔  Then it should fail and name "filesquid-cli"
  Scenario: A wasm build of the archive layer is refused by the compiler
   ✔  When I read the crate root
   ✔  Then it should refuse to compile for a wasm target
  Scenario: The engine is the only FileSquid crate the archive layer uses
   ✔  When I read the archive layer's manifest
   ✔  Then its only FileSquid dependency should be "filesquid-ocfl"
  Scenario: The archive layer writes to a library only through the engine
   ?  Given a library on a node
      Step skipped: tests/features/archive_crate_F-068.feature:60:5
  Scenario: The skeleton links no cryptography, network or database crate
   ✔  When I read the archive layer's manifest
   ✔  Then it should name no forbidden dependency
   ✔  And it should declare no binary
  Scenario: OpenSSL is linked only by native archive node builds
   ?  Given an fsquid build without the archive node cryptography feature
      Step skipped: tests/features/archive_crate_F-068.feature:75:5
  Scenario: The archive layer names no listening socket
   ✔  When I scan the archive layer's source
   ✔  Then no listening-socket API should be named
  Scenario: An archive command refuses to run as root
   ?  Given an archive command started as root
      Step skipped: tests/features/archive_crate_F-068.feature:88:5
  Scenario: The archive commands run in their group and at the top level
   ✔  Then the archive command group should be "archive" with the commands "deposit, sync"
   ✔  And the group name should not be a command name
   ✔  And the help should name both forms of each command
  Scenario Outline: A command that is not built yet fails and says so
   ✔  When I run the archive command "deposit"
   ✔  Then it should fail with a message that says it is not built
  Scenario Outline: A command that is not built yet fails and says so
   ✔  When I run the archive command "sync"
   ✔  Then it should fail with a message that says it is not built
  Scenario: An unknown archive command is refused without repeating the input
   ✔  When I run the archive command "replicate-now"
   ✔  Then it should fail as an unknown archive command
   ✔  And the message should not repeat "replicate-now"
  Scenario: Every archive command has an operation in the API contract
   ?  When I compare the archive commands with the archive operation group of the API contract
      Step skipped: tests/features/archive_crate_F-068.feature:121:5
  Scenario: An identity without the role is refused before anything is touched
   ?  Given a register identity whose role does not allow the operation
      Step skipped: tests/features/archive_crate_F-068.feature:128:5
Feature: Deployment settings and the node health report
  Scenario: Algorithms are named in configuration
   ?  Given a node configuration that names the suite "fsq-arch-2026a" and the key exchange "mlkem768x25519-sha256"
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:17:5
  Scenario Outline: A configuration the node cannot trust is refused
   ?  Given a node configuration that holds an unknown key
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:24:5
  Scenario Outline: A configuration the node cannot trust is refused
   ?  Given a node configuration that names an unknown suite
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:24:5
  Scenario Outline: A configuration the node cannot trust is refused
   ?  Given a node configuration that is writable by a service account
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:24:5
  Scenario Outline: Any node count is accepted
   ?  Given a deployment of 1 nodes with no offline copy
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:37:5
  Scenario Outline: Any node count is accepted
   ?  Given a deployment of 2 nodes with no offline copy
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:37:5
  Scenario Outline: Any node count is accepted
   ?  Given a deployment of 3 nodes with an offline copy
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:37:5
  Scenario Outline: Any node count is accepted
   ?  Given a deployment of 5 nodes with no offline copy
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:37:5
  Scenario Outline: The report states what the deployment lacks
   ?  Given a deployment with one node
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:51:5
  Scenario Outline: The report states what the deployment lacks
   ?  Given a deployment with two nodes
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:51:5
  Scenario Outline: The report states what the deployment lacks
   ?  Given a deployment with no offline copy
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:51:5
  Scenario Outline: The report states what the deployment lacks
   ?  Given a deployment with only VPS nodes and no offline copy
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:51:5
  Scenario: The reference deployment prints none of the lines
   ?  Given three full-profile nodes in three jurisdictions with three operators and an offline copy
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:65:5
  Scenario: Doctor passes on a node that is fit to run
   ?  Given a node with OpenSSL 3.5, OpenSSH 10, rsync 3.2 and age 1.3 or later and a synchronised clock
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:72:5
  Scenario Outline: Services refuse to start when a required check fails
   ?  Given a node on which OpenSSL is older than 3.5
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:80:5
  Scenario Outline: Services refuse to start when a required check fails
   ?  Given a node on which OpenSSH does not offer the configured key exchange
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:80:5
  Scenario Outline: Services refuse to start when a required check fails
   ?  Given a node on which the clock is not synchronised
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:80:5
  Scenario Outline: Services refuse to start when a required check fails
   ?  Given a node on which a known-answer test of the active suite fails
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:80:5
  Scenario: An OpenSSL release that is out of support is reported
   ?  Given a node whose OpenSSL release is past its end of support
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:95:5
  Scenario: A node without snapshots still works and says what is missing
   ?  Given a VPS-profile node on a filesystem without snapshots
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:102:5
  Scenario: Doctor fails when an account could delete from a storage root
   ?  Given a node on which a service account can delete from a storage root
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:110:5
  Scenario: A failed copy is moved to quarantine and never deleted
   ?  Given an object that fails validation
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:117:5
  Scenario: The report says what the operator can read
   ?  When doctor runs on a node
      Step skipped: tests/features/deployment_and_doctor_F-068.feature:124:5
Feature: The node deployment kit and what the tool says about itself
  Scenario: A single evaluation node is built from the kit alone
   ?  Given a fresh Linux machine and the kit's single-node settings
      Step skipped: tests/features/deployment_kit_and_claims_F-068.feature:13:5
  Scenario Outline: The kit ships recommended settings for three cases
   ?  When I list the kit's recommended settings
      Step skipped: tests/features/deployment_kit_and_claims_F-068.feature:21:5
  Scenario Outline: The kit ships recommended settings for three cases
   ?  When I list the kit's recommended settings
      Step skipped: tests/features/deployment_kit_and_claims_F-068.feature:21:5
  Scenario Outline: The kit ships recommended settings for three cases
   ?  When I list the kit's recommended settings
      Step skipped: tests/features/deployment_kit_and_claims_F-068.feature:21:5
  Scenario: The archive help makes no forbidden claim
   ✔  When I read the archive command help
   ✔  Then it should not say "the only", "the first", "certified" or "sovereign software"
   ✔  And it should say what is not built yet
  Scenario: A forbidden claim in shipped text fails the scan
   ?  Given shipped text that says the software is "the first" of its kind
      Step skipped: tests/features/deployment_kit_and_claims_F-068.feature:40:5
Feature: Taking a deposit in
  Scenario: A folder with a note, a signed hash list and a COMPLETE marker is one deposit
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario: Intake waits for the COMPLETE marker
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: A source is confined to its own inbox
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: A source is confined to its own inbox
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: A source is confined to its own inbox
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: A source is confined to its own inbox
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario: A source supplies its own hierarchy and identifiers
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: A faulty control file refuses the whole deposit
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: A faulty control file refuses the whole deposit
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: A faulty control file refuses the whole deposit
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: A faulty control file refuses the whole deposit
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: A faulty control file refuses the whole deposit
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: A faulty control file refuses the whole deposit
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario: A deposit passes every check in order before it touches a library
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: Any failed check refuses the whole deposit
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: Any failed check refuses the whole deposit
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: Any failed check refuses the whole deposit
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: Any failed check refuses the whole deposit
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: Any failed check refuses the whole deposit
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: Any failed check refuses the whole deposit
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario: The sessions that delivered a deposit are recorded
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario: A deposit with no session evidence is refused
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario: The results of the hooks are part of the evidence
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: A hook that cannot give a result fails the check
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: A hook that cannot give a result fails the check
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario Outline: A hook that cannot give a result fails the check
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario: The same path with different bytes becomes the next version
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario: Identical bytes commit nothing and are still receipted
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario: A deposit that omits a file deletes nothing
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
  Scenario: A deposit beyond a configured limit is refused whole
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_intake_F-069.feature:16:5
Feature: The receipt and the record of a deposit
  Scenario: Each committed version names the deposit that delivered it
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_receipt_F-069.feature:12:5
  Scenario: A later deposit does not change an earlier version's deposit
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_receipt_F-069.feature:12:5
  Scenario: A committed deposit is answered with a signed receipt
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_receipt_F-069.feature:12:5
  Scenario: A deposit is not reported as received before its receipt is committed
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_receipt_F-069.feature:12:5
  Scenario: The reference script deposits with standard tools alone
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_receipt_F-069.feature:12:5
  Scenario: The node cannot tell which client was used
   ?> Given a source enrolled in the register with its own inbox on the receiving node
      Background step failed: tests/features/deposit_receipt_F-069.feature:12:5
Feature: The library a deposit leaves on disk
  Scenario: Each file becomes its own object with the bytes that were received
   ?> Given a node with one open collection in one library
      Background step failed: tests/features/library_form_F-069.feature:14:5
  Scenario Outline: Nothing is stripped, rewritten or parsed
   ?> Given a node with one open collection in one library
      Background step failed: tests/features/library_form_F-069.feature:14:5
  Scenario Outline: Nothing is stripped, rewritten or parsed
   ?> Given a node with one open collection in one library
      Background step failed: tests/features/library_form_F-069.feature:14:5
  Scenario Outline: Nothing is stripped, rewritten or parsed
   ?> Given a node with one open collection in one library
      Background step failed: tests/features/library_form_F-069.feature:14:5
  Scenario Outline: Nothing is stripped, rewritten or parsed
   ?> Given a node with one open collection in one library
      Background step failed: tests/features/library_form_F-069.feature:14:5
  Scenario Outline: Nothing is stripped, rewritten or parsed
   ?> Given a node with one open collection in one library
      Background step failed: tests/features/library_form_F-069.feature:14:5
  Scenario: Folders and the deposit are aggregate objects that hold only metadata
   ?> Given a node with one open collection in one library
      Background step failed: tests/features/library_form_F-069.feature:14:5
  Scenario: Adding a file to a folder writes no version of the folder
   ?> Given a node with one open collection in one library
      Background step failed: tests/features/library_form_F-069.feature:14:5
  Scenario Outline: A source cannot use a reserved aggregate type
   ?> Given a node with one open collection in one library
      Background step failed: tests/features/library_form_F-069.feature:14:5
  Scenario Outline: A source cannot use a reserved aggregate type
   ?> Given a node with one open collection in one library
      Background step failed: tests/features/library_form_F-069.feature:14:5
  Scenario: A deposit that reaches the depth limit exactly is accepted
   ?> Given a node with one open collection in one library
      Background step failed: tests/features/library_form_F-069.feature:14:5
  Scenario: A deposit past the depth limit is refused whole with the reason stated
   ?> Given a node with one open collection in one library
      Background step failed: tests/features/library_form_F-069.feature:14:5
  Scenario: A plain copy of a library validates and can be read without the tool
   ?> Given a node with one open collection in one library
      Background step failed: tests/features/library_form_F-069.feature:14:5
  Scenario: The tool's own state is rebuilt from the libraries
   ?> Given a node with one open collection in one library
      Background step failed: tests/features/library_form_F-069.feature:14:5
  Scenario: The evidence of a deposit is stored with the files
   ?> Given a node with one open collection in one library
      Background step failed: tests/features/library_form_F-069.feature:14:5
Feature: Crash safety, bounded work and the event log
  Scenario: A command with nothing to do does nothing
   ?  Given a node on which every deposit is committed and receipted
      Step skipped: tests/features/node_safety_F-068.feature:14:5
  Scenario: A power cut during a commit leaves every object valid
   ?  Given a deposit that is being committed
      Step skipped: tests/features/node_safety_F-068.feature:22:5
  Scenario: An interrupted deposit is finished by running the command again
   ?  Given a deposit whose commit was interrupted half way
      Step skipped: tests/features/node_safety_F-068.feature:30:5
  Scenario: A loop that reaches its cap stops with a stated reason
   ?  Given a retry cap of 3 for a step that keeps failing
      Step skipped: tests/features/node_safety_F-068.feature:38:5
  Scenario: A hook that does not end is stopped at its time limit
   ?  Given a hook that never exits
      Step skipped: tests/features/node_safety_F-068.feature:47:5
  Scenario: Every action is one chained event tied to an identity
   ?  When a source's deposit is committed
      Step skipped: tests/features/node_safety_F-068.feature:55:5
  Scenario Outline: A damaged event log fails verification
   ?  Given an event log in which one entry was removed
      Step skipped: tests/features/node_safety_F-068.feature:63:5
  Scenario Outline: A damaged event log fails verification
   ?  Given an event log in which one entry was altered
      Step skipped: tests/features/node_safety_F-068.feature:63:5
  Scenario Outline: A damaged event log fails verification
   ?  Given an event log in which one entry was reordered
      Step skipped: tests/features/node_safety_F-068.feature:63:5
  Scenario: Events carry opaque identifiers only
   ?  When a deposit with a file named "SECRET-4410.pdf" is refused
      Step skipped: tests/features/node_safety_F-068.feature:76:5
  Scenario: A remote caller learns nothing from a refusal
   ?  When a remote caller is refused for each possible cause
      Step skipped: tests/features/node_safety_F-068.feature:82:5
Feature: The register, jurisdictions, outside services and transport
  Scenario: The register records who runs each node and who signs for each library
   ?  Given a register with two nodes, one library and its two custodians
      Step skipped: tests/features/register_and_services_F-068.feature:15:5
  Scenario: The register is an object, so it replicates
   ?  When the register is changed
      Step skipped: tests/features/register_and_services_F-068.feature:23:5
  Scenario Outline: An incomplete register is refused
   ?  Given a register in which a library has one custodian
      Step skipped: tests/features/register_and_services_F-068.feature:29:5
  Scenario Outline: An incomplete register is refused
   ?  Given a register in which a node has no jurisdiction
      Step skipped: tests/features/register_and_services_F-068.feature:29:5
  Scenario Outline: An incomplete register is refused
   ?  Given a register in which a depositor with a restricted collection has two recovery custodians
      Step skipped: tests/features/register_and_services_F-068.feature:29:5
  Scenario Outline: An incomplete register is refused
   ?  Given a register in which two recovery custodians of one depositor share an organisation
      Step skipped: tests/features/register_and_services_F-068.feature:29:5
  Scenario: A library is held where its list allows
   ?  Given a node registered in "NL" and a library that may be held in "NL, DE"
      Step skipped: tests/features/register_and_services_F-068.feature:43:5
  Scenario: A library outside the node's jurisdiction is refused before any byte is written
   ?  Given a node registered in "US" and a library that may be held in "NL, DE"
      Step skipped: tests/features/register_and_services_F-068.feature:50:5
  Scenario: Every outside service is listed with its jurisdiction
   ?  Given a configuration that names two timestamp authorities, a certificate authority and a time source
      Step skipped: tests/features/register_and_services_F-068.feature:59:5
  Scenario: An endpoint that configuration does not name is never called
   ?  Given a configuration that names no malware signature feed
      Step skipped: tests/features/register_and_services_F-068.feature:66:5
  Scenario: A session with the hybrid key exchange and a register certificate is accepted
   ?  Given a source with a valid register certificate
      Step skipped: tests/features/register_and_services_F-068.feature:73:5
  Scenario Outline: Any other session is refused
   ?  Given a source whose session negotiates a classical key exchange only
      Step skipped: tests/features/register_and_services_F-068.feature:80:5
  Scenario Outline: Any other session is refused
   ?  Given a source whose session carries no register certificate
      Step skipped: tests/features/register_and_services_F-068.feature:80:5
  Scenario Outline: Any other session is refused
   ?  Given a source whose session carries an expired register certificate
      Step skipped: tests/features/register_and_services_F-068.feature:80:5
  Scenario Outline: Any other session is refused
   ?  Given a source whose session arrives from outside the deployment's tunnel
      Step skipped: tests/features/register_and_services_F-068.feature:80:5
Feature: Validation before publication, restore and offline verification
  Scenario: A version is published only after a full validation
   ?  Given a packaged version of an object
      Step skipped: tests/features/restore_and_verify_F-071.feature:14:5
  Scenario: A version that fails validation is never published
   ?  Given a packaged version whose content does not match its inventory
      Step skipped: tests/features/restore_and_verify_F-071.feature:22:5
  Scenario Outline: Restore returns what was deposited under its original names
   ?  Given a collection with two deposits made on different days
      Step skipped: tests/features/restore_and_verify_F-071.feature:30:5
  Scenario Outline: Restore returns what was deposited under its original names
   ?  Given a collection with two deposits made on different days
      Step skipped: tests/features/restore_and_verify_F-071.feature:30:5
  Scenario Outline: Restore returns what was deposited under its original names
   ?  Given a collection with two deposits made on different days
      Step skipped: tests/features/restore_and_verify_F-071.feature:30:5
  Scenario: Restore as of a date returns the versions of that date
   ?  Given a file deposited on day 1 and deposited again with different bytes on day 3
      Step skipped: tests/features/restore_and_verify_F-071.feature:45:5
  Scenario: Restore as of a date before the first deposit returns nothing
   ?  Given a collection whose first deposit was made on day 1
      Step skipped: tests/features/restore_and_verify_F-071.feature:52:5
  Scenario: Restore changes nothing in the library
   ?  When I restore the whole collection
      Step skipped: tests/features/restore_and_verify_F-071.feature:59:5
  Scenario: A copy is verified on a machine with only public keys
   ?  Given a plain copy of a library on a machine with no network, no database and no configuration
      Step skipped: tests/features/restore_and_verify_F-071.feature:65:5
  Scenario: A changed byte in a copy is found
   ?  Given a plain copy of a library in which one content byte was changed
      Step skipped: tests/features/restore_and_verify_F-071.feature:72:5
Feature: Open and restricted collections
  Scenario: Everything beneath a collection inherits its class
   ?  Given a restricted collection
      Step skipped: tests/features/restricted_collections_F-072.feature:13:5
  Scenario: A descendant cannot state another class
   ?  Given a restricted collection
      Step skipped: tests/features/restricted_collections_F-072.feature:20:5
  Scenario: Files sealed to an allowed recipient type are accepted
   ?  Given a restricted collection whose register entry allows post-quantum age recipients
      Step skipped: tests/features/restricted_collections_F-072.feature:27:5
  Scenario Outline: Anything unsealed is refused for a restricted collection
   ?  Given a restricted collection whose register entry allows post-quantum age recipients
      Step skipped: tests/features/restricted_collections_F-072.feature:35:5
  Scenario Outline: Anything unsealed is refused for a restricted collection
   ?  Given a restricted collection whose register entry allows post-quantum age recipients
      Step skipped: tests/features/restricted_collections_F-072.feature:35:5
  Scenario Outline: Anything unsealed is refused for a restricted collection
   ?  Given a restricted collection whose register entry allows post-quantum age recipients
      Step skipped: tests/features/restricted_collections_F-072.feature:35:5
  Scenario Outline: No command takes a decryption key
   ?  When I give an archive command a decryption key as an argument
      Step skipped: tests/features/restricted_collections_F-072.feature:48:5
  Scenario Outline: No command takes a decryption key
   ?  When I give an archive command a decryption key as a file
      Step skipped: tests/features/restricted_collections_F-072.feature:48:5
  Scenario Outline: No command takes a decryption key
   ?  When I give an archive command a decryption key as an environment variable
      Step skipped: tests/features/restricted_collections_F-072.feature:48:5
Feature: The signature suite fsq-arch-2026a
  Scenario: Every signature carries its suite identifier
   ?  When the node signs a receipt
      Step skipped: tests/features/signature_suite_F-070.feature:13:5
  Scenario: Adding a suite changes no stored byte and keeps old signatures verifiable
   ?  Given a library with receipts signed under "fsq-arch-2026a"
      Step skipped: tests/features/signature_suite_F-070.feature:20:5
  Scenario: An unknown suite identifier fails verification
   ?  Given a receipt whose suite identifier is "fsq-arch-1999x"
      Step skipped: tests/features/signature_suite_F-070.feature:28:5
  Scenario: A hybrid signature verifies when both parts are valid over one digest
   ?  Given a receipt signed with ML-DSA-65 and Ed25519 over the same SHA-512 digest
      Step skipped: tests/features/signature_suite_F-070.feature:35:5
  Scenario Outline: Neither part of a hybrid signature is accepted alone
   ?  Given a receipt whose post-quantum signature is missing
      Step skipped: tests/features/signature_suite_F-070.feature:42:5
  Scenario Outline: Neither part of a hybrid signature is accepted alone
   ?  Given a receipt whose classical signature is missing
      Step skipped: tests/features/signature_suite_F-070.feature:42:5
  Scenario Outline: Neither part of a hybrid signature is accepted alone
   ?  Given a receipt whose post-quantum signature is invalid
      Step skipped: tests/features/signature_suite_F-070.feature:42:5
  Scenario Outline: Neither part of a hybrid signature is accepted alone
   ?  Given a receipt whose classical signature is invalid
      Step skipped: tests/features/signature_suite_F-070.feature:42:5
  Scenario Outline: Neither part of a hybrid signature is accepted alone
   ?  Given a receipt whose classical signature is made over a different digest
      Step skipped: tests/features/signature_suite_F-070.feature:42:5
  Scenario Outline: Neither part of a hybrid signature is accepted alone
   ?  Given a receipt whose post-quantum signature is made by another identity
      Step skipped: tests/features/signature_suite_F-070.feature:42:5
[Summary]
11 features
155 scenarios (16 passed, 139 skipped)
183 steps (44 passed, 139 skipped)
archive features: 44 steps passed, 139 skipped (not built yet)
     Running tests/unit/commands.rs (/root/.cargo-target-shared/debug/deps/unit_commands-fa9b028a8bb69799)

running 7 tests
test an_unknown_archive_command_is_an_error_that_repeats_no_input ... ok
test the_group_is_archive_with_deposit_and_sync ... ok
test a_command_that_is_not_built_fails_and_says_so ... ok
test no_arguments_and_help_print_usage_and_succeed ... ok
test the_group_name_is_not_a_command ... ok
test usage_makes_no_claim_the_vision_forbids ... ok
test usage_names_both_forms_of_each_command ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/isolation.rs (/root/.cargo-target-shared/debug/deps/unit_isolation-abf4aaf0faa24f4e)

running 7 tests
test a_dependent_other_than_the_cli_is_reported ... ok
test a_forbidden_dependency_is_reported ... ok
test dev_dependencies_are_not_library_dependencies ... ok
test a_listening_socket_is_reported ... ok
test the_crate_refuses_a_wasm_build ... ok
test the_manifest_keeps_the_dependency_rules ... ok
test the_source_opens_no_socket ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/modules.rs (/root/.cargo-target-shared/debug/deps/unit_modules-871c3990149a2011)

running 5 tests
test every_module_file_starts_with_module_documentation ... ok
test every_module_is_public_and_reachable ... ok
test the_crate_declares_no_module_beyond_the_eight ... ok
test missing_documentation_and_unsafe_code_are_compile_errors ... ok
test the_crate_names_its_eight_modules ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/unit/traceability.rs (/root/.cargo-target-shared/debug/deps/unit_traceability-8088140ae052160a)

running 4 tests
test every_feature_file_names_its_requirements ... ok
test an_untagged_scenario_and_an_unknown_tag_are_found ... ok
test every_scenario_is_tagged_with_a_row_of_the_srs ... ok
test every_row_has_a_scenario_or_is_listed_as_later ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests filesquid_archive

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[exit 0]
```

## Not run, and not claimed

- No coverage figure: the project has no approved coverage tool.
- No archive node behaviour (deposit, receipts, signatures, restore, sync): none is built.
- The macOS build of `fsquid` with the archive feature: this lane is Linux.
- The full pre-commit hook run on the head commit is quoted in the pull request, not here, because it runs on the commit that contains this file.

## Mocked Environment Variables

None. `FILESQUID_DATA_DIR` pointed at a scratch directory for the one `fsquid deposit` run above.

## Sync Execution Report

- [ADR 036](../architecture/036-single-fsquid-cli.md): dated note on the `archive` command group.
- [resources/srs.md](../srs.md): the Tests lines of SRS-F-068 to SRS-F-073 now point at the archive SRS and its feature files.
- [resources/implementation-plan.md](../implementation-plan.md): Task AN-1.0 status and dependency note; `AR-S-` citations on Tasks AN-1.0 to AN-2.7.
- Root `README.md`: the new gate and the crate's test commands, each executed first.
- Not changed: the product vision, the PRD, `AGENTS.md`, `.agents/`, `REVIEW.md`, `cubic.yaml`, the checklist.

---
© Pieter Van Garderen (2026)
