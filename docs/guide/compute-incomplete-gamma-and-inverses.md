# Compute regularized incomplete gamma functions and their inverses

Compute the lower regularized incomplete gamma P(a, x), upper complement Q(a, x), and their inverses in x with dimensionless inputs and outputs. Use `gamma_p` for the lower tail and `gamma_q` for the upper tail; P + Q = 1. Methods use a power series, Legendre's continued fraction, a small-a form without cancellation, and bracketed Newton steps for inverses.

## Compute both tails and recover x

Run this body inside `fn main() -> Result<(), ricemath_special::Error>`.

```rust
use ricemath_special::{Error, gamma_p, gamma_p_inv, gamma_q, gamma_q_inv};
let (a, x) = (0.5_f64, 1.0_f64); // Dimensionless shape and argument.
let (p, q) = (gamma_p(a, x)?, gamma_q(a, x)?);
println!("a={a}, x={x}, P={p}, Q={q}");
let (xp, xq) = (gamma_p_inv(a, p)?, gamma_q_inv(a, q)?);
println!("x from P={xp}, x from Q={xq}");
assert_eq!(gamma_p_inv(a, 0.0)?, 0.0);
assert_eq!(gamma_q_inv(a, 1.0)?, 0.0);
assert!(matches!(gamma_q_inv(a, 0.0), Err(Error::NoValue { .. })));
Ok::<(), Error>(())
```

## Check inputs

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `a`, all four functions | Dimensionless | Finite and > 0 | `InvalidInput` naming `a` |
| `x`: `gamma_p`, `gamma_q` | Dimensionless | Finite and >= 0 | `InvalidInput` naming `x` |
| `p`: `gamma_p_inv` | Dimensionless | Finite, [0, 1] | `InvalidInput`; p = 1: `NoValue` |
| `q`: `gamma_q_inv` | Dimensionless | Finite, [0, 1] | `InvalidInput`; q = 0: `NoValue` |

## Handle errors

Use `?` to propagate errors as above; `Error` supports display. Correct the named argument on `InvalidInput`; all inputs must be finite. `NoValue` covers an inverse's infinite endpoint or result overflow; do not substitute zero for it. At p = 0 or q = 1 the inverse returns zero. At x = 0, P = 0 and Q = 1. Treat `NoConvergence` as a failed iteration; include a fallback arm for the non-exhaustive error enum. Underflow rounds a small tail or inverse result, possibly to zero, without an error.

## Interpret accuracy

The [validation report](../validation-report.json) gives these route O worst errors:

| Function | f64 | f32 |
|---|---|---|
| `gamma_p` | 4.995e-1 | 6.068e-1 |
| `gamma_q` | 4.680e0 | 2.042e0 |
| `gamma_p_inv` | 4.819e-1 | 5.689e-2 |
| `gamma_q_inv` | 9.547e-1 | 1.446e-1 |

Values are error divided by `eps * scale`, including input sensitivity, not ULP bounds or full-domain guarantees. See [PLAN.md](../../PLAN.md) for the scale; inverse fixtures exclude a >= 1e5.

## Avoid pitfalls

These functions are regularized, not the unnormalized incomplete gamma integrals. If x represents a physical quantity, divide by its physical scale first; the API takes no units or scale parameter. Compute the desired tail directly; subtraction from one can erase a small probability. `f32` can round an inverse probability to an endpoint; choose `f64` to retain smaller differences.

## Related

[Gamma and derivatives](compute-gamma-and-derivatives.md) gives the complete gamma function. [Error functions](compute-error-functions-and-inverses.md) and [incomplete beta](compute-incomplete-beta-and-inverse.md) offer related integrals. Definitions: [incomplete gamma spec](../../spec/incomplete_gamma.yaml), [inverse spec](../../spec/gamma_inv.yaml).
