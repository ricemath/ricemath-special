Implement the three normal quantile APIs in erf_inv using existing inverse error functions and a bracketed log-tail solver.
Add independent generated mpmath/scipy data and Rust replay/property tests first.
Keep changes within the named task files and this required work record; run focused tests and the project gate.
Read the project rules and existing inverse solver; CodeGraph has no indexed source entries, so direct source reads were required.
Added generated 80-digit mpmath/scipy replay data and Rust identity tests; confirmed tests fail on missing APIs before implementation.
Focused tests run: identity tests pass; scipy ndtri_exp differs from the mpmath root by 2.4e-10 at ln_p=-100000, requiring a separately documented peer bound.
Separated strict mpmath and calibrated scipy peer bounds in generated data; rerunning replay and the full gate.
Added a regression at the largest finite negative log probability; it exposed log-CDF overflow at the initial Newton sample, now treated as a below-root bracket sample.
Full default-feature tests and doctests pass; validation report matches the base. Protected files are unchanged, and the row currently adds 348 lines including its required notes.
Completed: focused Rust tests pass; tools/gate.sh ends GATE GREEN, including no_std host tests and the microcontroller build. Only the six task files and this required work record differ from the base.
