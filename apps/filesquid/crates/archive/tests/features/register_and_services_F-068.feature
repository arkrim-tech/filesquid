# F-068: Archive node and sovereign deployments
# SRS-F-068: Archive node and sovereign deployments
# AR-S-015: Register
# AR-S-016: Jurisdiction
# AR-S-017: Outside services
# AR-S-018: Transport
Feature: The register, jurisdictions, outside services and transport
  As a sovereignty lead at a public body
  I want every node's jurisdiction and operator on record and every outside service named
  So that where my data is held is something I can check

  # Happy path
  @AR-S-015
  Scenario: The register records who runs each node and who signs for each library
    Given a register with two nodes, one library and its two custodians
    When the node loads the register
    Then each node should have a jurisdiction, an operator, a controlling legal entity and a profile
    And the library should have a class, an owner, a retention, a jurisdiction list and its custodians

  # Happy path
  @AR-S-015
  Scenario: The register is an object, so it replicates
    When the register is changed
    Then the change should be a new version of the register's OCFL object

  # Error case
  @AR-S-015
  Scenario Outline: An incomplete register is refused
    Given a register in which <fault>
    When the node loads the register
    Then it should be refused with the entry named

    Examples:
      | fault                                                              |
      | a library has one custodian                                        |
      | a node has no jurisdiction                                         |
      | a depositor with a restricted collection has two recovery custodians |
      | two recovery custodians of one depositor share an organisation     |

  # Happy path
  @AR-S-016
  Scenario: A library is held where its list allows
    Given a node registered in "NL" and a library that may be held in "NL, DE"
    When the node publishes a deposit into the library
    Then the deposit should be committed

  # Error case
  @AR-S-016
  Scenario: A library outside the node's jurisdiction is refused before any byte is written
    Given a node registered in "US" and a library that may be held in "NL, DE"
    When the node is asked to publish into the library
    Then it should refuse
    And no byte of the library should have been written
    And doctor should report the node if it already holds that library

  # Happy path
  @AR-S-017
  Scenario: Every outside service is listed with its jurisdiction
    Given a configuration that names two timestamp authorities, a certificate authority and a time source
    When doctor runs on the node
    Then its report should list each service with its endpoint and jurisdiction

  # Error case
  @AR-S-017
  Scenario: An endpoint that configuration does not name is never called
    Given a configuration that names no malware signature feed
    When a hook asks the node to reach an unnamed endpoint
    Then the call should be refused before any connection is opened

  # Happy path
  @AR-S-018
  Scenario: A session with the hybrid key exchange and a register certificate is accepted
    Given a source with a valid register certificate
    When it opens a session that negotiates "mlkem768x25519-sha256"
    Then the session should be accepted

  # Error case
  @AR-S-018
  Scenario Outline: Any other session is refused
    Given a source whose session <fault>
    When it connects to the node
    Then the session should be refused with the fixed remote message

    Examples:
      | fault                                         |
      | negotiates a classical key exchange only      |
      | carries no register certificate               |
      | carries an expired register certificate       |
      | arrives from outside the deployment's tunnel  |

  # Source
  # - srs.md AR-S-015 to AR-S-018
  # - prd.md F-068: Archive node and sovereign deployments
