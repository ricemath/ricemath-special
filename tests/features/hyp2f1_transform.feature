Feature: Gauss hypergeometric function, transformations (stage 2)
  The scenarios are proved by the Rust tests in tests/hyp2f1_transform.rs and by the unit test
  transformations_are_confirmed in src/hyp2f1.rs. This project has no Python step module.

  Scenario: Each transformation is confirmed
    Given each transformation that src/hyp2f1.rs uses, with no copy of its DLMF section in docs/sources/
    When the test transformations_are_confirmed and the test each_transformation_is_confirmed run
    Then each transformation agrees with mpmath at 30 points or more and the spec holds the words "confirmed with the generator, source not read" for it

  Scenario: Full region agrees or is refused
    Given the full reference set of 3000 points or more
    When the test full_region_agrees_or_is_refused runs hyp2f1 and hyp2f1_regularized on each point
    Then each result is within relative 1e-13 or is the error "not supported", and the worst case is printed

  Scenario: Spot value at x = -1
    Given the arguments (1, 2, 3, -1)
    When the test spot_value_at_minus_one runs hyp2f1
    Then the result agrees with 0.61370563888010938 within relative 1e-13

  Scenario: Limit form is refused
    Given c - a - b is a whole number and the direct series is too slow
    When the test limit_form_is_refused runs hyp2f1
    Then it returns the error "not supported" and no number

  Scenario: Refused sub-regions are listed
    Given the reference points that return "not supported"
    When the test refused_sub_regions_are_listed compares them with docs/expansion/gauss-hypergeometric-rs.md
    Then each point is in a listed sub-region that has a reason

  Scenario: Gate output is green
    Given the finished change
    When tools/gate.sh runs
    Then it exits 0, its last line is GATE GREEN, the stage 1 tests pass and the new tests take under 1 minute
