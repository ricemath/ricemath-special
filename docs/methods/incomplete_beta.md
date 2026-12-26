# Methods of src/incomplete_beta.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. The spec cites the handbook family only; no source text was read.

Core steps (private, beta_inc_parts), for a > 0, b > 0, 0 <= x <= 1 (otherwise InvalidInput): x = 0 gives I = 0 and x = 1 gives I = 1; a = b with x = 1/2 gives exactly 1/2. lnb = ln Gamma(a) + ln Gamma(b) - ln Gamma(a + b). When x < (a + 1) / (a + b + 2) there is no swap: pre = exp(a ln x + b ln_1p(-x) - lnb - ln a) with (p, q, y) = (a, b, x). Otherwise the symmetry I_x(a, b) = 1 - I_(1-x)(b, a) is used: pre = exp(b ln_1p(-x) + a ln x - lnb - ln b) with (p, q, y) = (b, a, 1 - x) (ln x and ln_1p(-x) of the exact x). The continued fraction f = 1 / (1 + d_1 / (1 + d_2 / (1 + ...))), at most 200000 steps, has d_(2m+1) = -(p + m)(p + q + m) y / ((p + 2m)(p + 2m + 1)) and d_(2m) = m (q - m) y / ((p + 2m - 1)(p + 2m)). v = pre / f. The pair (v, swap) is returned; the value is v (no swap) or 1 - v (swap).

## beta_inc

Calculates the regularized incomplete beta function I_x(a, b) = (1 / B(a, b)) int_0^x t^(a-1) (1-t)^(b-1) dt.

Steps the code does: the core steps, then v for no swap and 1 - v for a swap. Sources named by the spec were not read.

## beta_inc_c

Calculates the complement 1 - I_x(a, b) without cancellation in the upper tail.

Steps the code does: the core steps, then 1 - v for no swap and v for a swap. x = 0 gives 1; x = 1 gives 0. Sources named by the spec were not read.

## student_t_cdf

Calculates the cumulative distribution function of Student's t with df > 0 degrees of freedom at finite t.

Steps the code does: s = |t| / sqrt(df). For s < 1, with r = s^2, h = beta_inc_c(1/2, df/2, r / (1 + r)) / 2. For s >= 1, with r = (1/s)^2, h = beta_inc(df/2, 1/2, r / (1 + r)) / 2. The result is h for t <= 0 and 1 - h for t > 0. Sources named by the spec were not read.

## f_cdf

Calculates the cumulative distribution function of the F distribution with d1 > 0 and d2 > 0 degrees of freedom at x >= 0.

Steps the code does: r = d1 x / d2 (as d1 / (d2 / x) for x > 1; through exponentials of logarithms when r under- or overflows). If r > 1 then r = 1/r and the roles are swapped. z = r / (1 + r), a = d1/2, b = d2/2. No swap: beta_inc(a, b, z). Swap: beta_inc_c(b, a, z). Sources named by the spec were not read.

## f_sf

Calculates the survival function 1 - F(x) of the F distribution.

Steps the code does: the same coordinates as f_cdf; no swap: beta_inc_c(a, b, z); swap: beta_inc(b, a, z). Sources named by the spec were not read.

## binomial_cdf

Calculates P(X <= k) for the binomial distribution with whole n >= 0 trials and probability p in [0, 1]; k must be a whole number (InvalidInput otherwise).

Steps the code does: k < 0 gives 0; k >= n gives 1; otherwise beta_inc_c(k + 1, n - k, p). Sources named by the spec were not read.
