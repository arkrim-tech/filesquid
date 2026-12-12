# F-069: Deposit by raw folder with a verified receipt
# SRS-F-069: Deposit by raw folder with a verified receipt
# AR-S-032: The deposit aggregate and `deposit_id`
# AR-S-033: Receipt
# AR-S-034: Reference script
Feature: The receipt and the record of a deposit
  As a depositor
  I want signed proof of what the node received from me
  So that I know when a deposit is safe

  Background:
    Given a source enrolled in the register with its own inbox on the receiving node

  # Happy path
  @AR-S-032
  Scenario: Each committed version names the deposit that delivered it
    Given a deposit of 3 files
    When the deposit is committed
    Then the provenance record of each committed version should carry the deposit's aggregate as "deposit_id"
    And no metadata record should carry "deposit_id"
    And each file should still have exactly one parent

  # Edge case
  @AR-S-032
  Scenario: A later deposit does not change an earlier version's deposit
    Given a file committed at version 1 by a first deposit
    When a second deposit commits version 2 of it
    Then version 1 should still name the first deposit and version 2 the second

  # Happy path
  @AR-S-033
  Scenario: A committed deposit is answered with a signed receipt
    Given a deposit of 3 files
    When the deposit is committed
    Then the source should be able to read a "RECEIVED" file
    And the receipt should name the deposit, every file with its SHA-512 digest and object version, and the suite "fsq-arch-2026a"
    And the receipt should verify with the node's ML-DSA-65 and Ed25519 public keys over one digest
    And the receipt should be committed under the deposit's aggregate

  # Edge case
  @AR-S-033
  Scenario: A deposit is not reported as received before its receipt is committed
    Given a deposit whose files are committed and whose receipt is not
    When the source asks for the state of the deposit
    Then no "RECEIVED" file should be readable
    And running the intake command again should commit the receipt

  # Happy path
  @AR-S-034
  Scenario: The reference script deposits with standard tools alone
    Given a machine with only rsync, OpenSSH and a SHA-512 tool installed
    When I run the published reference script on a folder
    Then the node should commit the deposit and return a receipt

  # Edge case
  @AR-S-034
  Scenario: The node cannot tell which client was used
    Given the same folder deposited once with the reference script and once with the deposit client
    Then the two inbox layouts should be identical apart from their deposit names and times

  # Source
  # - srs.md AR-S-032 to AR-S-034
  # - prd.md F-069: Deposit by raw folder with a verified receipt
