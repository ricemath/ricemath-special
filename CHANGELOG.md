# Changelog

## Unreleased

- Repository seeded from the ricemath-fluid-compressible seed (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, the crate-internal
  continued fraction rule (modified Lentz), and the method constants generated with mpmath.
- `gamma`, `ln_gamma` and `gamma_sign` with the crate-internal helpers of the gamma family, unit tests
  and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 18 functions; fixtures for all of them with an mpmath oracle and
  scipy values; fixture and spec checks in the gate.
