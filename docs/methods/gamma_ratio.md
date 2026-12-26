# Methods of src/gamma_ratio.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. The spec cites the handbook family only; no source text was read.

Helpers (from src/gamma.rs): gamma_core, ln_gamma_core, shift(x) (the number of steps up to x >= 10, 0 when x >= 10) and ln_gamma_difference(y, n) = ln Gamma(y + n) - ln Gamma(y) for y >= 10, computed as (y - 1/2) ln_1p(n/y) + n (ln(y + n) - 1) + S(y + n) - S(y) with S the Stirling series, so the two large logarithms do not cancel.

## gamma_ratio

Calculates Gamma(a) / Gamma(b) for a > 0 and b > 0 (otherwise InvalidInput). An overflowing result gives NoValue.

Steps the code does: with limit = 170 for f64 (34 for f32), when a < limit and b < limit it returns gamma_core(a) / gamma_core(b). Otherwise it returns exp(ln Gamma(a) - ln Gamma(b)); when both arguments are at least 10 the difference of the logarithms is the ln_gamma_difference of the smaller argument and the gap. Sources named by the spec were not read.

## pochhammer

Calculates the rising factorial (x)_n = Gamma(x + n) / Gamma(x) for x > 0 and real n >= 0. n = 0 gives 1.

Steps the code does: k = shift(x), w = x + n, y = x + k. p = product over i = 1 to k - 1 of (x + i) / (w + i). v = p exp(ln_gamma_difference(y, n)). The result is v (x / w) when k > 0 (the factor for i = 0 is multiplied last so that it does not underflow for a tiny x), else v. Sources named by the spec were not read.

## binomial

Calculates the binomial coefficient C(n, k) = 1 / ((n + 1) B(n - k + 1, k + 1)) for finite n > -1, k > -1, n - k > -1 (otherwise InvalidInput).

Steps the code does: k = 0 or k = n gives 1. Otherwise b = beta(n - k + 1, k + 1) and the result is 1 / ((n + 1) b); when b = 0 it is exp(ln_binomial(n, k)). For whole n in [0, 30] and whole k the result is rounded to the nearest whole number. Sources named by the spec were not read.

## ln_binomial

Calculates ln C(n, k) with the same input rules as binomial.

Steps the code does: k = 0 or k = n gives 0. Otherwise -ln(n + 1) - ln_beta(n - k + 1, k + 1). Sources named by the spec were not read.

## ln_pochhammer

Calculates ln (x)_n for x > 0 and n >= 0; n = 0 gives 0.

Steps the code does: k = shift(x). Start from L = ln_gamma_difference(x + k, n), then for i = 0 to k - 1 subtract ln_1p(n / (x + i)) (when n / (x + i) is not finite, ln(x + i + n) - ln(x + i)). This is ln Gamma(x + n) - ln Gamma(x) with the recurrence of Gamma used down from x + k. Sources named by the spec were not read.
