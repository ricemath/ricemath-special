Feature: Gauss hypergeometric function, direct series (stage 1)
  The scenarios are proved by the Rust tests in tests/hyp2f1_core.rs.

  Scenario: Reference data covers the region
    Given the generator tools/oracle/gen_hyp2f1.py and its table
    When the test reference_data_covers_the_region reads the table
    Then there are 3000 points or more over -1 <= x <= 0.9, |a| <= 30, |b| <= 30, 1e-3 <= |c| <= 60 made with mpmath at 60 digits

  Scenario: Series results agree or are refused
    Given the reference points
    When the test series_results_agree_or_are_refused runs hyp2f1 and hyp2f1_regularized on each point
    Then each result is within relative 1e-13 or is the error "not supported", and the counts and the worst case are printed

  Scenario: Polynomial case for every x
    Given a or b is a whole number <= 0 and c is valid
    When the test polynomial_case_for_every_x runs at x inside and outside -1 <= x <= 0.9
    Then the finite sum agrees with the generator and with hand sums

  Scenario: Special cases and spot values
    Given arguments that the direct series supports
    When the test special_cases_and_spot_values computes the four special cases and the two spot values
    Then each agrees within relative 1e-13

  Scenario: Invalid arguments give an error
    Given one invalid value for each of a, b, c and x, including c within 1e-9 of a whole number <= 0
    When the test invalid_arguments_give_an_error runs each function
    Then it returns the documented error and no number

  Scenario: Gate output is green
    Given the finished change
    When tools/gate.sh runs
    Then it exits 0 and its last line is GATE GREEN
