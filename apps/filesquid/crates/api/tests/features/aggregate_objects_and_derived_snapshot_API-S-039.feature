# API-S-039: Aggregate objects, parent links and the derived snapshot — a library's storage root
# holds one aggregate object for the library itself and for each collection, folder and virtual
# collection; every file and aggregate names its one parent in its own record; a change writes one
# version of the changed object only; the snapshot is derived from those objects and can be rebuilt
# from them; a storage root in the snapshot-only layout of a development build is refused.
# ADR 042 (owner decision 2026-12-11, verbatim: "Yes. I accept and want this built into the MVP roadmap").
# Step definitions: tests/support/aggregate_steps.rs (Tasks API-F2.36 and API-F2.39), over
# the profile of the `canonical` module on the in-memory storage backend. The commands and
# routes move onto this profile in Task API-F2.37.
Feature: Aggregate objects, parent links and the derived snapshot
  As a library owner
  I want every collection and folder to be an object that says where it belongs
  So that any part of my library can be validated, replicated and restored on its own

  # Happy path
  Scenario: A new library has one library aggregate and a snapshot derived from it
    Given aggregate-layout library "Family archive" was just created
    Then aggregate-layout storage root should hold exactly one library aggregate named "Family archive"
    And aggregate-layout snapshot should live outside OCFL versioning under extensions/filesquid-snapshot/
    And aggregate-layout storage root should hold the fixed snapshot description file
    And aggregate-layout snapshot should equal a rebuild from the objects alone

  Scenario: Moving a folder writes one version of that folder
    Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
    When aggregate-layout owner moves the folder "Other" into the folder "Letters"
    Then aggregate-layout change should write exactly one object version, of the folder "Other"
    And aggregate-layout file should have the collection logical path "Letters/Other/a.jpg"
    And aggregate-layout snapshot should equal a rebuild from the objects alone

  Scenario: Everything beneath a deleted folder reads as deleted with its dates
    Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
    When aggregate-layout owner deletes the folder "Other"
    Then aggregate-layout change should write exactly one object version, of the folder "Other"
    And aggregate-layout file should read as deleted with the folder's dates
    And aggregate-layout file's own record should hold no deleted state

  # Edge cases
  Scenario: A file deleted before its folder keeps its own dates
    Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
    And aggregate-layout owner deleted the file earlier
    When aggregate-layout owner deletes the folder "Other"
    And aggregate-layout owner restores the folder "Other"
    Then aggregate-layout file should still read as deleted with its own earlier dates
    And aggregate-layout file should still name the folder "Other" as its parent

  Scenario: A virtual collection lists a file that keeps its one parent
    Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
    When aggregate-layout owner lists the file and a purged file in a virtual collection
    Then aggregate-layout change should write exactly one object version, of the virtual collection
    And aggregate-layout virtual collection should list the file only
    And aggregate-layout file should still name the folder "Other" as its parent

  Scenario: A crash before the snapshot resumes once under the same operation ID
    Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
    And aggregate-layout host stopped after renaming the folder "Other" and before the snapshot
    When aggregate-layout host resumes
    Then aggregate-layout resume should bring the snapshot up to date under the same operation ID
    And aggregate-layout second resume should write nothing
    And aggregate-layout snapshot should equal a rebuild from the objects alone

  Scenario: A deleted snapshot is rebuilt from the objects alone
    Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
    And aggregate-layout snapshot directory was deleted
    When aggregate-layout host rebuilds the snapshot
    Then aggregate-layout snapshot should equal the one before
    And aggregate-layout rebuild should be journaled once
    And aggregate-layout storage root should hold no snapshot OCFL object

  Scenario: A shard over its bound marks the snapshot stale without refusing the command
    Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
    When aggregate-layout owner creates a folder with a shard bound smaller than one entity
    Then aggregate-layout command should succeed and mark the snapshot stale
    And aggregate-layout stale transition should be journaled once

  # Error cases
  Scenario Outline: A parent that is not allowed is refused before anything is staged
    Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
    When aggregate-layout owner moves the folder "Letters" into <parent>
    Then aggregate-layout change should be refused as invalid_request with the code "<code>"
    And aggregate-layout storage should be unchanged with nothing staged
    And aggregate-layout refusal should be journaled once

    Examples:
      | parent                          | code               |
      | an aggregate that does not exist | parent_not_found   |
      | an aggregate of another library | parent_not_allowed |
      | the library aggregate           | parent_not_allowed |
      | a virtual collection            | parent_not_allowed |
      | itself                          | parent_not_allowed |
      | a folder beneath it             | parent_cycle       |
      | a chain sixteen parents deep    | parent_too_deep    |

  Scenario: A request cannot make a second library aggregate
    Given aggregate-layout library "Family archive" was just created
    When aggregate-layout request writes an aggregate of the type "library"
    Then aggregate-layout change should be refused as invalid_request with the code "aggregate_type_reserved"
    And aggregate-layout storage should be unchanged with nothing staged

  Scenario: A library at its entity limit refuses the next create before anything is staged
    Given aggregate-layout library with a collection, the folders "Letters" and "Other" and a file in "Other"
    When aggregate-layout owner creates a folder at the library entity limit
    Then aggregate-layout change should be refused as invalid_request with the code "library_entity_limit"
    And aggregate-layout storage should be unchanged with nothing staged
    And aggregate-layout refusal should be journaled once

  Scenario: A library of a development build is refused and left as it is
    Given aggregate-layout storage root in the snapshot-only layout
    When aggregate-layout host opens the storage root
    Then aggregate-layout change should be refused as conflict with the code "library_layout_unsupported"
    And aggregate-layout refusal should say the library has to be created again
    And aggregate-layout storage should be unchanged with nothing staged
    And aggregate-layout refusal should be journaled once

  Scenario: A storage root with a snapshot object beside a library aggregate is refused
    Given aggregate-layout library "Family archive" was just created
    And aggregate-layout storage root also has a snapshot OCFL object
    When aggregate-layout host opens the storage root
    Then aggregate-layout change should be refused as conflict with the code "library_layout_unsupported"
    And aggregate-layout storage should be unchanged with nothing staged
    And aggregate-layout refusal should be journaled once
