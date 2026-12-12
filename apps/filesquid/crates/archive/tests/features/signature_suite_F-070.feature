# F-070: Signed holdings lists and proof of date
# SRS-F-070: Signed holdings lists and proof of date
# AR-S-037: Suite and registry
# AR-S-038: Hybrid signatures
Feature: The signature suite fsq-arch-2026a
  As a custodian or a depositor
  I want every signature to name its suite and to hold after elliptic curves are broken
  So that the proof outlives its algorithms

  # Happy path
  @AR-S-037
  Scenario: Every signature carries its suite identifier
    When the node signs a receipt
    Then the suite identifier "fsq-arch-2026a" should be written beside the signature
    And verification should select the algorithms from that identifier

  # Edge case
  @AR-S-037
  Scenario: Adding a suite changes no stored byte and keeps old signatures verifiable
    Given a library with receipts signed under "fsq-arch-2026a"
    When a later suite is added to the registry
    Then no stored byte should have changed
    And every earlier receipt should still verify

  # Error case
  @AR-S-037
  Scenario: An unknown suite identifier fails verification
    Given a receipt whose suite identifier is "fsq-arch-1999x"
    When I verify the receipt
    Then verification should fail and name the identifier

  # Happy path
  @AR-S-038
  Scenario: A hybrid signature verifies when both parts are valid over one digest
    Given a receipt signed with ML-DSA-65 and Ed25519 over the same SHA-512 digest
    When I verify the receipt
    Then verification should succeed

  # Error case
  @AR-S-038
  Scenario Outline: Neither part of a hybrid signature is accepted alone
    Given a receipt whose <part> signature is <fault>
    When I verify the receipt
    Then verification should fail

    Examples:
      | part         | fault                          |
      | post-quantum | missing                        |
      | classical    | missing                        |
      | post-quantum | invalid                        |
      | classical    | invalid                        |
      | classical    | made over a different digest   |
      | post-quantum | made by another identity       |

  # Source
  # - srs.md AR-S-037, AR-S-038
  # - prd.md F-070: Signed holdings lists and proof of date
