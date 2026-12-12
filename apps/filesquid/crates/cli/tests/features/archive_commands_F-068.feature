# F-068: Archive node and sovereign deployments
# SRS-F-068: Archive node and sovereign deployments
# AR-S-006: Commands (the archive layer's commands in the one `fsquid` binary; ADR 036, ADR 043)
Feature: The archive layer's commands in fsquid
  As a depositor's systems administrator
  I want the archive commands in the same fsquid I already have
  So that I install and learn one tool

  # Happy path
  @AR-S-006
  Scenario Outline: deposit and sync run at the top level and in the archive group
    When I run fsquid with "<line>"
    Then the archive module should handle it

    Examples:
      | line            |
      | deposit         |
      | sync            |
      | archive deposit |
      | archive sync    |

  # Happy path
  @AR-S-006
  Scenario: The archive group alone prints its help
    When I run fsquid with "archive help"
    Then the archive module should handle it
    And the command should succeed

  # Error case
  @AR-S-006
  Scenario Outline: A command that is not built yet is refused
    When I run fsquid with "<line>"
    Then fsquid should refuse and suggest "not built yet"

    Examples:
      | line    |
      | deposit |
      | sync    |

  # Error case
  @AR-S-006
  Scenario: A command that is not built yet is journaled as a failed archive command
    Given a fresh FileSquid data directory
    When I run the fsquid binary with "deposit"
    Then the journal should hold one "cli.archive.deposit" entry that "failed"

  # Source
  # - apps/filesquid/crates/archive/resources/srs.md AR-S-006
  # - prd.md F-068: Archive node and sovereign deployments
