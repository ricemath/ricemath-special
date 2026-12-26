# Methods of src/incomplete_gamma.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. The spec cites the handbook family only; no source text was read.

Core steps of gamma_p and gamma_q (private, gamma_pq; one run gives both values), for a > 0 and x >= 0 (a <= 0, x < 0 or -0 from a rounded negative gives InvalidInput): x = 0 gives (P, Q) = (0, 1).
- x >= a + 1: pre = exp(a ln x - x - ln Gamma(a)); the continued fraction f = (x + 1 - a) + ... with terms (-j (j - a), x + 2j + 1 - a), at most 200000 steps; Q = pre / f and P = 1 - Q.
- x < a + 1 and a >= 1: pre = exp(a ln x - x - ln Gamma(a + 1)); the series s = 1 + x/(a+1) + x^2/((a+1)(a+2)) + ... stopped after the first added term <= s EPSILON / 4 (NoConvergence after 200000 terms); P = pre s and Q = 1 - P.
- x < a + 1 and a < 1: e = a ln x - ln Gamma(1 + a) (ln_gamma_1p), u = exp(e); r = sum for n >= 1 of (-x)^n / (n! (a + n)) stopped after the first added term with |term| <= |r| EPSILON / 4; P = u (1 + a r) and Q = -expm1(e) - u a r, so neither value cancels for a tiny a.

## gamma_p

Calculates the regularized lower incomplete gamma function P(a, x) = (1/Gamma(a)) int_0^x t^(a-1) e^(-t) dt.

Steps the code does: the first value of the core steps. Sources named by the spec were not read.

## gamma_q

Calculates Q(a, x) = 1 - P(a, x), without cancellation in the upper tail.

Steps the code does: the second value of the core steps. Sources named by the spec were not read.

## expint_en

Calculates the generalized exponential integral E_n(x) = int_1^inf e^(-x t) / t^n dt for whole n from 0 to 1000 (larger n gives InvalidInput) and x >= 0.

Steps the code does: x = 0: the Pole error for n <= 1, else 1/(n - 1). n = 0: e^(-x) / x. 0 < x <= 1: the series E_n(x) = ((-x)^(n-1) / (n-1)!) (-ln x + psi(n)) - sum over k >= 0, k != n - 1, of (-x)^k / (k! (k - n + 1)), with psi(n) = -gamma_E + 1 + ... + 1/(n-1), at most 200 terms, stopped when a term is below EPSILON of the sum (NoConvergence otherwise). x > 1: E_n(x) = e^(-x) / f with the continued fraction f = (x + n) + ... with terms (-j (n + j - 1), x + n + 2j), at most 200000 steps. Sources named by the spec (spec/expint.yaml) were not read.

## expint_e1

Calculates E_1(x) for x >= 0.

Steps the code does: expint_en(1, x); x = 0 gives the Pole error. Sources named by the spec were not read.
