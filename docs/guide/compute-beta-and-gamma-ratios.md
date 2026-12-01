# Compute beta, gamma ratios and rising factorials

Compute the beta function B(a, b), log beta, gamma ratios and rising factorials (Pochhammer symbols) with dimensionless inputs and outputs.
Use `gamma_ratio(a, b)` for Γ(a)/Γ(b), and `pochhammer(x, n)` for Γ(x+n)/Γ(x).
The methods use gamma differences and Stirling forms to avoid overflow of separate gamma values.

## Compute products without forming gamma values

Run this body inside `fn main() -> Result<(), ricemath_special::Error>`.

```rust
use ricemath_special::{Error, beta, gamma_ratio, ln_beta, pochhammer};
let (a, b) = (4.5_f64, 0.5_f64); // Both dimensionless and positive.
println!("B({a}, {b})={}, ln B={}", beta(a, b)?, ln_beta(a, b)?);
println!("Gamma(a)/Gamma(b)={}", gamma_ratio(a, b)?);
let n = 0.5_f64; // Dimensionless real order, not restricted to integers.
println!("({a})_{n}={}", pochhammer(a, n)?);
assert_eq!(pochhammer(a, 0.0)?, 1.0);
assert!(matches!(
    beta(0.0_f64, b),
    Err(Error::InvalidInput { name: "a", .. })
));
Ok::<(), Error>(())
```

## Check inputs

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `a`, `b`: `beta`, `ln_beta`, `gamma_ratio` | Dimensionless | Finite and > 0 | `InvalidInput` naming the argument |
| `x`: `pochhammer` | Dimensionless | Finite and > 0 | `InvalidInput` naming `x` |
| `n`: `pochhammer` | Dimensionless | Finite and >= 0; real values allowed | `InvalidInput` naming `n` |

## Handle errors

The example propagates errors with `?`; `Error` supports display for reporting.
On `InvalidInput`, correct the named argument; checks follow signature order.
On `NoValue`, the result overflows; `ln_beta` can help when the desired quantity is a log beta.
Ratios avoid overflow of the parts, but the final ratio can still overflow.
Treat `NoConvergence` as failure. Include a fallback arm in matches on the non-exhaustive error enum.
Underflow rounds the result, possibly to zero; it does not return an error.

## Interpret accuracy

The [validation report](../validation-report.json) gives these route O worst errors:

| Function | f64 | f32 |
|---|---|---|
| `beta` | 6.312e0 | 6.600e0 |
| `ln_beta` | 2.083e0 | 3.821e0 |
| `gamma_ratio` | 2.411e0 | 4.315e0 |
| `pochhammer` | 3.989e0 | 1.472e0 |

Values are error divided by `eps * scale`, including input sensitivity, not ULP bounds or full-domain guarantees.
See [PLAN.md](../../PLAN.md) for the scale and validation limits.

## Avoid pitfalls

Arguments are dimensionless; divide physical quantities by their scale before calling.
These APIs accept positive arguments only, even where another mathematical continuation exists.
Pochhammer is a rising factorial, not a falling factorial, and accepts a real order.
`n = 0` returns one. Prefer `f64` when `f32` rounds distinct arguments together or a small beta to zero.

## Related

[Gamma and derivatives](compute-gamma-and-derivatives.md) supplies individual gamma values and signs.
[Incomplete beta and inverse](compute-incomplete-beta-and-inverse.md) computes the regularized integral.
Definitions: [beta spec](../../spec/beta.yaml), [ratio and Pochhammer spec](../../spec/gamma_ratio.yaml).
