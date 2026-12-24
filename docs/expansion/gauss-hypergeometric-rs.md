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

# Stage 2: confirmed transformations (row SPECIAL-GAUSS-HYPERGEOMETRIC-RS-2)

Test `tests/hyp2f1_transform.rs`, generator `tools/oracle/gen_hyp2f1.py --stage2` (tables
`tests/data/hyp2f1/hyp2f1_transform.tsv` and `hyp2f1_confirm.tsv`). `docs/sources/` holds no copy of DLMF 15.8 (or 15.4,
15.5), so each transformation is way (2): written by the run, confirmed by the generator, source not read.

| Transformation | Choice |
|---|---|
| Euler `F(a,b;c;x) = (1-x)^(c-a-b) F(c-a,c-b;c;x)` | way (2): confirmed with the generator, source not read; 32 points |
| Pfaff `F(a,b;c;x) = (1-x)^(-a) F(a,c-b;c;x/(x-1))` | way (2): confirmed with the generator, source not read; 32 points |
| Pfaff with `a`, `b` swapped `(1-x)^(-b) F(c-a,b;c;x/(x-1))` | way (2): confirmed with the generator, source not read; 32 points |
| `1 - x`, `1/x`, value at `x = 1`, contiguous relations | not used |

The generator checks each identity at 60 digits (agreement to 1e-40) and the test checks the crate at the same points.
The `1 - x` transformation has a limit form for whole `c - a - b`; with no read source it is not used at all, so that case is
"not supported" where the other methods fail. The method is chosen by the least loss bound (series loss plus the error of the
power factor); above 1e-14 the answer is "not supported". The Pfaff forms map `x` in `[-1, 0)` to `[-0.5, 0)`, so `x = -1` works.

## Measured accuracy (stage 2)

Reference set: 3242 points, 6484 rows (both functions), 3200 random points with extra weight near `x = -1` and `x = 0.9`,
42 points at `x = -1`. Result: 6464 rows within 1e-13, 20 rows "not supported" (10 points), worst relative error 1.2e-14.

## Sub-regions that return "not supported"

- R1: `x >= 0.5`, `a b < 0` and `|a| + |b| >= 20`. Reason: the direct series has terms of both signs and loses all digits; Euler and Pfaff do not help, and the `1 - x` form has no read source.
- R2: `x <= -0.95`, `a > 0`, `b > 0` and `a + b >= 20`. Reason: the Pfaff forms still have large terms of one size with alternating signs (loss bound above 1e-14), and the direct series is not used at `|x|` near 1.
- R3: `x > 0.9`, `x < -1` (not a polynomial case). Reason: outside the guaranteed region; no confirmed method.

R1 and R2 are tested by the points of the reference set; R3 by `outside_the_region_is_refused`. The points that this
list does not name are all done within 1e-13 in the tests.
