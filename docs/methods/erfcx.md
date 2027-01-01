# Methods of src/erfcx.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. The spec cites the handbook family only; no source text was read.

Two private parts (copies of the parts in src/erf.rs): series(x) is the Taylor series of erf for |x| <= 1 (t_0 = x, t_n = -t_(n-1) x^2 / n, add t_n / (2n + 1), stop after the first added term with |term| <= |sum| EPSILON / 4, times 2/sqrt(pi)); cfx(x) is the continued fraction erfcx(x) = (1/sqrt(pi)) / (x + (1/2) / (x + 1 / (x + (3/2) / (x + ...)))) for x > 1, at most 5000 terms.

## erfcx

Calculates erfcx(x) = exp(x^2) erfc(x) for finite x. Not finite input gives InvalidInput; a result that overflows (below about x = -26.6 for f64, -9.4 for f32) gives NoValue.

Steps the code does: x > 1: cfx(x). -1 <= x <= 1: exp(x^2) (1 - series(x)). x < -1: 2 exp(x^2) - cfx(-x). A continued fraction that does not meet its stop rule in 5000 terms gives NoConvergence. Sources named by the spec were not read.

## dawson

Calculates F(x) = exp(-x^2) int_0^x exp(t^2) dt for finite x.

Steps the code does: for |x| < 6.5, the result is copysign(exp(-x^2) s, x) with the all-positive series s = |x| + |x|^3/3 + |x|^5/(2! 5) + ... (t_0 = |x|, t_n = t_(n-1) x^2 / n, add t_n / (2n + 1), stop after the first added term <= s EPSILON / 4). For |x| >= 6.5 the result is copysign(s / (2 |x|), x) with s = 1 + 1/(2x^2) + 3/(2x^2)^2 + 15/(2x^2)^3 + ... (t_n = t_(n-1) (2n - 1) / (2 x^2)), stopped before the first term that does not fall or after the first added term <= s EPSILON / 4. Sources named by the spec were not read.

## erfi

Calculates erfi(x) = (2/sqrt(pi)) int_0^x exp(t^2) dt = -i erf(i x) for finite x.

Steps the code does: with h = exp(x^2 / 2), the result is ((2/sqrt(pi)) dawson(x) h) h; the exponential is split in two so that it does not overflow before the product with the small Dawson value. An overflow gives NoValue. Sources named by the spec were not read.

## ln_erfc

Calculates ln erfc(x). x = +infinity gives -infinity; other not finite input gives InvalidInput.

Steps the code does: x < 1/2: ln_1p(-erf(x)). x >= 1/2: ln(erfcx(x)) - x^2. Sources named by the spec were not read.

## normal_cdf

Calculates Phi(x) = erfc(-x / sqrt(2)) / 2 for finite x.

Steps the code does: one call of erfc at -x/sqrt(2), times 1/2. Sources named by the spec were not read.

## ln_normal_cdf

Calculates ln Phi(x) for finite x.

For positive x, the code computes log1p(-normal_cdf(-x)): subtracting ln 2 from
ln_erfc(-x/sqrt(2)) would cancel a small logarithm. For nonpositive x it uses
ln_erfc(-x / sqrt(2)) - ln 2 to avoid underflow in the lower tail. This is the
same defining identity, evaluated on the smaller tail; no new source text was read.
