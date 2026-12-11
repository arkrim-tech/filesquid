# Task API-F2.32 Walkthrough: Create-collection route

Task row: [API-F2.32](../plan.md). Global task: Task FS-2.5 ([implementation plan](../../../../../../resources/implementation-plan.md)). Decisions: owner decision 2026-11-02, verbatim: "make sure each API row issues gets a fix in MVP"; narrowed 2026-12-10 (the MVP cut) to the create-collection route alone, with the import reserve and the job titles moved to API-F2.34. It answers conflict 2 of the [UI-1.3 Conflict Artifact](../../../../ui/resources/tasks/Task-UI-1.3-Conflict.md).

## Summary of changes

- **Route.** `POST /api/v1/libraries/collections` (`files.write`, `src/library/route.rs`) takes `{"envelope": CommandEnvelope, "input": {"library_id", "title"}}` with the scope `library:<library_id>` and the library's current revision. That is exactly the body `ClientLibrarySource.createCollection` sends (`ui/src/libraries/client-source.ts`): `client.command(path, envelope, input)` posts `{envelope, input}` with input `{library_id, title}`. The answer is a `committed` `CommandOutcome` whose `result` is `{collection_id, title}`, which the UI's `parseCollection` reads. The UI needs no change.
- **One meaning.** The route runs `LibraryCommand::CreateCollection` through `LibraryService::execute`. The service checks the title (1 to 1,024 bytes, not blank) and the revision, answers a repeated operation ID with its first outcome from the catalog's receipt, commits one change journaled as `library.collection.create` with opaque IDs only, and announces `navigation.change`. On the desktop the catalog (`SqliteCatalog`) publishes that change as one snapshot version of the library with its PROV-O activity.
- **Refusals.** The handler journals only what it refuses itself, once, as `library.collection.create`:
  - a body it cannot read (not JSON, a missing or unknown member) or another scope: `invalid_request`;
  - a library this host has not opened, or one the caller may not read: `404 not_found`, journaled `library_not_found`;
  - a host without a library registry, such as `filesquid-server`: `503 unavailable`.

  A stale revision is `409` with a `conflict` outcome, and an invalid title is `invalid_request`; the service journals both.
