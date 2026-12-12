# F-068: Archive node and sovereign deployments
# SRS-F-068: Archive node and sovereign deployments
# AR-S-008: Safe to run again
# AR-S-009: Bounded work
# AR-S-010: Events, alarms and the remote message
Feature: Crash safety, bounded work and the event log
  As a node operator
  I want a power cut at any moment to leave the archive valid and every action recorded
  So that I can run any command again without fear

  # Happy path
  @AR-S-008
  Scenario: A command with nothing to do does nothing
    Given a node on which every deposit is committed and receipted
    When I run the intake command again
    Then it should exit 0
    And no object, event or file should have changed

  # Error case
  @AR-S-008
  Scenario: A power cut during a commit leaves every object valid
    Given a deposit that is being committed
    When the process is killed at each write in turn
    Then every published object should validate as OCFL 1.1 after each kill
    And each object should be either its previous version or its new version

  # Edge case
  @AR-S-008
  Scenario: An interrupted deposit is finished by running the command again
    Given a deposit whose commit was interrupted half way
    When I run the intake command again
    Then the deposit should be committed once with one receipt
    And no file should have been committed twice

  # Edge case
  @AR-S-009
  Scenario: A loop that reaches its cap stops with a stated reason
    Given a retry cap of 3 for a step that keeps failing
    When the step has failed 3 times
    Then the command should stop and exit non-zero
    And an event with a machine-readable reason should be recorded
    And every library should still validate

  # Error case
  @AR-S-009
  Scenario: A hook that does not end is stopped at its time limit
    Given a hook that never exits
    When its time limit passes
    Then the hook's process should be stopped
    And the check should count as failed

  # Happy path
  @AR-S-010
  Scenario: Every action is one chained event tied to an identity
    When a source's deposit is committed
    Then one event per action should be appended to the event log
    And each event should name a register identity and carry the digest of the event before it
    And each event should also be one JSON line on standard output with an RFC 3339 UTC time

  # Error case
  @AR-S-010
  Scenario Outline: A damaged event log fails verification
    Given an event log in which one entry was <damage>
    When I verify the event log
    Then verification should fail at that entry

    Examples:
      | damage    |
      | removed   |
      | altered   |
      | reordered |

  # Edge case
  @AR-S-010
  Scenario: Events carry opaque identifiers only
    When a deposit with a file named "SECRET-4410.pdf" is refused
    Then no event should contain "SECRET-4410"

  # Error case
  @AR-S-010
  Scenario: A remote caller learns nothing from a refusal
    When a remote caller is refused for each possible cause
    Then it should receive the same fixed message every time
    And an alarm with a machine-readable reason code should leave through the alarm hook

  # Source
  # - srs.md AR-S-008 to AR-S-010
  # - prd.md F-068: Archive node and sovereign deployments; F-061: Activity journal and live health monitoring
