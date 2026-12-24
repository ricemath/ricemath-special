Feature: Gauss hypergeometric function with confirmed transformations (stage 2)
  The Rust tests in tests/hyp2f1_transform.rs prove each scenario.

  Scenario: Each transformation is confirmed
    Given each transformation that src/hyp2f1.rs uses without a copy of its DLMF section in docs/sources/
    When the confirmation test runs
    Then it agrees with mpmath values at 30 points or more and the spec holds the words "confirmed with the generator, source not read"

  Scenario: Full region agrees or is refused
    Given the full reference set of 3000 points or more
    When hyp2f1 and hyp2f1_regularized run on each point
    Then each result is within relative 1e-13 or is the error "not supported", and the worst case is printed

  Scenario: Spot value at x = -1
    Given the arguments (1, 2, 3, -1)
    When hyp2f1 runs
    Then the result agrees with 0.61370563888010938 within relative 1e-13

  Scenario: Limit form is refused
    Given c - a - b is a whole number and an x where only the 1 - x transformation could reach the tolerance
    When hyp2f1 runs
    Then it returns the error "not supported" and no number

  Scenario: Refused sub-regions are listed
    Given the reference points that return "not supported"
    When the test compares them with the sub-regions in docs/expansion/gauss-hypergeometric-rs.md
    Then each point is in a listed sub-region that has a reason

  Scenario: Gate output is green
    Given the finished change
    When tools/gate.sh runs
    Then it exits 0, its last line is GATE GREEN, the stage 1 tests pass, and the new tests take under 1 minute
