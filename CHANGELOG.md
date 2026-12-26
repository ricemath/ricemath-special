# Changelog

Release notes for users of ricemath-special.

## Unreleased

<<<<<<< HEAD
- Excel XLL: the add-in has the 42 Airy, Bessel and stable helper functions of the C library that it did not have, and the two spherical Bessel functions (`SPECIAL.AIRY_AI`, `SPECIAL.BESSEL_J0`, `SPECIAL.LOGIT`, the list functions `SPECIAL.AIRY`, `*_ZEROS` and `*_FILL`, and others). `tests/xll_coverage.rs` fails when a C header function of these families is not in the XLL, and `excel-xll/tests/reference.inc` replays the Airy and Bessel reference data.
=======
- Rust: `bulk::call_batch_stats` and `call_batch_stats_f32` give statistics of the results of a bulk call in the same pass: summary, rows below and above limits, histogram and a summary for each group (`BulkStatistics` of `ricemath-core`). The result column can be left out (`None`), a first row number lets a file in chunks keep its row numbers, and `RunningSummary::merge` joins the parts of threads. `BatchError` has a new variant `Statistics`. The plain calls are unchanged. The C and Python forms come later.
>>>>>>> 68cdf2664ae37ed996059255d7ff9fbb3111c297
- Rust API change (for release 0.2.0): `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` of `uncertain` are now the shared types of `ricemath-core` (`ricemath_core::measured`), exported again at the same paths, with `Fraction` for `Measured::from_fraction`. `Measured::new` gives the shared `num_core::measured::UncertainError`; `From` makes the error of this library from it, with the same text. `Measured` has no public field. Values, warnings and error texts do not change.
### Fixed

- `fermi_dirac` (and the functions over it) for `f32` no longer loops without end at large `x`: when `x + 4` rounds to `x` in `f32`, the last piece (shorter than one spacing) is added as one midpoint term. `fermi_dirac_minus_half::<f32>(92751079.8)` returns in well under 10 ms.
- `bessel_i_fill` and `bessel_ie_fill` for `x > 1e4` with `n^2 <= 3x` fill each order with the Hankel series (error below 1e-16 relative there) instead of a backward run of up to 4e9 steps. Five orders at `x = 1e200` now take milliseconds. The unscaled form returns its overflow error at once for large `x`.
- The scaled `I_n` Hankel value no longer underflows to zero at `x` near the largest finite value.

- Fortran: `ricemath_special` has the 42 Airy, Bessel and stable helper functions of the C library that it did not have (`rm_airy_ai`, `rm_bessel_j0`, the fill and zeros subroutines, `rm_logit` and others, each in double and single precision). `fortran/test/airy_bessel.f90` and `fortran/test/stable.f90` replay the reference data; `fortran/test/coverage.f90` checks the C header against the module. See fortran/README.md.
- Go, Ada, JavaScript and WebAssembly, and the Excel add-in: the 16 distribution functions of the Rust module `distributions` (`Chi2Cdf`, `Chi2_Cdf`, `chi2Cdf`, `SPECIAL.CHI2_CDF` and 15 more), with tests that replay `tests/data/distributions/distributions.tsv`.
- Perl: `Math::RiceMath::Special` has the 34 Airy and Bessel functions of the C library that it did not have (`airy_ai`, `bessel_j0`, the fill and zeros functions, `spherical_bessel_j` and others, each with an `_f32` form). `perl/t/12-airy-bessel.t` replays the reference data, and `tests/perl_special_coverage.rs` fails when a C header name of these families is not in the module. See docs/perl.md.
- C library, C#, Java, Python and MATLAB/Octave: `hyp1f1`, `hyp1f1_regularized`, `hyperu`, `ln_hyp1f1`, `hyp2f1`, `hyp2f1_regularized`, `polylog`, `fermi_dirac` (and the three named orders) and `bose_einstein`, each with an `_f32` form; "not supported" arrives as the usual error of each language. Perl, R, Fortran, COBOL and Excel follow.
- Rust: the module `distributions` with chi-square, gamma, Poisson, Student t (survival, quantile, two-sided critical value), F quantiles, binomial survival and negative binomial cdf functions (16 functions, thin calls of the incomplete gamma and beta functions). No other language has them yet.

