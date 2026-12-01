# SPECIAL-LINT-STANDARD-V1 fix run
- Plan: after merging dev-001 (inverse erf code), the stricter lints on this branch fail on the new code. Run the gate, fix the lint errors, keep tests green.
- Fixed if_not_else (beta_inc_inv), nonminimal_bool (erf_inv), unfulfilled dead_code expect (error.rs), unreadable_literal (tests/erf_inv.rs).
- tests/erfcx.rs does not use common::close: added a counted dead_code expect (baseline: error.rs 2->1, erfcx.rs +1).
- Last: tools/gate.sh ends with GATE GREEN. Done.
