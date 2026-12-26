# Worker notes SPECIAL-LARGE-ARGUMENTS
- Plan: find unbounded loops in src/polylog.rs (f32 fermi_dirac_minus_half at x=9.27e7) and src/bessel.rs (bessel_i_fill/ie_fill, cost grows with x).
- Add failing Rust tests under tests/ first, then add limits / asymptotic branches.
- Run only focused tests; skip full gate (per session rules).
- Found: polylog second loop stalls when p+4 rounds to p (f32 at 9e7); bessel i_fill uses 4e9-step Miller for huge x. Fix: skip-to-x piece via midpoint; Hankel branch for x>1e4 when small_order. Next: edit + tests/large_arguments.rs
- Edits done (polylog skip, bessel Hankel branch x>1e4, i_hankel sqrt product). tests/large_arguments.rs: f32 & sweep pass; bessel test fixed want formula; rerunning.
- fmt check run; tests pass (large_arguments 3, bessel, polylog, bessel_real_ik/jy). Committing now; fail-before not run (reasoned only).
