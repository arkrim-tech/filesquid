# F-071: Replication, audit, repair, recovery and exit
# SRS-F-071: Replication, audit, repair, recovery and exit
# AR-S-044: Validate before publishing
# AR-S-048: Restore
# AR-S-050: Verification with nothing but public keys
Feature: Validation before publication, restore and offline verification
  As a depositor or an auditor
  I want back exactly what was deposited and a copy I can check without the operator
  So that the archive can be trusted without trusting who runs it

  # Happy path
  @AR-S-044
  Scenario: A version is published only after a full validation
    Given a packaged version of an object
    When the node publishes it
    Then a full OCFL validation should have passed first
    And the root inventory should have been published last

  # Error case
  @AR-S-044
  Scenario: A version that fails validation is never published
    Given a packaged version whose content does not match its inventory
    When the node tries to publish it
    Then the object's published state should be unchanged
    And the failure should carry an OCFL error code

  # Happy path
  @AR-S-048
  Scenario Outline: Restore returns what was deposited under its original names
    Given a collection with two deposits made on different days
    When I restore <scope> as of a date after both
    Then the files should come back under their original names and paths
    And a SHA-512 hash list of the restored files should come with them
    And every restored file should match the digest the source sent

    Examples:
      | scope                 |
      | one file              |
      | one deposit           |
      | the whole collection  |

  # Edge case
  @AR-S-048
  Scenario: Restore as of a date returns the versions of that date
    Given a file deposited on day 1 and deposited again with different bytes on day 3
    When I restore the collection as of day 2
    Then the file should come back with the bytes of day 1

  # Edge case
  @AR-S-048
  Scenario: Restore as of a date before the first deposit returns nothing
    Given a collection whose first deposit was made on day 1
    When I restore the collection as of the day before
    Then nothing should be restored and the tool should say so

  # Error case
  @AR-S-048
  Scenario: Restore changes nothing in the library
    When I restore the whole collection
    Then no object, inventory or file in the library should have changed

  # Happy path
  @AR-S-050
  Scenario: A copy is verified on a machine with only public keys
    Given a plain copy of a library on a machine with no network, no database and no configuration
    When I verify it with only the public keys
    Then OCFL validity and every receipt should be verified

  # Error case
  @AR-S-050
  Scenario: A changed byte in a copy is found
    Given a plain copy of a library in which one content byte was changed
    When I verify it with only the public keys
    Then verification should fail and name the object

  # Source
  # - srs.md AR-S-044, AR-S-048, AR-S-050
  # - prd.md F-071: Replication, audit, repair, recovery and exit