- C library: the 16 distribution functions of the Rust module `distributions` (`rm_special_chi2_cdf` and 15 more, `double` and `_f32` forms), with a spreadsheet-name table in `docs/c-api.md`.
- Languages: C#, Java, Python, Perl, MATLAB and Octave, R, Fortran, COBOL and the Excel XLL have the 16 distribution functions, each with a table of spreadsheet names (`CHISQ.DIST` and others) and a replay test of the reference file.
- CI: the GitHub gate runs for pushes to `main`, `dev-*`, `release/**` and tags, and for pull requests; task branches are gated on the local machines before the merge.
- C library, C#, Java, R and MATLAB and Octave (the real-valued functions): `zeta_complex`, `hurwitz_zeta_complex`, `riemann_siegel_theta`, `hardy_z`, `gram_point`, `zeta_zero`, `stieltjes_gamma`, `dirichlet_l`, `dirichlet_character_value` and `dirichlet_character_info` (`double` and `float` forms; the Dirichlet character is given by its Conrey label). The uncertain forms and the other languages (Python, Perl, Fortran, COBOL, Excel) follow in a later task.
- Go: native port of `Hyp1F1`, `Hyp1F1Regularized`, `LnHyp1F1`, `HyperU`, `Hyp2F1`, `Hyp2F1Regularized`, `Polylog`, `FermiDirac` (and the three named orders) and `BoseEinstein` (plain forms). Ada, JavaScript and Excel follow in a later row.
- C library, C#, Java, Python and MATLAB/Octave: `hyp1f1`, `hyp1f1_regularized`, `hyperu`, `ln_hyp1f1`, `hyp2f1`, `hyp2f1_regularized`, `polylog`, `fermi_dirac` (and the three named orders) and `bose_einstein`, each with an `_f32` form; "not supported" arrives as the usual error of each language. Perl, R, Fortran, COBOL and Excel follow.
- Rust: the module `distributions` with chi-square, gamma, Poisson, Student t (survival, quantile, two-sided critical value), F quantiles, binomial survival and negative binomial cdf functions (16 functions, thin calls of the incomplete gamma and beta functions). No other language has them yet.
- Bulk calls in Java, C# and Fortran: Java `Special.callArray(name, columns...)` (gives `BulkResult` with `value()` and `status()`), C# `SpecialFunctions.CallArray(name, columns...)` (gives `(Value, Status)`) and Fortran `rm_call_array(name, value, status, call_status, x1, x2)` make one C call (`rm_special_call_batch`) for the whole column, with the status codes and the length 1 rule of the other bulk calls. Ada, Perl, COBOL and Excel list the bulk call as not yet in their language. No language directory was skipped.
- Fortran, COBOL, Perl and MATLAB/Octave: the 16 distribution functions of the Rust module `distributions`, with a replay of `tests/data/distributions/distributions.tsv`, one invalid-input test per language, and a page entry (`docs/perl.md`, `docs/matlab.md`, `fortran/README.md`, `cobol/README.md`).
- Bulk calls in Go and JavaScript (wasm): Go `special.CallArray(name, columns...)` (pure Go, the loop is in the library; 41 of the 47 functions, the six real-order Bessel functions are not in the Go module) and `specialcgo.CallArray` (one `rm_special_call_batch` call); JavaScript `callArray(name, ...Float64Array)` with the module export `rm_special_wasm_call_bulk` (one call across the wasm boundary). Same status codes and constant-column rule as the other languages. Tests: `go/bulk_test.go`, `go/cgo/specialcgo_test.go`, `wasm/tests/bulk.mjs`, `tests/bulk_go_wasm.rs`. Java, C# and Fortran follow in the next part.
- Bulk calls in R and MATLAB: R `rm_call_array(name, ...)` and MATLAB/Octave `ricemath.special.call_array(name, ...)` make one C call (`rm_special_call_batch`) for the whole column. A bad row gives NA (R) or NaN (MATLAB) and its code in the status; a column of length 1 is used for every row. Tests: `r/tests/testthat/test-bulk.R`, `matlab/tests/test_bulk.m`, `tests/bulk_r_matlab.rs`. Go, JavaScript (wasm), Java, C# and Fortran follow in the next parts.
- Bulk calls (Rust `bulk::call_batch`, C `rm_special_call_batch`, Python `call_batch` and `call_array`): the guide `docs/guide/bulk-data.md` (its Rust examples run as doctests), the measured table in `docs/benchmarks.md` (`benches/bulk_calls.rs`, `benches/bulk_calls.py`), `docs/bulk-facts.json` (the gate compares its counts with the code), and a `Sources` line for each bulk function in `docs/pages/functions.md`.
- Excel and R: the Excel add-in has the 40 Airy and Bessel functions of the C library (`excel/src/airy_bessel.ts`; lists spill as one row), and R has `rm_logsumexp_weighted`. `excel/tests/airy-bessel.test.ts` replays the reference data and fails when a C header name of these families is not in the add-in. See docs/excel.md.
- Rust: the module `zeta_complex` with `zeta_complex`, `hurwitz_zeta_complex`, `riemann_siegel_theta`, `hardy_z`, `gram_point`, `zeta_zero` (n up to 10000), `stieltjes_gamma`, Dirichlet characters with the label of Conrey (`DirichletCharacter`) and `dirichlet_l`, with `_u` forms for theta and Hardy Z. No other language has them yet. See docs/expansion/complex-zeta-and-l-functions.md.
- Tests: `cargo test` passes with only Rust installed. The C tests in `capi/tests/` (`measured.rs`, `page_examples.rs`, `propagate.rs`) and the Python header check skip with a `SKIP:` line when `cc` or `python3` is missing. `tools/gate.sh` sets `RICEMATH_REPO_TESTS=1`, so a missing program fails the gate. The helper is `tests/tool_present/mod.rs`.
- Rust: the module `zeta_complex` with `zeta_complex`, `hurwitz_zeta_complex`, `riemann_siegel_theta`, `hardy_z`, `gram_point`, `zeta_zero` (n up to 10000), `stieltjes_gamma`, Dirichlet characters with the label of Conrey (`DirichletCharacter`) and `dirichlet_l`, with `_u` forms for theta and Hardy Z. Go (docs/go.md) and Ada (`Ricemath_Special.Zeta_Complex`, docs/ada.md) have them too; JavaScript and Excel do not yet. See docs/expansion/complex-zeta-and-l-functions.md.
- Excel and R: the Excel add-in has the 40 Airy and Bessel functions of the C library (`excel/src/airy_bessel.ts`; lists spill as one row), and R has `rm_logsumexp_weighted`. `excel/tests/airy-bessel.test.ts` replays the reference data and fails when a C header name of these families is not in the add-in. See docs/excel.md.
- JavaScript: `wasm/` now has the 34 Airy and Bessel functions of the C library that it did not have, and the six Bessel functions of whole order (`besselJn` and others). `wasm/tests/airy-bessel.mjs` replays the reference data and checks the C header against the wrapper. See docs/wasm.md.
- Go (native port), WebAssembly/JavaScript and the Excel add-in: the Fresnel, sine, cosine, hyperbolic, Ei, Ein and li functions (19 in Go, 17 and two pair helpers in JavaScript). Ada has the same functions in `Ricemath_Special.Fresnel_Trig` and `Ricemath_Special.Expint_Ei`. In Excel the pair functions return two cells in one row. See docs/go.md, docs/wasm.md, docs/excel.md and docs/ada.md.
- Ada: `Ricemath_Special.Bessel` and `Ricemath_Special.Airy` with the 33 Airy and Bessel functions of the C library that Ada did not have (Bessel orders 0 and 1, the six fill procedures, the two spherical functions, the Airy functions and their zeros). `tests/ada_special_coverage.rs` checks the C header against the folder. See docs/ada.md.
- C, Java and C#: the Lambert W, Wright omega, Faddeeva, complex error and Voigt profile functions (`double` and `float` forms). The four complex functions give the real and the imaginary part in two values. The measured forms and the other languages follow.
- C#: an overload with the same name for each function that has an uncertain form. Each real argument is a `Measured(Value, StdDev)`, and the result is a `MeasuredResult` with the value, the standard deviation, the gradient and the warnings. The `Propagate` methods take spans and a correlation matrix. Plain calls do not change. See csharp/README.md.
- C library, Python, R, MATLAB and Octave: the Fresnel, sine, cosine, hyperbolic, Ei, Ein and li functions of the Rust modules `fresnel`, `trig_integrals` and `expint_ei` (19 functions, `_f32` forms; `fresnel` and `sin_cos_integral` return a pair and are not in R and MATLAB). C#, Java, Perl, Fortran, COBOL and the Excel XLL do not have them yet. See docs/pages/functions.md.
- Excel add-in: `tools/gate.sh` now checks that each C function with an uncertainty form has a `_U` function in the add-in (`tests/xll_uncertain_coverage.rs`). See docs/excel-xll.md.
- Go: every function with a `_u` or `_propagate` form in the C header has a `U` or `Propagate` form in `go/`. The gate runs `tests/go_uncertain_coverage.rs`, which fails when one form is missing.
- Rust: the module `hyp1f1` with Kummer's function `hyp1f1(a, b, x)`, its regularized form `hyp1f1_regularized` (finite at b = 0, -1, ...), `ln_hyp1f1`, Tricomi's function `hyperu(a, b, x)` for x > 0, the uncertainty forms `hyp1f1_u` and `hyperu_u` (in x), and the `f32` forms `hyp1f1_f32`, `hyp1f1_regularized_f32`, `ln_hyp1f1_f32` and `hyperu_f32`. No other language has them yet.
- Rust: `hyp2f1` and `hyp2f1_regularized` now cover `-1 <= x < 0` and `0.3 <= x <= 0.9` with two transformations (checked against mpmath); worst relative error 3.2e-15 on 3263 points, and the sub-regions that still return "not supported" are listed in docs/expansion/gauss-hypergeometric-rs.md. `hyp2f1(a, b, c, -1)` no longer returns "not supported".
- Ada: Measured forms of `Erfi`, `Ln_Erfc`, `Normal_Cdf`, `Ln_Normal_Cdf`, `Ln_Pochhammer`, `Binomial`, `Ln_Binomial`, `Beta_Inc_C`, `Student_T_Cdf`, `F_Cdf`, `F_Sf`, `Binomial_Cdf`, `Expint_E1`, `Expint_En` and `Polygamma` in `Ricemath_Special.Uncertain`; every C function with an uncertainty form now has one in Ada, and `tools/gate.sh` checks it. See docs/ada.md.
- Python: the workflow builds a source package (works without a built C library) and wheels for free-threaded Python 3.14t; both are workflow artifacts, not on PyPI yet.
- Rust: the module `expint_ei` with the exponential integral `Ei`, the entire function `Ein`, the scaled form `e^-x Ei(x)`, the logarithmic integral `li` and `li(x) - li(2)`, with `_u` and `_propagate` forms. No other language has them yet.
- Go: the Lambert W function (branches 0 and -1), the Wright omega function, the Faddeeva function, the complex error functions and the Voigt line profile, as pure Go code. See docs/go.md.
- Rust: the module `stable` with 20 small stable functions (`log1pexp`, `log1mexp`, `logaddexp`, `logsubexp`, `logsumexp`, `logsumexp_weighted`, `logit`, `expit`, `log_expit`, `xlogy`, `xlog1py`, `entr`, `rel_entr`, `sinc`, `sinc_pi`, `cosm1`, `exprel`, `powm1`, `sqrt1pm1`, `log1pmx`, `hypot3`) for `f32` and `f64`, and `_u` forms for six of them.
- Rust: the modules `fresnel` (Fresnel integrals C and S, auxiliary functions f and g) and `trig_integrals` (sine, cosine, hyperbolic sine and hyperbolic cosine integrals Si, Ci, Shi, Chi, Cin, si, with `_u` and `_propagate` forms). No other language has them yet.
- C library: the 20 stable helper functions of the Rust module `stable` (`rm_special_log1pexp`, `rm_special_logsumexp` with a pointer and a length, and the others), each for `double` and as `_f32`. No other language has them yet.
- Python, C#, Java and Perl: the 20 stable helper functions of the C library (`log1pexp`, `logsumexp` with a sequence, array or span, `logit`, `xlogy` and the others), each for `double` and `float`. MATLAB and Octave, R, Fortran, COBOL and Excel do not have them yet.
- Go, Ada, JavaScript (WebAssembly) and Excel: the 20 stable helper functions (`log1pexp`, `logsumexp` with one slice, array or range, `logit`, `xlogy` and the others), with 32-bit forms in Go, Ada and JavaScript.
- Fortran and COBOL: `tools/gate.sh` now builds and runs the tests of `fortran/` and `cobol/` against the C library and fails when `fpm`, `gfortran` or `cobc` is missing. `fortran/fpm.toml` links the C library. The COBOL dispatch generator skips the fill and zeros functions. COBOL `gamma_sign` is a plain `CALL "rm_special_gamma_sign"` (replayed from the fixtures); it has no `-U` form.
- Rust: the module `polylog` with the polylogarithm `Li_s(x)` of real order (`x <= 1`), the Fermi-Dirac integrals `F_s(x)` (also the orders -1/2, 1/2 and 3/2) and the Bose-Einstein integral `G_s(x)`, each with `_u` and `_propagate` forms. No other language has them yet.
- C archives: a new archive for Windows on ARM64, and archives for the processor levels x86-64-v3 and x86-64-v4 on Linux and Windows. See docs/c-api.md.
- Ada: the package `Ricemath_Special.Erf_Inv` with `Erf_Inv`, `Erfc_Inv`, `Normal_Quantile`, `Normal_Quantile_Upper` and `Ln_Normal_Quantile`. The measured (`Uncertain`) forms of these five are not in Ada yet.
- Python: 22 more functions of the C library (`beta_inc_c`, `binomial`, `binomial_cdf`, `dilog`, `dirichlet_eta`, `expint_e1`, `expint_en`, `f_cdf`, `f_sf`, `hurwitz_zeta`, `ln_binomial`, `ln_erfc`, `ln_normal_cdf`, `ln_normal_quantile`, `ln_pochhammer`, `normal_cdf`, `normal_quantile`, `normal_quantile_upper`, `polygamma`, `student_t_cdf`, `zeta`, `zetac`), each with an `_f32` form and a form for measured arguments.
- Rust: the module `faddeeva` with the Faddeeva function `w(z)`, the complex error functions `erf`, `erfc` and `erfi`, the Voigt line profile with its derivatives in x, sigma and gamma, and `voigt_profile_u`. A complex number is a pair `(re, im)`. No other language has them yet.
- Rust: the module `lambert_w` with the Lambert W function (branches 0 and -1), the Wright omega function, their derivatives, forms that take the distance from the branch point -1/e, and the `_u` forms of the three functions. No other language has them yet.
- Go: the Bessel functions J, Y, I, K (with the scaled, spherical and fill forms) and the Airy functions with their zeros, as pure Go code. See docs/go.md.
- Rust: the module `airy` with the Airy functions Ai and Bi, their derivatives, the scaled forms for x >= 0, one call for all four values, and the first n zeros of Ai, Ai', Bi and Bi'. No other language has them yet.

