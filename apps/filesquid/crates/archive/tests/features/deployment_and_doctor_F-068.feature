# F-068: Archive node and sovereign deployments
# SRS-F-068: Archive node and sovereign deployments
# AR-S-011: Configuration
# AR-S-012: Deployment settings
# AR-S-013: What the reports state
# AR-S-014: Doctor checks
# AR-S-019: Accounts
# AR-S-020: Privacy statement of the host type
Feature: Deployment settings and the node health report
  As a public body that runs or rents its own nodes
  I want the tool to accept the deployment I chose and tell me exactly what I gave up
  So that the guarantee is in a report I can check

  # Happy path
  @AR-S-011
  Scenario: Algorithms are named in configuration
    Given a node configuration that names the suite "fsq-arch-2026a" and the key exchange "mlkem768x25519-sha256"
    When the node loads its configuration
    Then it should use exactly those names

  # Error case
  @AR-S-011
  Scenario Outline: A configuration the node cannot trust is refused
    Given a node configuration that <fault>
    When the node loads its configuration
    Then it should refuse to start and name the fault

    Examples:
      | fault                                   |
      | holds an unknown key                    |
      | names an unknown suite                  |
      | is writable by a service account        |

  # Happy path
  @AR-S-012
  Scenario Outline: Any node count is accepted
    Given a deployment of <count> nodes with <copy>
    When doctor runs on a node
    Then it should not fail because of the node count or the offline copy

    Examples:
      | count | copy            |
      | 1     | no offline copy |
      | 2     | no offline copy |
      | 3     | an offline copy |
      | 5     | no offline copy |

  # Happy path
  @AR-S-013
  Scenario Outline: The report states what the deployment lacks
    Given a deployment with <condition>
    When doctor runs on a node
    Then its report should contain the line "<line>"

    Examples:
      | condition                         | line                                                                 |
      | one node                          | This deployment has one node. A damaged object cannot be repaired from a peer, and a lost node cannot be rebuilt from a peer. |
      | two nodes                         | This deployment has two nodes. If one is lost, the other is unverified until it is checked against the depositor's copy of the sealed lists. |
      | no offline copy                   | This deployment keeps no offline copy. Every copy is on a machine that is connected to a network. |
      | only VPS nodes and no offline copy | No copy in this deployment is on storage that this software, or the provider of the virtual server, cannot alter. The sealed lists held by the depositor are the only independent check. |

  # Edge case
  @AR-S-013
  Scenario: The reference deployment prints none of the lines
    Given three full-profile nodes in three jurisdictions with three operators and an offline copy
    When doctor runs on a node
    Then its report should contain none of the report lines

  # Happy path
  @AR-S-014
  Scenario: Doctor passes on a node that is fit to run
    Given a node with OpenSSL 3.5, OpenSSH 10, rsync 3.2 and age 1.3 or later and a synchronised clock
    When doctor runs on the node
    Then every required check should pass
    And every algorithm of the active suite should pass its known-answer test

  # Error case
  @AR-S-014
  Scenario Outline: Services refuse to start when a required check fails
    Given a node on which <fault>
    When doctor runs on the node
    Then it should exit non-zero and name the failed check
    And services should refuse to start

    Examples:
      | fault                                                    |
      | OpenSSL is older than 3.5                                |
      | OpenSSH does not offer the configured key exchange       |
      | the clock is not synchronised                            |
      | a known-answer test of the active suite fails            |

  # Edge case
  @AR-S-014
  Scenario: An OpenSSL release that is out of support is reported
    Given a node whose OpenSSL release is past its end of support
    When doctor runs on the node
    Then its report should say that the OpenSSL release is out of support

  # Edge case
  @AR-S-014
  Scenario: A node without snapshots still works and says what is missing
    Given a VPS-profile node on a filesystem without snapshots
    When doctor runs on the node
    Then it should pass
    And its report should state which guarantees are missing

  # Error case
  @AR-S-019
  Scenario: Doctor fails when an account could delete from a storage root
    Given a node on which a service account can delete from a storage root
    When doctor runs on the node
    Then it should exit non-zero and name the account

  # Edge case
  @AR-S-019
  Scenario: A failed copy is moved to quarantine and never deleted
    Given an object that fails validation
    When the node handles it
    Then the object should be in quarantine with every byte unchanged

  # Happy path
  @AR-S-020
  Scenario: The report says what the operator can read
    When doctor runs on a node
    Then its report should state that the operator can read open collections and open working sets
    And that confidentiality of restricted content rests only on sealing at the depositor

  # Source
  # - srs.md AR-S-011 to AR-S-014, AR-S-019, AR-S-020
  # - prd.md F-068: Archive node and sovereign deployments
