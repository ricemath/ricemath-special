# Batch and SIMD candidate review

No current public special function meets the fixed arithmetic sequence rule.
This review covers all 44 public special functions in `src/`, including functions
that are available only by their module path. The decision applies to both `f32`
and `f64`. It follows the current scalar methods over their full supported domains.
No timing measurements were made. This is a method review, not a speed claim.

A candidate must do its main work with a fixed sequence of arithmetic operations.
A polynomial in one branch is not enough when the full method needs a variable
recurrence, a convergence test, or transcendental functions. Exact values at
special inputs do not qualify the general function. The scalar methods and their
operation order must stay intact to preserve their result bits.

| Module | Candidate | Decision and reason |
|---|---|---|
| `gamma` | `gamma` | Leave out. Stirling evaluation needs `powf` and `exp`; recurrence length depends on the input, and reflection needs sine. |
| `gamma` | `ln_gamma` | Leave out. The general method needs logarithms and gamma evaluation; reflection also needs sine. |
| `gamma` | `gamma_sign` | Leave out. Positive inputs return a constant; negative nonintegers use `sin_pi`. There is no substantial fixed arithmetic kernel. |
| `polygamma` | `digamma` | Leave out. The asymptotic formula needs a logarithm, recurrence length depends on the input, and reflection needs sine. |
| `polygamma` | `trigamma` | Leave out. The positive asymptotic branch is a fixed polynomial, but the general method first sums an input-dependent number of recurrence terms. Negative inputs also need sine. |
| `polygamma` | `polygamma` | Leave out. Orders zero and one call digamma and trigamma. Higher orders use an input-dependent recurrence length and order-dependent products. The eight final corrections alone are fixed. |
| `polygamma` | `hurwitz_zeta` | Leave out. Euler-Maclaurin summation uses `powf`, an input-dependent shift, and early returns when a term vanishes or the sum overflows. |
| `polygamma` | `zeta` | Leave out. The nonnegative branch uses the variable power sum. Reflection uses logarithms, sine, gamma, and an exponential. |
| `polygamma` | `zetac` | Leave out. It calls the variable power sum or zeta. |
| `polygamma` | `dilog` | Leave out. The power series stops when the sum no longer changes. Argument reduction can also need logarithms. |
| `polygamma` | `dirichlet_eta` | Leave out. It calls zeta and uses `exp_m1`; the special cases do not replace the general method. |
| `beta` | `beta` | Leave out. It evaluates gamma values or takes an exponential of the log beta formula. |
| `beta` | `ln_beta` | Leave out. The method uses logarithms and log gamma formulas. |
| `gamma_ratio` | `gamma_ratio` | Leave out. It evaluates gamma values or takes an exponential of their logarithmic difference. |
| `gamma_ratio` | `pochhammer` | Leave out. Recurrence length depends on the input; the remaining formula needs logarithms and an exponential. |
| `gamma_ratio` | `binomial` | Leave out. The general method calls beta, with a logarithmic and exponential fallback on underflow. |
| `gamma_ratio` | `ln_binomial` | Leave out. The formula needs a logarithm and log beta. |
| `gamma_ratio` | `ln_pochhammer` | Leave out. The method needs a logarithmic gamma difference and an input-dependent number of logarithmic corrections. |
| `erf` | `erf` | Leave out. The Taylor series has a convergence stop; larger arguments use a continued fraction and an exponential. |
| `erf` | `erfc` | Leave out. It uses the same convergent series or continued fraction and an exponential. |
| `erfcx` | `erfcx` | Leave out. It uses a continued fraction or a convergent series with an exponential. |
| `erfcx` | `dawson` | Leave out. Both series stop on a term test; the small-argument branch also needs an exponential. |
| `erfcx` | `erfi` | Leave out. It calls Dawson and uses exponentials. |
| `erfcx` | `ln_erfc` | Leave out. It calls erf or erfcx and takes a logarithm. |
| `erfcx` | `normal_cdf` | Leave out. Its short arithmetic wrapper calls erfc, which has convergence tests. |
| `erfcx` | `ln_normal_cdf` | Leave out. It calls ln_erfc and uses a logarithm. |
| `erf_inv` | `erf_inv` | Leave out. It uses a bracketed Newton solver with early stopping and forward function calls. |
| `erf_inv` | `erfc_inv` | Leave out. It uses the same solver, with logarithms and exponentials in the tail. |
| `erf_inv` | `normal_quantile` | Leave out. It calls the inverse error functions, so the solver remains the main work. |
| `erf_inv` | `normal_quantile_upper` | Leave out. It calls normal_quantile and retains its solver. |
| `erf_inv` | `ln_normal_quantile` | Leave out. It calls a normal quantile solver or solves a logarithmic tail with Newton steps. |
| `incomplete_gamma` | `gamma_p` | Leave out. It uses a series or continued fraction with convergence tests and a logarithmic and exponential prefactor. |
| `incomplete_gamma` | `gamma_q` | Leave out. It shares the same iterative evaluation as gamma_p. |
| `incomplete_gamma` | `expint_en` | Leave out. The general method uses a convergent series or continued fraction. Order zero still needs an exponential. |
| `incomplete_gamma` | `expint_e1` | Leave out. It calls expint_en with order one. |
| `gamma_inv` | `gamma_p_inv` | Leave out. It searches for a bracket and runs a root solver with convergence tests. |
| `gamma_inv` | `gamma_q_inv` | Leave out. It shares the same bracket search and root solver. |
| `incomplete_beta` | `beta_inc` | Leave out. It uses a continued fraction with a convergence test and a logarithmic and exponential prefactor. |
| `incomplete_beta` | `beta_inc_c` | Leave out. It shares the same continued fraction and prefactor as beta_inc. |
| `incomplete_beta` | `student_t_cdf` | Leave out. Its arithmetic coordinate transform calls incomplete beta. |
| `incomplete_beta` | `f_cdf` | Leave out. Its coordinate transform calls incomplete beta; the transform also has a logarithmic fallback. |
| `incomplete_beta` | `f_sf` | Leave out. It shares the coordinate transform and incomplete beta evaluation of f_cdf. |
| `incomplete_beta` | `binomial_cdf` | Leave out. Interior probabilities call incomplete beta. Constant values outside the support do not qualify the general function. |
| `beta_inc_inv` | `beta_inc_inv` | Leave out. It uses a bracketed root solver with convergence tests, incomplete beta calls, logarithms, and exponentials. |

