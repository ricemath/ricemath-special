# Compute error functions, their inverses and Dawson's integral

Compute erf, the complementary error function erfc, its scaled form erfcx, inverse error functions and Dawson's integral with dimensionless inputs and outputs.
Use `erfc` directly for a small positive tail and `erfcx` for exp(x²) erfc(x).
Methods use Taylor series, continued fractions, Dawson's series and asymptotic expansion, and bracketed Newton steps for inverses.

## Compute a tail and recover its argument

Run this body inside `fn main() -> Result<(), ricemath_special::Error>`.

```rust
use ricemath_special::{Error, dawson, erf, erf_inv, erfc, erfc_inv, erfcx};
let x = 0.5_f64; // Dimensionless argument.
let (p, q) = (erf(x)?, erfc(x)?);
println!("x={x}, erf={p}, erfc={q}, erfcx={}", erfcx(x)?);
println!(
    "Dawson={}, erf inverse={}, erfc inverse={}",
    dawson(x)?,
    erf_inv(p)?,
    erfc_inv(q)?
);
assert!(erf_inv(p)? > 0.0 && erfc_inv(q)? > 0.0);
assert!(matches!(erf_inv(1.0_f64), Err(Error::NoValue { .. })));
Ok::<(), Error>(())
```

## Check inputs

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `x`: `erf`, `erfc`, `erfcx`, `dawson` | Dimensionless | Finite real | `InvalidInput` |
| `p`: `erf_inv` | Dimensionless | Finite, [-1, 1]; finite result only inside | `InvalidInput`; endpoints: `NoValue` |
| `q`: `erfc_inv` | Dimensionless | Finite, [0, 2]; finite result only inside | `InvalidInput`; endpoints: `NoValue` |

## Handle errors

Propagate errors with `?` as above, or display them to the caller.
Correct the named argument on `InvalidInput`; infinite arguments are rejected even where limits exist.
On `NoValue`, check inverse endpoints or negative-argument `erfcx` overflow.
The erfcx spec places overflow below about -26.6 for `f64`, -9.4 for `f32`.
Treat `NoConvergence` as failure; include a fallback arm when matching the non-exhaustive error enum.
Underflow, including a positive erfc tail rounded to zero, is not an error.

## Interpret accuracy

The [validation report](../validation-report.json) gives these route O worst errors:

| Function | f64 | f32 |
|---|---|---|
| `erf` | 4.618e-1 | 4.876e-1 |
| `erfc` | 9.727e-1 | 1.072e0 |
| `erfcx` | 1.876e0 | 2.130e0 |
| `erf_inv` | 7.138e-1 | 4.487e-1 |
| `erfc_inv` | 1.992e0 | 4.237e-1 |
| `dawson` | 1.630e0 | 7.582e-1 |

Values are error divided by `eps * scale`, including input sensitivity, not ULP bounds or full-domain guarantees.
See [PLAN.md](../../PLAN.md) for the scale and validation limits.

## Avoid pitfalls

These are dimensionless special functions; convert physical variables to the required dimensionless argument first.
Do not form a small tail as `1 - erf(x)`; subtraction can lose it. Do not build erfcx by multiplying an overflowing exponential.
`f32` can round inverse inputs to endpoints; keep tail probabilities in `f64` when needed.
Dawson's integral is exp(-x²) integral from zero to x of exp(t²) dt, not erf.

## Related

[Incomplete gamma and inverses](compute-incomplete-gamma-and-inverses.md) provides other tail functions.
Definitions: [erf](../../spec/erf.yaml), [inverse erf](../../spec/erf_inv.yaml), [erfcx](../../spec/erfcx.yaml), [Dawson](../../spec/dawson.yaml).
