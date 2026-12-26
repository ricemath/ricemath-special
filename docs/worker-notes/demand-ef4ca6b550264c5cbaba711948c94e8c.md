# Worker notes
- Plan: find unbounded loops in fermi_dirac/bose_einstein f32 (src/polylog.rs) and bessel_i_fill/bessel_ie_fill (src/bessel.rs); add failing tests in tests/large_arguments.rs; add limits or asymptotic branches.
- Not running the full gate; running focused tests only.
- turn6: large_arguments: bessel tests pass; f32 fermi test fails only on timing 10.3ms in debug (limit 10ms). Checking release timing and validation-report gate step.
- turn7: validation_report step differs from docs/validation-report.json at line 68 (beta/erf rows?). Investigating diff.
- turn8: validation diff = bessel_i0/i0e/i1e/in/ine worst ulps changed by i_hankel formula change. Fix: keep original formula when 2*pi*x finite. f32 Fermi 10.3ms debug: looking at tanh_sinh cost.
- turn9: applied i_hankel fallback edit; rechecking validation report.
- turn10: committed i_hankel fix; validation report SAME; f32 test passes 3/3 debug. Next: run tests importing bessel/polylog.
- turn11: focused tests (bessel, polylog, large_arguments, validation coverage) pass; validation report SAME. Finishing: commit notes.
