# F-072: Restricted collections and removal under two signatures
# SRS-F-072: Restricted collections and removal under two signatures
# AR-S-052: Class
# AR-S-053: Sealing check and keys
Feature: Open and restricted collections
  As a security officer at a depositor
  I want restricted material sealed before it leaves us and never opened by the node
  So that the operator cannot read it

  # Happy path
  @AR-S-052
  Scenario: Everything beneath a collection inherits its class
    Given a restricted collection
    When a deposit adds folders and files beneath it
    Then every one of them should be restricted

  # Error case
  @AR-S-052
  Scenario: A descendant cannot state another class
    Given a restricted collection
    When a deposit's hierarchy file marks a folder beneath it as open
    Then the whole deposit should be refused with the reason "class-conflict"

  # Happy path
  @AR-S-053
  Scenario: Files sealed to an allowed recipient type are accepted
    Given a restricted collection whose register entry allows post-quantum age recipients
    When a deposit holds only age files sealed to post-quantum recipients
    Then the deposit should be committed
    And the node should have read only the header of each file

  # Error case
  @AR-S-053
  Scenario Outline: Anything unsealed is refused for a restricted collection
    Given a restricted collection whose register entry allows post-quantum age recipients
    When a deposit holds <file>
    Then the whole deposit should be refused with the reason "not-sealed"

    Examples:
      | file                                             |
      | one plain file among sealed files                |
      | an age file sealed to a classical recipient      |
      | a file that only carries an age file extension   |

  # Error case
  @AR-S-053
  Scenario Outline: No command takes a decryption key
    When I give an archive command a decryption key as <channel>
    Then the command should refuse to run
    And the key should not have been read

    Examples:
      | channel                  |
      | an argument              |
      | a file                   |
      | an environment variable  |

  # Source
  # - srs.md AR-S-052, AR-S-053
  # - prd.md F-072: Restricted collections and removal under two signatures
