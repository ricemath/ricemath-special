# Changelog

## Unreleased

- C library `capi/` (static and shared library, generated header `capi/include/ricemath_special.h`, every function in f64 and f32, caller-owned error details, no_std, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/special`, private, not published); every fixture row replays under Node with the bits of the native build.
- Python package `python/ricemath_special` (ctypes over the C library, standard library only, not published); every fixture row replays with the bits of the Rust core.

## 0.1.0 (not yet published)

- Repository seeded from the ricemath-fluid-compressible seed (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, the crate-internal
  continued fraction rule (modified Lentz), and the method constants generated with mpmath.
- `gamma`, `ln_gamma` and `gamma_sign` with the crate-internal helpers of the gamma family, unit tests
  and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 18 functions; fixtures for all of them with an mpmath oracle and
  scipy values; fixture and spec checks in the gate.
- Release 0.1 functions (21): `gamma`, `ln_gamma`, `gamma_sign`, `digamma`, `trigamma`, `beta`, `ln_beta`,
  `gamma_ratio`, `pochhammer`, `erf`, `erfc`, `erfcx`, `erf_inv`, `erfc_inv`, `dawson`, `gamma_p`, `gamma_q`,
  `gamma_p_inv`, `gamma_q_inv`, `beta_inc`, `beta_inc_inv`, re-exported at the crate root.
- Validation report: `examples/validation_report.rs` and `docs/validation-report.json` (largest route O
  error per function and type; the gate compares it). README table and PLAN accuracy table use it.
- Release checklist for the owner: `docs/release-checklist-0.1.md`. Version 0.1.0; `publish = false` stays.