- **`LibraryService::has_library` and `LibraryService::collection_title`.** Catalog lookups that journal nothing. The route uses the first so an unknown library is journaled once, as `library_not_found`, not again as a failed query. It uses the second to answer the title the catalog stored, so a repeat of an operation ID under another title answers the first collection with its own title, not the repeat's (review finding).
- **Off the async executor.** The library lookup, the command and the title read run together on one blocking thread, like the other catalog-backed routes (review finding).
- **Contract 0.42.0.** The path `createCollection`, with `CreateCollectionCommand`, `CreateCollectionRequest`, `CreatedCollection` and `CreatedCollectionOutcome`. Its 404 is `LibraryNotFound`, its 409 `LibraryCommandConflict` and its 503 `LibraryUnavailable`. 0.42.0 is one minor version above the highest on `main` (0.37.0) or in an open pull request (0.41.0, #189) on 2026-12-11. `ui/src/api/schema.d.ts` and `contract-version.ts` are regenerated with `npm run contract:types`.
- **Desktop.** No host code changed. The desktop app installs the library service at start (`install_recently_deleted`), and the route reaches it through `ApiState`. `integration_library_routes` now covers it.

## SRS mapping

## API-S-019: Library domain commands and queries (Create-collection route)

| Constraint | Test |
|---|---|
| `POST /api/v1/libraries/collections`, action `files.write` | `the_route_is_a_files_write_command`; `unit_auth` `every_routed_path_declares_its_action`; `unit_contract` |
| The UI's command, exactly | `the_first_use_command_creates_a_collection_and_answers_its_id_and_title`; scenario "The UI's first-use command is accepted as it is sent" |
| Committed `{collection_id, title}` | the same test; scenario "The first collection of a new library is created" |
| One snapshot version with its PROV-O activity | desktop `a_created_collection_is_one_snapshot_version_with_its_prov_o_activity` (`GET /api/v1/history?operation=` answers one activity with its version) |
| Journaled once, opaque IDs only | the api and desktop tests above; scenario step "journaled once as library.collection.create with opaque IDs only" |
| `navigation.change` | the api test; scenario step "one navigation.change event" |
| Unknown library: `404 not_found` (`library_not_found`) | `a_library_this_host_has_not_opened_is_not_found_and_journaled_once`; the desktop test; scenario outline row |
| Another scope, malformed input: `invalid_request` | `another_scope_and_malformed_inputs_are_invalid_requests` (blank, spaces only, 1,025 bytes, another scope, an unknown member, no title, not a command); scenario outline rows |
| Stale revision: `409 conflict`, nothing changed | `a_stale_revision_is_a_conflict_that_changes_nothing`; scenario "A stale revision changes nothing" |
| Repeated operation ID: first outcome | `a_repeated_operation_id_answers_the_first_outcome_with_no_second_collection`, `a_replay_under_another_title_answers_the_stored_title_not_the_new_one`; scenario "A repeated operation ID answers the first outcome" |
| No library registry: `503 unavailable` | `a_host_without_a_library_registry_is_unavailable`; scenario "A host without a library registry is unavailable" |

## API-S-002: Command envelopes

The route takes the envelope beside its input, checks schema version 1 and the scope `library:<library_id>`, and the operation ID is the idempotency key (tests above).

## UI-S-034: First use creates a library and its first collection

The route answers the command first use already sends, so a first run no longer ends on the "Try again" state for the collection (conflict 2 of the UI-1.3 Conflict Artifact).

## Mocked Environment Variables

None.

## Test output

### Failing first

`cargo test -p filesquid-api --test integration_create_collection --locked` before the route existed (the one passing test checks the authorisation layer that already guarded every path):

```text
running 8 tests
test a_library_this_host_has_not_opened_is_not_found_and_journaled_once ... FAILED
test a_stale_revision_is_a_conflict_that_changes_nothing ... FAILED
test a_host_without_a_library_registry_is_unavailable ... FAILED
test a_repeated_operation_id_answers_the_first_outcome_with_no_second_collection ... FAILED
test the_route_is_a_files_write_command ... FAILED
test another_scope_and_malformed_inputs_are_invalid_requests ... FAILED
test the_route_needs_the_owners_credential ... ok
test the_first_use_command_creates_a_collection_and_answers_its_id_and_title ... FAILED
test result: FAILED. 1 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
error: test failed, to rerun pass `-p filesquid-api --test integration_create_collection`
```

The desktop test was written after the route and passed on its first run: it drives the same route through the desktop's library service and catalog.

### filesquid-api

`cargo test -p filesquid-api --locked --test integration_create_collection --test unit_contract --test unit_auth`, after the review fixes:

```text
     Running tests/integration/create_collection.rs
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
     Running tests/unit/auth.rs
test result: ok. 35 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.71s
     Running tests/unit/contract.rs
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.09s
```

```text
     Running tests/integration/create_collection.rs

running 9 tests
test a_host_without_a_library_registry_is_unavailable ... ok
test a_library_this_host_has_not_opened_is_not_found_and_journaled_once ... ok
test a_replay_under_another_title_answers_the_stored_title_not_the_new_one ... ok
test a_repeated_operation_id_answers_the_first_outcome_with_no_second_collection ... ok
test the_route_is_a_files_write_command ... ok
test the_first_use_command_creates_a_collection_and_answers_its_id_and_title ... ok
test a_stale_revision_is_a_conflict_that_changes_nothing ... ok
test the_route_needs_the_owners_credential ... ok
test another_scope_and_malformed_inputs_are_invalid_requests ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
```

### filesquid-api BDD (`create_collection_route_API-S-019.feature`)

`cargo test -p filesquid-api --locked --test features`:

```text
Feature: Create a collection through the API
  Scenario: The first collection of a new library is created
   ✔> Given create-collection library "Family archive" opened by this host at its current revision
   ✔  When create-collection caller sends the command with the title "untitled collection"
   ✔  Then create-collection answer should be committed with a collection_id and the title "untitled collection"
   ✔  And create-collection library should gain exactly one committed change
   ✔  And create-collection command should be journaled once as library.collection.create with opaque IDs only
   ✔  And create-collection caller should receive one navigation.change event
  Scenario: A repeated operation ID answers the first outcome
   ✔> Given create-collection library "Family archive" opened by this host at its current revision
   ✔  Given create-collection caller created "Drawings" under one operation ID
   ✔  When create-collection caller sends the same command again
   ✔  Then create-collection answer should be the first outcome with no second collection
  Scenario: The UI's first-use command is accepted as it is sent
   ✔> Given create-collection library "Family archive" opened by this host at its current revision
   ✔  When create-collection caller sends exactly the command the default UI's first use sends
   ✔  Then create-collection answer should be committed
  Scenario: A stale revision changes nothing
   ✔> Given create-collection library "Family archive" opened by this host at its current revision
   ✔  Given create-collection library moved on after the caller read its revision
   ✔  When create-collection caller sends the command with the title "Drawings"
   ✔  Then create-collection answer should be HTTP 409 with a conflict outcome
   ✔  And create-collection library should be unchanged
  Scenario Outline: A malformed command is refused
   ✔> Given create-collection library "Family archive" opened by this host at its current revision
   ✔  When create-collection caller sends a blank title
   ✔  Then create-collection answer should be refused as invalid_request
  Scenario Outline: A malformed command is refused
   ✔> Given create-collection library "Family archive" opened by this host at its current revision
   ✔  When create-collection caller sends a title of 1025 bytes
   ✔  Then create-collection answer should be refused as invalid_request
  Scenario Outline: A malformed command is refused
   ✔> Given create-collection library "Family archive" opened by this host at its current revision
   ✔  When create-collection caller sends a scope naming another library
   ✔  Then create-collection answer should be refused as invalid_request
  Scenario Outline: A malformed command is refused
   ✔> Given create-collection library "Family archive" opened by this host at its current revision
   ✔  When create-collection caller sends a library this host has not opened
   ✔  Then create-collection answer should be refused as not_found library_not_found
  Scenario: A host without a library registry is unavailable
   ✔> Given create-collection library "Family archive" opened by this host at its current revision
   ✔  Given create-collection host has no library registry
   ✔  When create-collection caller sends the command with the title "Drawings"
   ✔  Then create-collection answer should be HTTP 503 unavailable
571 scenarios (391 passed, 180 skipped)
2026 steps (1846 passed, 180 skipped)
```

The skipped scenarios belong to other features whose steps later tasks add.

### filesquid-desktop

`cargo test -p filesquid-desktop --locked --test integration_library_routes a_created_collection`:

```text
     Running tests/integration/library_routes.rs
running 1 test
test a_created_collection_is_one_snapshot_version_with_its_prov_o_activity ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 14 filtered out; finished in 0.05s
```

## Hook run

`FULL=1 bash scripts/pre-commit.sh` on the head commit; its `Test scope:` line is in the pull request.

## Sync Execution Report

No requirement changed: API-S-019 already specifies the route. Updated: the crate `plan.md` row, the matching box in `resources/implementation-plan-checklist.md` with the MVP progress, the feature file's header and one step's wording (the in-memory catalog asserts one committed change; the desktop test asserts the snapshot version and its PROV-O activity), the contract and the generated UI types.
