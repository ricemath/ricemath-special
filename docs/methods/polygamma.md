# Methods of src/polygamma.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. The spec cites the handbook family only; no source text was read.

Shared pieces: XS = 10, n = shift(x) (steps up to z = x + n >= 10), the generated tables DIGAMMA_ASYMPTOTIC and TRIGAMMA_ASYMPTOTIC (Bernoulli-number coefficients), sin_pi and cos_pi of src/gamma.rs. Poles (0 and the negative integers) give the Pole error; not finite input gives InvalidInput; an overflow gives NoValue.

## digamma

Calculates psi(x) = d/dx ln Gamma(x) for finite x that is not a pole.

Steps the code does: x < 0: psi(1 - x) - pi cos_pi(x) / sin_pi(x). x > 0: s = sum of 1 / (x + i) for i = 0 to n - 1, z = x + n, r = 1 / z^2, and psi = ln z - 0.5 / z - r poly(DIGAMMA_ASYMPTOTIC, r) - s. Sources named by the spec were not read.

## trigamma

Calculates psi'(x), the derivative of digamma.

Steps the code does: x < 0: -psi'(1 - x) + pi^2 / sin_pi(x)^2. x > 0: s = sum of u u with u = 1 / (x + i) for i = 0 to n - 1 (not 1 / powf(2), so a tiny x overflows to infinity, then NoValue); u = 1 / z; psi' = u + 0.5 u u + u r poly(TRIGAMMA_ASYMPTOTIC, r) + s with r = 1 / z^2. Sources named by the spec were not read.

## polygamma

Calculates psi^(n)(x) for whole n from 0 to 64 (larger n gives InvalidInput) and x > 0 (x < 0 gives InvalidInput, a pole gives Pole).

Steps the code does: n = 0 calls digamma and n = 1 calls trigamma. Otherwise the sum of n! u^(n+1) with u = 1 / (x + i), taken while x + i < 10 + n, with n! u^(n+1) built as a product of scaled factors so the factorial does not overflow. At the end point u = 1 / (x + steps), base = (n-1)! u^n and the asymptotic part base + (1/2) base n u + sum for j = 1 to 8 of B_2j term_j (term_j from the product of (n + 2j - 2) u / (2j - 1) and (n + 2j - 1) u / (2j)), using the TRIGAMMA_ASYMPTOTIC table. The result is (-1)^(n+1) times the sum of the two parts. Sources named by the spec were not read.

## hurwitz_zeta

Calculates zeta(s, q) = sum for k >= 0 of (q + k)^(-s) for finite s > 1 and q > 0 (otherwise InvalidInput).

Steps the code does: the Euler-Maclaurin sum zeta_sum(s, q): add (q + k)^(-s) for k = 0, 1, ... while q + k < 10 + s (stop early if the sum is not finite or a term is 0); with z = q + N add z^(1-s) / (s - 1) + z^(-s) / 2 and eight correction terms B_2j-weighted, term_1 = z^(-s) s / (2 z), each next term multiplied by (s + 2j - 1)(s + 2j) / (z^2 (2j + 1)(2j + 2)). Sources named by the spec were not read.

## zeta

Calculates the Riemann zeta function zeta(s) for finite s != 1 (s = 1 gives the Pole error).

Steps the code does: s >= 0: zeta_sum(s, 1) with the pole distance s - 1 (this includes 0 <= s < 1). s < 0: |s| < EPSILON gives -1/2; an even negative integer gives 0; otherwise the reflection zeta(s) = 2^s pi^(s-1) sin(pi s / 2) Gamma(1 - s) zeta(1 - s), computed as the sign of sin_pi(s/2) times exp(s ln 2 + (s - 1) ln pi + ln|sin_pi(s/2)| + ln Gamma(1 - s) + ln zeta(1 - s)). Sources named by the spec were not read.

## zetac

Calculates zeta(s) - 1 for finite s.

Steps the code does: s >= 2: zeta_sum(s, 2), that is the sum from k = 2 (no cancellation). s < 2: zeta(s) - 1. Sources named by the spec were not read.

## dilog

Calculates the dilogarithm Li_2(x) = sum x^n / n^2 for finite x <= 1 (x > 1 gives InvalidInput).

Steps the code does: x = 1 gives pi^2/6. x < -1: -pi^2/6 - (ln(-x))^2 / 2 - Li_2(1/x). -1 <= x < -1/2: -Li_2(x / (x - 1)) - (ln_1p(-x))^2 / 2. 1/2 < x < 1: pi^2/6 - ln x ln_1p(-x) - Li_2(1 - x). |x| <= 1/2 (and -1/2 <= x): the series, at most 128 terms, stopped when a term no longer changes the sum. Sources named by the spec were not read.

## dirichlet_eta

Calculates eta(s) = (1 - 2^(1-s)) zeta(s) for finite s.

Steps the code does: s = 1 gives ln 2. Otherwise z = zeta(s); z = 0 gives 0; the result is -expm1((1 - s) ln 2) z. Sources named by the spec were not read.
