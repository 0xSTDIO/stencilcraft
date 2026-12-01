@GEO-07
Feature: Bulk operation creation

  Scenario: under the threshold one operation covers all selected shapes
    Given a nested fixture with groups "outer" and "inner"
    And shapes 1, 2 are selected
    When I click "New operation from all selected"
    Then "operations?" is not on screen
    And the document has 2 operations
    And the last operation has members 1, 2
