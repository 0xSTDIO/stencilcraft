@UI-02
Feature: Menus and panels

  Background:
    Given the menu bar is open

  Scenario: the Window menu offers the Geometry and Operations panels
    When I open the "Window" menu
    Then "Geometry" is on screen
    And "Operations" is on screen

  Scenario: the Window menu offers the Profiles panel
    When I open the "Window" menu
    Then "Profiles" is on screen