The `Float` trait exposes primitive operations, not additional special-function
candidates. `VERSION` is a constant. Internal helpers such as `poly` are not public
batch candidates.

The result of this review is the task's permitted no-candidate outcome. There is
no batch API or kernel to validate. Batch lane comparisons and length-error tests
therefore do not apply. Selecting a restricted domain or changing a scalar method
would need a separate task. Neither is part of this review.

## Plain call baseline

Measured at source head `4425903bc43c4f61e6a27a2127ca60a19de8e7de` with
`nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls`.
These three representative scalar entry points cover the gamma, error-function,
and beta families. The repository has no usage telemetry to rank call frequency.
The benchmark has no extra dependency and uses the release profile. It warms up
1,000 calls, then times five repeats of 100,000 calls with `Instant`. Inputs cycle
through 32 exactly representable values from 0.5 through 2.4375; beta's second
argument is 2.5. Inputs and returned `Result` values pass through `black_box`.
Timing includes the loop, input selection, and result handling. Times depend on
load and toolchain; they are a baseline, not a performance guarantee.

| f64 function | Median ns/call | Minimum ns/call | Maximum ns/call |
|---|---:|---:|---:|
| `gamma` | 186.39 | 184.23 | 208.37 |
| `erf` | 554.10 | 535.85 | 676.22 |
| `beta` | 454.57 | 448.54 | 457.88 |

## Bulk calls

One bulk call against a loop of plain calls, for the function `erf`, for 1000 and 100000 rows.
The numbers are the median of seven runs, in ns for each row. The release profile was used. Times
depend on load and toolchain; they are a baseline, not a performance guarantee.

| Rows | Python loop | Python bulk call | Rust loop | Rust bulk call |
|---:|---:|---:|---:|---:|
| 1000 | 5732.08 | 569.62 | 530.69 | 538.34 |
| 100000 | 6031.87 | 555.01 | 548.57 | 550.84 |

Commands:

```text
nice -n 10 cargo bench --offline --locked -j 2 --bench bulk_calls
cargo build --release -p ricemath-special-capi && PYTHONPATH=python python3 benches/bulk_calls.py
```

Statistics in the call (Rust, `erf`, 100000 rows, median of seven runs, ns for each row, same
command): the code of the plain call is not changed by the statistics form. The plain bulk call took
562.60 ns in this run against 550.84 ns in the table above (+2.1 %, inside the 3 % limit, and
the same code). In the same run, a plain bulk call took 583.75 ns, and `call_batch_stats` with a
summary and no stored result column took 600.71 ns (+2.9 %).

Reading the table: in Python the loop costs about ten times more than the bulk call. In Rust the loop has no such cost
and the bulk call equals the loop within noise: `erf` itself takes about 540 ns, so the call
overhead does not show. The same numbers are in `docs/bulk-facts.json`, and
`tools/check_bulk.py` compares its counts with the code. See the
[bulk data guide](guide/bulk-data.md).
