# F-069: Deposit by raw folder with a verified receipt
# SRS-F-069: Deposit by raw folder with a verified receipt
# AR-S-026: Contract with a client
# AR-S-027: Hierarchy and identifier control files
# AR-S-028: Intake order
# AR-S-029: Session evidence
# AR-S-030: Hooks
# AR-S-031: Versions
# AR-S-036: Limits
Feature: Taking a deposit in
  As a systems administrator at a depositor
  I want to send a folder as it is, with tools I already trust
  So that I need no packaging step and no special client

  Background:
    Given a source enrolled in the register with its own inbox on the receiving node

  # Happy path
  @AR-S-026
  Scenario: A folder with a note, a signed hash list and a COMPLETE marker is one deposit
    Given the source uploaded a folder with a deposit note and a signed SHA-512 hash list
    When it writes the "COMPLETE" marker
    Then the node should take the folder in as one deposit

  # Edge case
  @AR-S-026
  Scenario: Intake waits for the COMPLETE marker
    Given the source uploaded a folder without a "COMPLETE" marker
    When the intake command runs
    Then the folder should be left untouched

  # Error case
  @AR-S-026
  Scenario Outline: A source is confined to its own inbox
    When the source tries to <action>
    Then the attempt should be refused with the fixed remote message

    Examples:
      | action                                         |
      | write outside its inbox                        |
      | read another source's inbox                    |
      | read a file of its inbox other than RECEIVED and REFUSED |
      | follow a symbolic link that leaves its inbox   |

  # Happy path
  @AR-S-027
  Scenario: A source supplies its own hierarchy and identifiers
    Given a deposit with "AGGREGATES.csv" and "IDENTIFIERS.csv" at its top level, both in the signed hash list
    When the deposit is committed
    Then the aggregates should follow the hierarchy the source supplied
    And the objects should carry the identifiers the source supplied
    And both files should be stored byte for byte under the deposit's aggregate

  # Error case
  @AR-S-027
  Scenario Outline: A faulty control file refuses the whole deposit
    Given a deposit whose "AGGREGATES.csv" <fault>
    When the node takes the deposit in
    Then the whole deposit should be refused with the file and the line stated

    Examples:
      | fault                                   |
      | is not valid UTF-8                      |
      | has no header row                       |
      | names a path outside the deposit        |
      | gives one folder two parents            |
      | is larger than 16 MiB                   |
      | is missing from the signed hash list    |

  # Happy path
  @AR-S-028
  Scenario: A deposit passes every check in order before it touches a library
    Given a complete deposit with session evidence, a valid signature, matching hashes and clean files
    When the node takes the deposit in
    Then the checks should run in the order "session evidence, depth, signature, hashes, hooks"
    And only then should anything be committed

  # Error case
  @AR-S-028
  Scenario Outline: Any failed check refuses the whole deposit
    Given a complete deposit in which <fault>
    When the node takes the deposit in
    Then the whole deposit should be refused with the reason "<reason>"
    And a "REFUSED" file should be readable by the source
    And the library should be unchanged
    And an alarm should be raised

    Examples:
      | fault                                         | reason                  |
      | the hash list's signature is invalid          | signature-invalid       |
      | the signing certificate is not in the register | certificate-not-allowed |
      | one file's SHA-512 digest differs             | hash-mismatch           |
      | a file is not named in the hash list          | file-not-listed         |
      | a listed file is missing                      | file-missing            |
      | the malware scan reports a finding            | malware-found           |

  # Happy path
  @AR-S-029
  Scenario: The sessions that delivered a deposit are recorded
    Given a deposit delivered in two upload sessions
    When the deposit is committed
    Then the session record should name, for each session, the identity, the address, the certificate, the time and the bytes that arrived
    And it should be labelled as evidence of the credential and the connection only

  # Error case
  @AR-S-029
  Scenario: A deposit with no session evidence is refused
    Given a complete deposit that was placed in the inbox without an upload session
    When the node takes the deposit in
    Then the whole deposit should be refused with the reason "session-evidence-missing"

  # Happy path
  @AR-S-030
  Scenario: The results of the hooks are part of the evidence
    Given a complete deposit of clean files
    When the deposit is committed
    Then the result of the malware scan and of the format identification should be in the deposit's evidence

  # Error case
  @AR-S-030
  Scenario Outline: A hook that cannot give a result fails the check
    Given a malware-scan hook that <fault>
    When the node takes a deposit in
    Then the whole deposit should be quarantined with the reason "hook-failed"

    Examples:
      | fault                          |
      | is not installed               |
      | exits with an unknown status   |
      | runs past its time limit       |

  # Happy path
  @AR-S-031
  Scenario: The same path with different bytes becomes the next version
    Given a committed deposit that holds "reports/2026.pdf"
    When a second deposit sends "reports/2026.pdf" with different bytes
    Then that file's object should gain version 2
    And version 1 should still be readable

  # Edge case
  @AR-S-031
  Scenario: Identical bytes commit nothing and are still receipted
    Given a committed deposit that holds "reports/2026.pdf"
    When a second deposit sends "reports/2026.pdf" with identical bytes
    Then that file's object should still be at version 1
    And the second receipt should name the file

  # Edge case
  @AR-S-031
  Scenario: A deposit that omits a file deletes nothing
    Given a committed deposit that holds two files
    When a second deposit of the same folder holds only one of them
    Then both files should still be in the library and visible

  # Error case
  @AR-S-036
  Scenario: A deposit beyond a configured limit is refused whole
    Given a node configured with a limit of 1000 files per deposit
    When the node takes in a deposit of 1001 files
    Then the whole deposit should be refused with the reason "limit-exceeded" and the limit named

  # Source
  # - srs.md AR-S-026 to AR-S-031, AR-S-036
  # - prd.md F-069: Deposit by raw folder with a verified receipt
