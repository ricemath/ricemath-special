# Changelog

Release notes for users of ricemath-special.

## 0.1.2 (2026-12-14)

- Rust crate `ricemath-special` and Python package `pyrmathspecial`.
- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- A page for each language that has no package yet.
- No change to the functions or their results.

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
