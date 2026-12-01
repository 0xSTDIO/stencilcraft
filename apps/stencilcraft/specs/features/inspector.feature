@UI-07
Feature: Inspector

  Background:
    Given the workspace is open

  # Deferred: the Properties panel shows a shape's own properties only (the header carries
  # "Shape #1" and the kind separately) and does not list the operations that cover it.
  @gap
  Scenario: the inspector shows the effective operation of the selected shape
    Given a nested fixture with groups "outer" and "inner"
    And shape 1 is selected
    Then the inspector shows the header "Shape #1 - Path"
    And the inspector shows the operation "cut"

  # Deferred: selecting an operation row does not change the Properties panel.
  @UI-07 @gap
  Scenario: selecting an operation shows it in the inspector
    Given a nested fixture with groups "outer" and "inner"
    When I select operation 1
    Then the inspector shows the operation "cut"
