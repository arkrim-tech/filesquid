# F-068: Archive node and sovereign deployments
# SRS-F-068: Archive node and sovereign deployments
# AR-S-062: Node deployment kit
# AR-S-063: Claims in shipped text
Feature: The node deployment kit and what the tool says about itself
  As an operator building a node
  I want a kit that is enough on its own and text that claims nothing untested
  So that I can build a node without its authors and trust what I read

  # Happy path
  @AR-S-062
  Scenario: A single evaluation node is built from the kit alone
    Given a fresh Linux machine and the kit's single-node settings
    When I follow the kit from start to finish
    Then doctor should pass on the node
    And a deposit sent with the reference script should be committed and receipted

  # Edge case
  @AR-S-062
  Scenario Outline: The kit ships recommended settings for three cases
    When I list the kit's recommended settings
    Then there should be settings for <case>

    Examples:
      | case                                          |
      | the reference deployment                      |
      | a small deployment made only of VPS nodes     |
      | a single node for evaluation                  |

  # Happy path
  @AR-S-063
  Scenario: The archive help makes no forbidden claim
    When I read the archive command help
    Then it should not say "the only", "the first", "certified" or "sovereign software"
    And it should say what is not built yet

  # Error case
  @AR-S-063
  Scenario: A forbidden claim in shipped text fails the scan
    Given shipped text that says the software is "the first" of its kind
    When the claims scan runs
    Then it should fail and name the wording

  # Source
  # - srs.md AR-S-062, AR-S-063
  # - prd.md F-068: Archive node and sovereign deployments; NFR-010: Accurate public claims
