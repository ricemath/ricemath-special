# Gauss hypergeometric function (Rust): expansion note, stage 1

Row SPECIAL-GAUSS-HYPERGEOMETRIC-RS-1. Module `src/hyp2f1.rs`, spec `spec/hyp2f1.yaml`, test `tests/hyp2f1_core.rs`,
generator `tools/oracle/gen_hyp2f1.py` (table `tests/data/hyp2f1/hyp2f1_core.tsv`). `capi/` and the other language folders are
not changed. Stage 2 (row SPECIAL-GAUSS-HYPERGEOMETRIC-RS-2) adds the transformations near `|x| = 1`, the generator `tools/oracle/gen_hyp2f1_transform.py` (tables `tests/data/hyp2f1/hyp2f1_transform.tsv` and `hyp2f1_confirm.tsv`) and the test `tests/hyp2f1_transform.rs`; stage 3 adds the uncertainty form.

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

## Stage 2: transformations

`docs/sources/` holds no copy of DLMF 15.8 (it holds only `ci-template`). Way (2) of the task is used for each transformation: it
was written by the run and is confirmed with the generator, source not read. The citation in `spec/hyp2f1.yaml` is `read: via`
(the task text names section 15.8), locator `missing`.

| Transformation | Use | Confirmation |
|---|---|---|
| `pfaff`: `F(a,b;c;x) = (1-x)^(-a) F(a,c-b;c;x/(x-1))` | `-1 <= x < 0`; the argument becomes `0 < z <= 1/2`; the two choices (`a` or `b` first) are both tried | confirmed with the generator, source not read: 40 points, mpmath at 50 digits, relative difference below 1e-40, then the crate value against mpmath at 60 digits (test `transformations_are_confirmed` in `src/hyp2f1.rs`) |
| `one_minus`: two terms with `G(c)G(d)/(G(c-a)G(c-b))` and `(1-x)^d G(c)G(-d)/(G(a)G(b))`, `d = c-a-b`, series in `1-x` | `0.3 <= x <= 0.9` | confirmed with the generator, source not read: 40 points, same checks and test |

The direct series is tried too. Each method gives an error bound (the series loss, plus the error of the powers and of the gamma
values through `ln_gamma`, plus the rounding of the arguments `c-a`, `c-b`, `d`); the method with the smallest bound is used, and
the result is accepted when the bound is at most `1e-15` (direct series) or `2e-14` (transformation). The parameters of a
transformed series are kept in double-double, so `c-b` and `1-x` are exact. No value at `x = 1` and no contiguous relation is used.
When `d` is within 1e-9 of a whole number, the `1 - x` form is the limit form: it is not done, and the point is "not supported"
unless another method reaches the tolerance. `c-a` or `c-b` a whole number `<= 0` is refused in the `1 - x` form too.

## Measured accuracy (stage 2)

Table `hyp2f1_transform.tsv`: 3263 points, 6526 rows (both functions): 3203 random points over `-1 <= x <= 0.9`, `|a|, |b| <= 30`,
`1e-3 <= |c| <= 60` (30% with `x` in `[-1, -0.5]`, 40% with `x` in `[0.5, 0.9]`), the spot point `(1, 2, 3, -1)` and 60 points with
`c-a-b` a whole number. Result: 6428 rows within relative 1e-13, 98 rows "not supported", worst relative error 3.2e-15 (at
`hyp2f1_regularized(27.8144, 16.3877, -0.002277, -0.7346)`). Stage 1 had 408 refused rows on its own table. The spot value
`hyp2f1(1, 2, 3, -1)` agrees with 0.61370563888010938 (mpmath).

## Region that still returns "not supported"

Outside `-1 <= x <= 0.9` (except the polynomial case), and these sub-regions of it. The test `refused_sub_regions_are_listed` puts
each refused reference point into one of them (each row of the test table has a class and the reason below).

| Sub-region | Condition | Reason |
|---|---|---|
| L1 | `c-a-b` a whole number (within 1e-9) and the direct series too slow or too lossy | the limit form of the `1 - x` transformation was not read and is not written; 3 hand points in the test, none in the random table |
| L2 | `0 < dist(c-a-b, whole) < 0.05` and `x > 0.3` | the two terms of the `1 - x` form cancel each other near the limit and the error bound is above 2e-14 (4 points) |
| R1 | `x > 0.3`, `max(abs(a), abs(b)) >= 3`, not L1 or L2 | large parameters of opposite sign: the direct series loses the digits by cancellation at `x` up to 0.9 and the gamma values of the `1 - x` form have an error bound above 2e-14 (44 points) |
| R2 | `x <= 0.3`, `max(abs(a), abs(b)) >= 10` | large `a` and `b` of the same sign at `x` near -1: neither the direct series nor the `x/(x-1)` form has a bound below the limit (1 point) |

`c` at `0, -1, -2, ...` is an invalid input in the regularized form too; the limit there is not done.

## Languages

The functions of this note are in the C library, C#, Java, Python (ctypes and pyo3), MATLAB/Octave and Go (a native port: plain forms only, no `_u`, `_propagate` or `_f32`). Ada, JavaScript (`wasm/`), the Excel add-in, Perl, R, Fortran, COBOL and the Excel XLL do not have them yet (a later row). See `docs/pages/functions.md`.
