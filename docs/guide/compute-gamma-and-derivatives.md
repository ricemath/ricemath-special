# Compute gamma, log gamma, digamma and trigamma

Compute the real gamma function Γ(x), log gamma ln|Γ(x)|, digamma ψ(x) and trigamma ψ′(x) with dimensionless inputs and outputs.
Use `gamma_sign` with `ln_gamma` when Γ is negative. Log gamma does not include the sign.
The methods use Stirling series, recurrence and reflection; digamma and trigamma use shifted asymptotic series.

## Compute values and check a pole

Run this body inside `fn main() -> Result<(), ricemath_special::Error>`.

```rust
use ricemath_special::{Error, digamma, gamma, gamma_sign, ln_gamma, trigamma};
let x = -0.5_f64; // Dimensionless; not a pole.
let value = gamma(x)?;
let log_magnitude = ln_gamma(x)?;
let sign = gamma_sign(x)?;
println!("x={x}, gamma={value}, ln|gamma|={log_magnitude}, sign={sign}");
println!("digamma={}, trigamma={}", digamma(x)?, trigamma(x)?);
assert!(value < 0.0);
assert_eq!(sign, -1.0);
assert!(matches!(gamma(0.0_f64), Err(Error::NoValue { .. })));
Ok::<(), Error>(())
```

## Check inputs

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `x`, all five functions | Dimensionless | Finite real, except zero and negative integers | Nonfinite: `InvalidInput`; poles: `NoValue` |

## Handle errors

`?` propagates errors to the caller; display them with `Error`'s `Display` implementation.
Reject NaN and infinity before calling, even where a limiting value exists.
On `NoValue`, check for a pole or result overflow; use `ln_gamma` when only the magnitude overflows.
Log gamma can also overflow. Treat `NoConvergence` as a failed computation, not a numeric result.
The error enum is non-exhaustive; include a fallback arm when matching it.
Underflow rounds the result, possibly to zero, without an error.

## Interpret accuracy

The [validation report](../validation-report.json) gives these route O worst errors:

| Function | f64 | f32 |
|---|---|---|
| `gamma` | 2.561e0 | 7.404e0 |
| `ln_gamma` | 9.313e-1 | 6.582e0 |
| `gamma_sign` | 0.000e0 | 0.000e0 |
| `digamma` | 1.125e0 | 1.447e0 |
| `trigamma` | 8.110e-1 | 6.345e-1 |

Values are error divided by `eps * scale`, including input sensitivity, not ULP bounds or full-domain guarantees.
See [PLAN.md](../../PLAN.md) for the scale and unmeasured cases.

## Avoid pitfalls

Convert physical quantities to dimensionless arguments; these functions do not convert units.
Choose `f64` near poles: rounding to `f32` can turn a nearby input into an exact pole.
The specs include trigamma overflow for tiny `x`; log gamma has zeros at positive arguments where relative error is unsuitable.
Non-integer negative inputs below -1000 are not measured for digamma or trigamma.

## Related

[Beta and gamma ratios](compute-beta-and-gamma-ratios.md) avoids forming large gamma products.
[Incomplete gamma and inverses](compute-incomplete-gamma-and-inverses.md) computes regularized integrals.
Definitions and domains: [gamma spec](../../spec/gamma.yaml), [polygamma spec](../../spec/polygamma.yaml).