- Rust: the module `bessel` with the Bessel functions J, Y, I, K of integer order (also the scaled forms of I and K), the spherical Bessel functions j and y, and fill functions for the orders 0 to n. No other language has them yet.
- Optional C header `ricemath_special_uncertain.h` with `_propagate` functions for numbers with an uncertainty.
- Excel add-in and XLL: a `_U` function beside each function that has an uncertain form; it takes one standard deviation for each input and returns value, std_dev and note. Existing formulas do not change.
- Python: the existing functions accept objects with `nominal` and `std_dev`; plain calls do not change. New `NearLimitWarning`.
- Ada: the package `Ricemath_Special.Uncertain` with a `Measured` type and a measured call for 18 functions. Plain Ada calls do not change.
- Fortran: the types `measured` and `measured_result`, and a measured call with the same generic name (for example `rm_beta`) for 18 functions, with `rm_note_text` for the note. Plain Fortran calls do not change.
- COBOL: copybook entries ending in `-U` (for example `RM-GAMMA-U`) that call the C functions with the ending `_propagate`, a note field (`RM-U-NOTE-KIND`, `RM-U-NOTE-TEXT`) with a text call, the example `cobol/examples/measured.cob` and the page `cobol/README.md`. Plain COBOL calls do not change.
- Java: the types `Measured` and `MeasuredResult`, and an overload that takes `Measured` for each function that has an uncertain form, with `near_limit` warnings and a `Propagate` method with arrays. Plain Java calls do not change.

