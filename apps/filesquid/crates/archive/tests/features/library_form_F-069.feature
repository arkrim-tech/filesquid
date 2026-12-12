# F-069: Deposit by raw folder with a verified receipt
# SRS-F-069: Deposit by raw folder with a verified receipt
# AR-S-021: One file, one object, byte for byte
# AR-S-022: Aggregates and parents
# AR-S-023: Depth limit
# AR-S-024: Readable without the tool
# AR-S-025: Evidence in the same library
Feature: The library a deposit leaves on disk
  As a depositor
  I want my files kept exactly as I sent them, in a form anyone can read without this tool
  So that I can prove what is held and leave with everything

  Background:
    Given a node with one open collection in one library

  # Happy path
  @AR-S-021
  Scenario: Each file becomes its own object with the bytes that were received
    Given a deposit of 3 files in 2 folders
    When the deposit is committed
    Then the library should hold one OCFL 1.1 object per file
    And the SHA-512 digest of each stored file should equal its entry in the source's hash list

  # Edge case
  @AR-S-021
  Scenario Outline: Nothing is stripped, rewritten or parsed
    Given a deposit that holds <file>
    When the deposit is committed
    Then the stored bytes should equal the received bytes
    And the file should not have been parsed or matched to another file

    Examples:
      | file                                           |
      | a JPEG with embedded EXIF and GPS metadata     |
      | a file named "metadata.xml"                    |
      | a file named "AGGREGATES.csv" in a subfolder   |
      | a gzip archive                                 |
      | a file whose name is not valid UTF-8           |

  # Happy path
  @AR-S-022
  Scenario: Folders and the deposit are aggregate objects that hold only metadata
    Given a deposit of 3 files in 2 folders
    When the deposit is committed
    Then each folder should be an aggregate object with no content file
    And the deposit should be one aggregate object of type "deposit"
    And every object should have at most one parent, recorded on the child only
    And the chain of parents of every file should reach the collection

  # Edge case
  @AR-S-022
  Scenario: Adding a file to a folder writes no version of the folder
    Given a committed deposit with a folder at version 1
    When a second deposit adds a file to that folder
    Then the folder's aggregate object should still be at version 1

  # Error case
  @AR-S-022
  Scenario Outline: A source cannot use a reserved aggregate type
    Given a deposit whose hierarchy file gives a folder the type "<type>"
    When the node takes the deposit in
    Then the whole deposit should be refused with the reason "reserved-aggregate-type"

    Examples:
      | type     |
      | deposit  |
      | holdings |

  # Edge case
  @AR-S-023
  Scenario: A deposit that reaches the depth limit exactly is accepted
    Given a deposit whose folders take the aggregate hierarchy to depth 16
    When the node takes the deposit in
    Then the deposit should be committed

  # Error case
  @AR-S-023
  Scenario: A deposit past the depth limit is refused whole with the reason stated
    Given a deposit whose folders take the aggregate hierarchy to depth 17
    When the node takes the deposit in
    Then the whole deposit should be refused with the reason "depth-limit-exceeded"
    And its "REFUSED" file should state the depth 17 and the limit 16
    And the library should be unchanged

  # Happy path
  @AR-S-024
  Scenario: A plain copy of a library validates and can be read without the tool
    Given a library with committed deposits
    When I copy it with an ordinary recursive file copy
    Then the copy should validate as OCFL 1.1 with no layout extension
    And every file should be recoverable with a JSON parser and SHA-2 alone

  # Edge case
  @AR-S-024
  Scenario: The tool's own state is rebuilt from the libraries
    Given a node whose catalog, indexes and queues were deleted
    When I rebuild the node's state from its libraries
    Then every query should answer as it did before the deletion

  # Happy path
  @AR-S-025
  Scenario: The evidence of a deposit is stored with the files
    Given a committed deposit
    Then the source's signed hash list, the session record and the node's signed receipt should be in the same library
    And they should sit under that deposit's aggregate

  # Source
  # - srs.md AR-S-021 to AR-S-025
  # - prd.md F-069: Deposit by raw folder with a verified receipt; F-071: Replication, audit, repair, recovery and exit
