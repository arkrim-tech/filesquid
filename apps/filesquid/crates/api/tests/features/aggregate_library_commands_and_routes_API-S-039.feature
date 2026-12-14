# API-S-039: Aggregate objects, parent links and the derived snapshot — library commands and routes
# on the aggregate layout (Task API-F2.37; API-S-019, API-S-035, API-S-038, API-S-039, ADR 042).
# Step definitions: tests/support/aggregate_route_steps.rs, exercising the real Axum HTTP router
# over ProfileCatalog with an in-memory OCFL storage backend.
Feature: Library commands and routes on the aggregate layout
  As a library owner
  I want library commands and routes to commit per-object aggregate versions with explicit confirmation
  So that every change is concurrency-checked, previewed before deletion, and rebuildable without a snapshot object

  # Happy path
  Scenario: Creating a collection through the router writes an aggregate with PROV-O and no snapshot object
    Given an aggregate-route library "Archive" is open
    When the owner creates a collection "Photos" via the router expecting revision "0"
    Then the aggregate-route response should succeed with status 200
    And the created collection should exist as an aggregate object with a PROV-O record
    And no OCFL snapshot object should exist in the aggregate-route library

  Scenario: Registering a namespace writes metadata/namespaces.md in the library aggregate
    Given an aggregate-route library "Archive" is open
    When the owner registers namespace "rico" via the router expecting revision "v1"
    Then the aggregate-route response should succeed with status 200
    And the library aggregate should hold "metadata/namespaces.md" at version "v2"
    And the namespace "rico" should survive deleting the derived snapshot and rebuilding

  Scenario: Deletion preview lists descendant counts and virtual collections before confirmed delete
    Given an aggregate-route library "Archive" has a collection "Trips", a folder "Day 1", a file "beach.jpg" and a virtual collection "Favorites" listing that file
    When the owner requests the deletion preview for collection "Trips"
    Then the deletion preview should report 1 file, 1 aggregate and 1 other aggregate named "Favorites"

  # Edge cases
  Scenario: Confirmed deletion and restoring a file beneath a deleted collection lands it in an untitled collection
    Given an aggregate-route library "Archive" has a collection "Trips", a folder "Day 1", a file "beach.jpg" and a virtual collection "Favorites" listing that file
    When the owner deletes collection "Trips" via the router with confirmation true expecting revision "v1"
    Then the aggregate-route response should succeed with status 200
    And the file "beach.jpg" should read as deleted while remaining at version "v1"
    When the owner restores the file "beach.jpg" via the router expecting revision "v1"
    Then the aggregate-route response should succeed with status 200
    And the restored file should land in a new collection titled "untitled collection"

  Scenario: Expiry never purges an empty deleted aggregate and confirmed permanent deletion removes it
    Given an aggregate-route library "Archive" has a collection "Trips" and a folder "Day 1"
    When the owner deletes folder "Day 1" via the router with confirmation true expecting revision "v1"
    And expiry runs on the aggregate-route library
    Then folder "Day 1" should still exist in the aggregate-route library
    When the owner permanently deletes folder "Day 1" via the router with confirmation true expecting revision "v2"
    Then the aggregate-route response should succeed with status 200
    And folder "Day 1" should no longer exist in the aggregate-route library

  # Error cases
  Scenario: Deleting a collection without confirmation is refused as confirmation_required
    Given an aggregate-route library "Archive" has a collection "Trips" and a folder "Day 1"
    When the owner deletes collection "Trips" via the router with confirmation false expecting revision "v1"
    Then the aggregate-route response should fail with status 400 and sub_code "confirmation_required"

  Scenario: Permanently deleting a non-empty deleted aggregate is refused as aggregate_not_empty
    Given an aggregate-route library "Archive" has a collection "Trips" and a folder "Day 1"
    When the owner deletes collection "Trips" via the router with confirmation true expecting revision "v1"
    And the owner permanently deletes collection "Trips" via the router with confirmation true expecting revision "v2"
    Then the aggregate-route response should fail with status 409 and sub_code "aggregate_not_empty"

  Scenario: Stale expected_revision on namespace registration is refused as conflict
    Given an aggregate-route library "Archive" is open
    When the owner registers namespace "rico" via the router expecting revision "v9"
    Then the aggregate-route response should fail with status 409 and code "conflict"
