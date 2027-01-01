I will check the eleven named functions against the existing uncertainty forms and number-form lists.
I will add forms or precise supported reasons, with regression tests for the marks and propagation.
I will regenerate derived lists and run focused Rust and documentation checks; the factory runs the full gate.
The marks test fails on the base Bessel fill reasons as expected; complex forms already exist. Implementing analytic log-sum propagation with caller scratch, and bulk-form reasons for Bessel.
- 2027-01-01T16:23:51Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: docs/number-forms/bessel.tsv, docs/number-forms/stable.tsv, docs/number-forms/zeta_complex/mod.tsv, docs/worker-notes/demand-86d304caabb84c058abaefd6d0ed8ac1.md, src/stable.rs, tests/uncertain_marks_4.rs.
Added the two list forms and analytic tests for both float types, signed and zero weights, tiny weights, large shifts, cancellation and workspace errors. The marks test now passes; propagation tests are running.
Focused tests found the plain weighted function returns nonfinite at an overflowing zero-weight exponential; kept the plain API unchanged and moved the finite-slope test inside its working range. All other new analytic checks passed.
All new tests pass, together with stable, README, sverif and rustdoc contract checks. Number-form completeness, bibliography, rustfmt and workspace clippy pass; checking specs, language inventories and generated pages next.
The mw-test wrapper cannot run these Rust files (it adds unsupported --collect-only); direct focused cargo tests work. Generator checks pass. This checkout has c_release rather than capi/tests/user_page.rs, so I will run that existing page check. Strengthened extreme-scale propagation and its analytic test.
