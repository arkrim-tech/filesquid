# OCFL-S-004: Opening a storage root and discovering its object roots MUST NOT read inside an object and MUST be bounded and paged.
# F-051: Reusable filesquid-ocfl engine (bounded object-root discovery)
Feature: Bounded paged discovery of OCFL object roots
  As a preservation programme or host managing a large OCFL storage root
  I want to discover object roots page by page without reading inside objects
  So that storage roots with hundreds of thousands of objects open within fixed memory and loop bounds

  # Happy path
  Scenario Outline: Object roots are discovered in lexical order in pages without reading inside objects
    Given a <backend> OCFL storage root holding the objects "ab/obj1", "ab-2" and "cd/ef/obj2"
    When I discover the storage root's object roots in pages of 2
    Then the paged discovery should return "ab-2, ab/obj1, cd/ef/obj2" across 2 pages of at most 2 roots
    And discovery should have listed no key inside any object

    Examples:
      | backend          |
      | in-memory        |
      | local filesystem |

  # Edge case: extensions/ and unknown files at the storage root
  Scenario: Storage root extensions and unknown files are accepted without being searched or written
    Given an in-memory OCFL storage root holding the object "ab/obj1"
    And a stored file "filesquid-snapshot.md" directly in the storage root
    And a stored file "extensions/filesquid-snapshot/snapshot.json" in the storage root
    And a stored file "extensions/filesquid-snapshot/0=ocfl_object_1.1" in the storage root
    When I open, validate and enumerate the storage root
    Then the paged discovery should return "ab/obj1"
    And the storage root validation should have no errors
    And the storage root keys should be unchanged

  # Edge case: file directly in extensions/
  Scenario: A file directly in extensions still opens and storage-root validation reports E112
    Given an in-memory OCFL storage root holding the object "ab/obj1"
    And a stored file "extensions/stray.txt" in the storage root
    When I open and validate the storage root
    Then the paged discovery should return "ab/obj1"
    And the storage root validation should report OCFL code "E112"

  # Error case: object-root bound hit
  Scenario: Hitting the object-root bound fails only the page that reaches it and fails whole-list open
    Given an in-memory OCFL storage root holding 6 objects
    When I discover object roots in pages of 2 with a maximum of 5 objects
    Then the first 2 pages should succeed with 4 object roots
    And the next page should fail with a limit error naming 5
    And opening the whole storage root with a maximum of 5 objects should fail with a limit error naming 5

  # Error case: directory-level entry bound hit
  Scenario: A directory level with more entries than its bound is refused
    Given an in-memory OCFL storage root holding 5 objects under "dir"
    When I open the whole storage root with a maximum of 4 entries per directory level
    Then the discovery should fail with a limit error naming 4

  # Error case: hierarchy depth bound hit
  Scenario: A storage hierarchy deeper than 64 levels is refused
    Given an in-memory OCFL storage root with an object nested 65 levels deep
    When I open the storage root for discovery
    Then the discovery should fail with a limit error naming 64

  # Error case: Git guard above object roots
  Scenario: A .git entry above the object roots is refused when opening the storage root
    Given an in-memory OCFL storage root holding the object "ab/obj1"
    And a stored file "ab/.git/HEAD" in the storage root
    When I open the storage root for discovery
    Then the discovery should be refused by the Git guard for "ab"

  # Source
  # - resources/prd.md F-051, NFR-003
  # - apps/filesquid/crates/ocfl/resources/srs.md OCFL-S-004, OCFL-S-001, OCFL-S-003
  # - resources/architecture/042-aggregate-objects-and-parent-links.md (Decision 15)
