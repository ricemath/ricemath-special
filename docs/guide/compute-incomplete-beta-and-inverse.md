# Compute regularized incomplete beta and its inverse

Compute the regularized incomplete beta I_x(a, b) and invert it to find x for a probability p, with dimensionless inputs and outputs.
Call `beta_inc(a, b, x)` for the integral divided by B(a, b); call `beta_inc_inv(a, b, p)` to recover x.
The methods use a continued fraction with symmetry and bracketed Newton steps on the smaller tail for the inverse.

## Compute a probability and recover x

Run this body inside `fn main() -> Result<(), ricemath_special::Error>`.

```rust
use ricemath_special::{Error, beta_inc, beta_inc_inv};
let (a, b, x) = (0.5_f64, 0.5_f64, 0.5_f64); // All dimensionless.
let p = beta_inc(a, b, x)?;
let recovered = beta_inc_inv(a, b, p)?;
println!("a={a}, b={b}, x={x}, I_x={p}, inverse={recovered}");
assert!(recovered > 0.0 && recovered < 1.0);
assert_eq!(beta_inc(a, b, 0.0)?, 0.0);
assert_eq!(beta_inc_inv(a, b, 1.0)?, 1.0);
assert!(matches!(
    beta_inc(a, b, -1.0),
    Err(Error::InvalidInput { name: "x", .. })
));
Ok::<(), Error>(())
```

## Check inputs

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `a`, `b`, both functions | Dimensionless | Finite and > 0 | `InvalidInput` naming the argument |
| `x`: `beta_inc` | Dimensionless | Finite, [0, 1] | `InvalidInput` naming `x` |
| `p`: `beta_inc_inv` | Dimensionless | Finite, [0, 1] | `InvalidInput` naming `p` |

## Handle errors

Use `?` as above, or display the error for the caller.
On `InvalidInput`, correct the named argument; checks run in signature order.
Both functions return zero and one at their respective endpoints; inverse endpoints are not errors.
Treat `NoConvergence` as failure, not an approximate probability or root.
The shared error contract also defines `NoValue` for an unrepresentable result.
Include a fallback arm when matching the non-exhaustive error enum.
Underflow rounds tiny results, possibly to zero, without an error.

## Interpret accuracy

The [validation report](../validation-report.json) gives these route O worst errors:

| Function | f64 | f32 |
|---|---|---|
| `beta_inc` | 6.971e-1 | 1.048e0 |
| `beta_inc_inv` | 1.878e0 | 1.844e1 |

Values are error divided by `eps * scale`, including input sensitivity, not ULP bounds or full-domain guarantees.
See [PLAN.md](../../PLAN.md): inverse fixtures stop at a, b = 1e3; forward fixtures exclude parameters above 1e4.

## Avoid pitfalls

All arguments are dimensionless; map a physical measurement into the interval before calling.
I_x is regularized; it is not the complete beta function or the unnormalized integral.
There is no separate complement API. Symmetry gives 1 - I_x(a, b) = I_(1-x)(b, a) when 1 - x is exact.
`f32` can round x or p to an endpoint; `f64` also cannot resolve every extreme tail root near one.
The plan omits inverse roots within 1e-50 of one because they round to one in both types.

## Related

[Beta and gamma ratios](compute-beta-and-gamma-ratios.md) computes B(a, b) and its logarithm.
[Incomplete gamma and inverses](compute-incomplete-gamma-and-inverses.md) provides other regularized integrals.
Definitions: [incomplete beta spec](../../spec/incomplete_beta.yaml), [inverse spec](../../spec/beta_inc_inv.yaml).
