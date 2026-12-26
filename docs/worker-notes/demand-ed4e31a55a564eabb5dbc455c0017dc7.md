# Worker notes SPECIAL-LARGE-ARGUMENTS
- Plan: find unbounded loops in src/polylog.rs (f32 fermi_dirac_minus_half at x=9.27e7) and src/bessel.rs (bessel_i_fill/ie_fill, cost grows with x).
- Add failing Rust tests under tests/ first, then add limits / asymptotic branches.
- Run only focused tests; skip full gate (per session rules).
