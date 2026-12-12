# F-068: Archive node and sovereign deployments
# SRS-F-068: Archive node and sovereign deployments
# AR-S-001: Crate and modules
# AR-S-002: Who links it
# AR-S-003: Engine boundary
# AR-S-004: Dependencies
# AR-S-005: Process model
# AR-S-006: Commands
# AR-S-007: Operations in the API contract
# AR-S-063: Accurate public claims
Feature: The archive layer crate and its place in the build
  As a maintainer of FileSquid
  I want the archive layer kept in one crate that only native fsquid builds link
  So that the engine stays generic and no other host carries the archive layer

  # Happy path
  @AR-S-001
  Scenario: The crate holds exactly the eight modules of ADR 043
    When I list the public modules of the archive layer crate
    Then they should be "deposit, holdings, replicate, audit, restore, sync, crypto, hooks"
    And every module should start with its documentation

  # Happy path
  @AR-S-002
  Scenario: Only the fsquid crate depends on the archive layer, for Linux and macOS only
    When I read the manifests of the workspace
    Then only "filesquid-cli" should name "filesquid-archive" as a dependency
    And that dependency should sit in the target table for Linux and macOS
    And it should be optional behind the feature "archive"

  # Error case
  @AR-S-002
  Scenario Outline: A forbidden edge onto the archive layer fails the pre-commit check
    Given a workspace in which "<crate>" depends on the archive layer as <kind>
    When the archive isolation check runs
    Then it should fail and name "<crate>"

    Examples:
      | crate              | kind                    |
      | filesquid-ocfl     | a normal dependency     |
      | filesquid-api      | a build dependency      |
      | filesquid-server   | an optional dependency  |
      | filesquid-desktop  | a dev dependency        |
      | filesquid-cli      | a dependency on every target |

  # Edge case
  @AR-S-002
  Scenario: A wasm build of the archive layer is refused by the compiler
    When I read the crate root
    Then it should refuse to compile for a wasm target

  # Happy path
  @AR-S-003
  Scenario: The engine is the only FileSquid crate the archive layer uses
    When I read the archive layer's manifest
    Then its only FileSquid dependency should be "filesquid-ocfl"

  # Error case
  @AR-S-003
  Scenario: The archive layer writes to a library only through the engine
    Given a library on a node
    When any archive command changes that library
    Then every changed path should have been written by the engine's write path
    And no archive layer code should have opened, renamed or deleted a path inside the library

  # Happy path
  @AR-S-004
  Scenario: The skeleton links no cryptography, network or database crate
    When I read the archive layer's manifest
    Then it should name no forbidden dependency
    And it should declare no binary

  # Edge case
  @AR-S-004
  Scenario: Builds without the archive node cryptography feature do not link OpenSSL
    Given an fsquid build without the archive node cryptography feature
    When I list the libraries it links
    Then OpenSSL should not be among them

  # Happy path
  @AR-S-005
  Scenario: The archive layer names no listening socket
    When I scan the archive layer's source
    Then no listening-socket API should be named

  # Error case
  @AR-S-005
  Scenario: An archive command refuses to run as root
    Given an archive command started as root
    When it starts
    Then it should exit non-zero and say that it does not run as root
    And it should have changed nothing

  # Happy path
  @AR-S-006
  Scenario: The archive commands run in their group and at the top level
    Then the archive command group should be "archive" with the commands "deposit, sync"
    And the group name should not be a command name
    And the help should name both forms of each command

  # Error case
  @AR-S-006
  Scenario Outline: A command that is not built yet fails and says so
    When I run the archive command "<command>"
    Then it should fail with a message that says it is not built

    Examples:
      | command |
      | deposit |
      | sync    |

  # Error case
  @AR-S-006
  Scenario: An unknown archive command is refused without repeating the input
    When I run the archive command "replicate-now"
    Then it should fail as an unknown archive command
    And the message should not repeat "replicate-now"

  # Happy path
  @AR-S-007
  Scenario: Every archive command has an operation in the API contract
    When I compare the archive commands with the archive operation group of the API contract
    Then every command should have one declared operation with a version and a register role
    And the group should be marked as served by no transport

  # Error case
  @AR-S-007
  Scenario: An identity without the role is refused before anything is touched
    Given a register identity whose role does not allow the operation
    When it calls an archive operation
    Then the call should be refused
    And no file and no key should have been read

  # Happy path
  @AR-S-063
  Scenario: The archive command help makes no forbidden claim and states what is not built
    When I read the archive command help
    Then it should not say "the only", "the first", "certified" or "sovereign software"
    And it should say what is not built yet

  # Source
  # - srs.md AR-S-001 to AR-S-007, AR-S-063
  # - prd.md F-068: Archive node and sovereign deployments
