# ricemath-special

Special functions of real arguments in Rust for `f32` and `f64`: the gamma function, `ln |Gamma|` and its
sign, digamma and trigamma, the beta function and `ln B`, the gamma ratio and the rising factorial
(Pochhammer), the error functions `erf`, `erfc`, `erfcx` and their inverses, the Dawson function, and the
regularized incomplete gamma functions `P(a, x)`, `Q(a, x)` and incomplete beta function `I_x(a, b)` with
their inverses in `x`. `no_std`, no allocation, no unsafe code, results bit-identical on every platform
(all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the float trait, the error type, the continued fraction rule, `gamma`,
`ln_gamma` and `gamma_sign`, the oracle fixtures of every planned function and the gate. The SkyBuild
factory writes the other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has
`publish = false`.

Every function is checked against an mpmath oracle at 60 digits (a second formula or an identity must
agree), against scipy.special in float64, and by properties (recurrences, reflection formulas,
complements, monotonic runs). The bound of each fixture row is stated in units of the machine epsilon
times a scale that holds the condition of the problem (`PLAN.md`, design point C9).

```rust
use ricemath_special::{gamma, ln_gamma};

let g = gamma(4.5_f64).unwrap(); // 11.6317...
let l = ln_gamma(1e10_f64).unwrap(); // 2.2025850928881e11
```

## Functions

The release row fills this table (function, domain, method, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
