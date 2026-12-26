# Methods of src/struve.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. The spec cites the handbook family only; no source text was read, and mpmath and scipy.special were used for reference values only. These functions stay in docs/missing-citations.txt.

All work is done in f64 and the result is rounded to the type T. Not finite input gives InvalidInput. Shared pieces:
- series(x, order, alt): S = 1 + sum of t_k with t_k = t_(k-1) x^2 / ((2k+1)(2k+1+2 order)) (k from 1; the sign of each t_k is flipped when alt is true), summed in double-double arithmetic (two_sum, two_prod, mul, div), at most 4000 terms; it stops after j > x and a term with |t| <= 1e-34 |S|.
- h_large(x, order) for x > 36: H_v = Y_v + R_v. Y_v is the Bessel function of the second kind from the Hankel expansion (the sums P and Q with the terms a_k / x^k, stopped when a term grows or is below 1e-18, and sqrt(2/(pi x)) (P sin chi + Q cos chi) with chi = x - v pi/2 - pi/4). R_v/pi is the non-oscillating asymptotic series in 1/x^2 with factors Gamma(k + 1/2) / sqrt(pi), stopped when a term grows or is below 1e-18 of the sum.

## struve_h0

Calculates H0(x) = (2/pi) sum for k >= 0 of (-1)^k x^(2k+1) / ((2k+1)!!)^2, the Struve function of order 0. It is odd.

Steps the code does: |x| <= 36: (2 |x| / pi) series(|x|, 0, alternating). |x| > 36: h_large(|x|, 0). The sign of x is copied to the result. An overflow gives NoValue.

## struve_h1

Calculates H1(x), the Struve function of order 1 (even).

Steps the code does: |x| <= 36: (2 x^2 / (3 pi)) series(|x|, 1, alternating). |x| > 36: h_large(|x|, 1). No sign change.

## struve_l0

Calculates L0(x), the modified Struve function of order 0 (odd).

Steps the code does: |x| > 720 gives infinity, which is NoValue. Otherwise (2 |x| / pi) series(|x|, 0, all terms positive), with the sign of x copied.

## struve_l1

Calculates L1(x), the modified Struve function of order 1 (even).

Steps the code does: |x| > 720 gives NoValue. Otherwise (2 x^2 / (3 pi)) series(|x|, 1, all terms positive).

## Uncertainty forms

The _u and _propagate functions use the slopes H0' = 2/pi - H1, H1' = H0 - H1/x (0 at x = 0), L0' = L1 + 2/pi, L1' = L0 - L1/x (0 at x = 0).
