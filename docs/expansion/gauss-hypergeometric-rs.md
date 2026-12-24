# Gauss hypergeometric function (Rust): expansion note, stage 1

Row SPECIAL-GAUSS-HYPERGEOMETRIC-RS-1. Module `src/hyp2f1.rs`, spec `spec/hyp2f1.yaml`, test `tests/hyp2f1_core.rs`,
generator `tools/oracle/gen_hyp2f1.py` (table `tests/data/hyp2f1/hyp2f1_core.tsv`). `capi/` and the other language folders are
not changed. Stage 2 adds the transformations near `|x| = 1`; stage 3 adds the uncertainty form.

## Draft specs

`docs/sverif/expansion.md` row 14 names `hyp2f1(a, b, c, x)` (real): the same job and the same name as this text.
`docs/sverif/proposed/` holds no draft of it (only `binomial_sf`, `chi2`, `logistic`, `poisson`, `student_t_ppf`), so there is
nothing to move into `spec/`; the spec `spec/hyp2f1.yaml` is new. `hyp2f1_regularized` has no draft.

## New signatures

```rust
pub fn hyp2f1<T: Float>(a: T, b: T, c: T, x: T) -> Result<T, Error>;              // F(a, b; c; x)
pub fn hyp2f1_regularized<T: Float>(a: T, b: T, c: T, x: T) -> Result<T, Error>;  // F / Gamma(c)
```

No unit. No allocation and no work memory. Errors: `InvalidInput` (`"a"`, `"b"`, `"c"`, `"x"` not finite; `"c"` within 1e-9 of
`0, -1, -2, ...`); `NoValue { reason: "not supported" }` where the direct series cannot give the tolerance.

## Method

Definitions of NIST DLMF 15.2.1 and 15.2.2 (as quoted in the task text; the DLMF page was not opened, citation `read: via`).
The terms follow `t(s+1) = t(s) (a+s)(b+s) x / ((c+s)(s+1))` and are summed in a private double-double type (error about 1e-32
per term). The sum of the absolute terms over the size of the sum, times the number of steps, bounds the relative error; above
1e-15 the function returns "not supported". The series stops when a bound of the tail is below 1e-19 of the sum, and is limited
to 20000 steps. For `a` or `b` a whole number `<= 0` the finite sum is used for every `x`. No transformation, no value at
`x = 1` and no contiguous relation is used. mpmath is the oracle only; no library code was read.

## Measured accuracy (stage 1)

Table: 3333 points, 6666 rows (both functions), 3200 random points over `-1 <= x <= 0.9`, `|a|, |b| <= 30`,
`1e-3 <= |c| <= 60`, 3 spot points and 130 polynomial points at `x` from -5 to 10.

| Kind | Within 1e-13 | Not supported | Worst relative error |
|---|---|---|---|
| region | 5998 rows | 408 rows | 1.2e-14 |
| polynomial | 260 rows | 0 rows | 2.5e-15 |

The refused points are those with a large cancellation (the loss bound above 1e-15) or with `x` near -1 where the series does
not converge in 20000 steps.

## Region that still returns "not supported"

`x > 0.9` and `x <= -1` (except the polynomial case), and the points with a large cancellation in the series. Stage 2 covers them
with transformations. `c` at `0, -1, -2, ...` is an invalid input in the regularized form too; the limit there is not done.