## 0.1.2 (2026-12-14)

- Plain-language pages for the library and for each function, in `docs/pages/`.
- A page for each language that has no package yet.

## 0.1.1 (2026-12-08)

- Rust crate `ricemath-special` on crates.io.
- Python package `pyrmathspecial` on PyPI (2026-12-11) and JavaScript package `@ricemath/special` on npm (2026-12-11), both with version 0.1.1.
- C library `capi/`: static and shared library with a header, every function in `f64` and `f32`, and error details that the caller owns.
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/`; the results match the Rust results bit for bit.
- Python package `python/ricemath_special`; it uses only the standard library and the results match the Rust results bit for bit.

## 0.1.0 (2026-12-08)

First release of the Rust crate `ricemath-special`, with 21 functions for `f32` and `f64`:

- Gamma family: `gamma`, `ln_gamma`, `gamma_sign`, `digamma`, `trigamma`.
- Beta function and ratios: `beta`, `ln_beta`, `gamma_ratio`, `pochhammer`.
- Error functions: `erf`, `erfc`, `erfcx`, `dawson`, `erf_inv`, `erfc_inv`.
- Incomplete gamma: `gamma_p`, `gamma_q`, `gamma_p_inv`, `gamma_q_inv`.
- Incomplete beta: `beta_inc`, `beta_inc_inv`.
- Every function checks its inputs and returns a `Result` with an `Error`.
- The crate works without the standard library, allocates no memory and has no `unsafe` code.
- Results are the same on every platform, because the crate uses `libm`.
- A validation report, `docs/validation-report.json`, gives the largest error of each function.
- 2026-12-24: new functions bessel_i_nu, bessel_k_nu, bessel_i_nu_scaled, bessel_k_nu_scaled, bessel_ik_nu in src/bessel_real.rs (I and K of real order).
- 2026-12-24: new functions bessel_j_nu, bessel_y_nu, bessel_jy_nu in src/bessel_real.rs (J and Y of real order; power series region).
- 2026-12-25: Bessel functions of real order complete: `_u` forms (uncertainty in x) bessel_j_nu_u, bessel_y_nu_u, bessel_i_nu_u, bessel_k_nu_u, bessel_i_nu_scaled_u, bessel_k_nu_scaled_u, (the work of the three parts).
- 2026-12-24: new functions bessel_j_zero, bessel_y_zero, bessel_j_prime_zero, bessel_j_zeros in src/bessel_zeros.rs (zeros of J_n, Y_n, J_n').
