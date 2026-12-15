# NFR-001: Preservation and transactional integrity
# F-042: OCFL preservation and portable recovery
# DE-S-010: Intent, OCFL commit and reconcile at open on the desktop
Feature: Intent, OCFL commit and reconcile from file and aggregate objects
  As an owner
  I want every organisation change to be durable in my library's OCFL objects before it is acknowledged
  So that a crash never loses or duplicates an acknowledged change, even without the catalog or derived snapshot

  # Happy path
  Scenario: A change is published as an OCFL object version before it is acknowledged
    Given an empty catalog directory
    When the owner creates the library "Family archive" with the collection "Summer"
    Then the library's OCFL aggregate should be at version "v1"
    And the derived snapshot should be complete
    And no intent should be pending

  # Error case
  Scenario: A crash before the object commit leaves the work pending
    Given an empty catalog directory whose commits crash before the object commit of "op-summer"
    And the owner created the library "Family archive"
    When the owner adds the collection "Summer" under operation "op-summer"
    And the host restarts
    Then the intent of "op-summer" should be pending
    And the library's OCFL aggregate should be at version "v1"
    When the owner adds the collection "Summer" under operation "op-summer"
    Then the collection "Summer" should be listed
    And the collection "Summer" OCFL aggregate should be at version "v1"
    And the derived snapshot should be complete
    And no intent should be pending

  # Error case
  Scenario: A crash between object versions and the derived snapshot resumes once
    Given an empty catalog directory whose commits crash between objects and snapshot of "op-summer"
    And the owner created the library "Family archive"
    When the owner adds the collection "Summer" under operation "op-summer"
    And the host restarts
    Then the collection "Summer" should be listed
    And the derived snapshot should be complete
    And no intent should be pending
    And replaying "op-summer" should answer its first result without a new version

  # Error case
  Scenario: A crash after the snapshot loses no acknowledged state
    Given an empty catalog directory whose commits crash after the snapshot of "op-summer"
    And the owner created the library "Family archive"
    When the owner adds the collection "Summer" under operation "op-summer"
    And the host restarts
    Then the collection "Summer" should be listed
    And no intent should be pending
    And the derived snapshot should be complete
    And replaying "op-summer" should answer its first result without a new version

  # Edge case
  Scenario: A lost catalog and deleted derived snapshot are rebuilt from the OCFL objects
    Given an empty catalog directory
    And the owner created the library "Family archive" with the collection "Summer"
    When the catalog file and derived snapshot are deleted and the host restarts
    Then the collection "Summer" should be listed
    And the library "Family archive" should be at revision "v1"
    And the derived snapshot should be complete
    And replaying "op-summer" should answer its first result without a new version
