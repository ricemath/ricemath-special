# Distribution functions (Rust): expansion note

Row SPECIAL-DISTRIBUTION-FUNCTIONS-RS. Module `src/distributions.rs`, spec `spec/distributions.yaml`, test
`tests/distributions.rs`, generator `tools/oracle/gen_distributions.py` (table `tests/data/distributions.tsv`).
`capi/` and the language folders are not changed: later tasks for other languages read the signatures below.

## Draft specs and names

The drafts `docs/sverif/proposed/chi2.yaml`, `poisson.yaml`, `student_t_ppf.yaml` and `binomial_sf.yaml` name the same jobs.
The names and argument orders of the drafts are kept: `chi2_cdf` and `chi2_sf` stand for `chi_square_cdf` and
`chi_square_sf` of the task text; `student_t_ppf` stands for `student_t_quantile`; `poisson_cdf`, `poisson_sf` and
`binomial_sf` have the same names. The meaning is the same in every case, except: the draft `poisson` allows `mean = 0`
(this build too) and the draft `binomial_sf` also names `binomial_pmf`, which is not in the task text and is not built.
One spec, `spec/distributions.yaml`, covers the 16 functions. The four draft files were left where they are (a hand
removal of a file was not allowed in the run); the new spec supersedes them.

## New signatures

```rust
pub fn chi2_cdf<T: Float>(x: T, k: T) -> Result<T, Error>;                       // P(k/2, x/2)
pub fn chi2_sf<T: Float>(x: T, k: T) -> Result<T, Error>;                        // Q(k/2, x/2)
pub fn chi_square_quantile<T: Float>(p: T, k: T) -> Result<T, Error>;            // 2 P^-1(k/2, p)
pub fn chi_square_quantile_upper<T: Float>(q: T, k: T) -> Result<T, Error>;      // 2 Q^-1(k/2, q)
pub fn gamma_dist_cdf<T: Float>(x: T, shape: T, scale: T) -> Result<T, Error>;
pub fn gamma_dist_sf<T: Float>(x: T, shape: T, scale: T) -> Result<T, Error>;
pub fn gamma_dist_quantile<T: Float>(p: T, shape: T, scale: T) -> Result<T, Error>;
pub fn poisson_cdf<T: Float>(k: T, mean: T) -> Result<T, Error>;                 // Q(k+1, mean)
pub fn poisson_sf<T: Float>(k: T, mean: T) -> Result<T, Error>;                  // P(k+1, mean)
pub fn student_t_sf<T: Float>(t: T, df: T) -> Result<T, Error>;
pub fn student_t_ppf<T: Float>(p: T, df: T) -> Result<T, Error>;
pub fn student_t_two_sided_quantile<T: Float>(confidence: T, df: T) -> Result<T, Error>;
pub fn f_quantile<T: Float>(p: T, d1: T, d2: T) -> Result<T, Error>;
pub fn f_quantile_upper<T: Float>(q: T, d1: T, d2: T) -> Result<T, Error>;
pub fn binomial_sf<T: Float>(k: T, n: T, p: T) -> Result<T, Error>;              // I_p(k+1, n-k)
pub fn neg_binomial_cdf<T: Float>(k: T, r: T, p: T) -> Result<T, Error>;         // I_p(r, k+1)
```

Units: arguments are plain numbers (no unit) except `x`, `scale` and the gamma quantile, which share one unit.
Errors: `InvalidInput` naming the argument (the shape arguments are checked before the value arguments, in the order of
the table above); `NoValue` for an infinite quantile (`student_t_ppf` at `p = 0` or `1`) or an overflow. No allocation, no work memory.

## Method

All identities are derived from the definitions (citation `read: via`, the task text; no source text was read for
the formulas). The Student t quantile uses the smaller tail `s`: `I_{df/(df+t^2)}(df/2, 1/2) = 2 s` inverted by
`beta_inc_inv`, and when `2 s > 1/2` the complement `I_{t^2/(df+t^2)}(1/2, df/2) = 1 - 2 s`; `df = 1` and `df = 2` use
`cot(pi s)` and `(1 - 2 s)/sqrt(2 s (1 - s))`. The F quantiles pick the coordinate (`y` or `1 - y`) from the side of the
probability so that a small tail keeps its digits. The beta distribution has no new name: `beta_inc`, `beta_inc_c` and
`beta_inc_inv` are its cdf, survival function and quantile.

## Measured accuracy

See the table at the end of this file (filled from the run of `tests/distributions.rs`).

## Left out, with the reason

- `_u` / `_propagate` and `_f32` forms: not added. The cdf and sf functions depend on the shape (`k`, `df`, `d1`, `d2`, ...)
  and the first-order rule needs the derivative in the shape too; the task text names only the density in `x`, and the rule
  table of `uncertain.rs` takes functions of all inputs. The quantiles have no `_u` form (as the task text says). A later
  task can add `_u` with the shape derivative. The generic `T: Float` already serves `f32`.
- `binomial_pmf` (draft): not in the task text.
- Row 5 of the task (the capi and language folders): the next tasks.
