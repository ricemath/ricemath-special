# Methods of src/erf.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml.

## erf

Calculates erf(x) = (2/sqrt(pi)) int_0^x exp(-t^2) dt for finite x.

Steps the code does: for |x| <= 1 the Taylor series x - x^3/3 + x^5/(2! 5) - ... times 2/sqrt(pi): t_0 = x, t_n = -t_(n-1) x^2 / n, add t_n / (2n + 1), stop after the first added term with |term| <= |sum| EPSILON / 4. For |x| > 1: copysign(1 - exp(-x^2) cfx(|x|), x), where cfx is the continued fraction erfcx(x) = (1/sqrt(pi)) / (x + (1/2) / (x + 1 / (x + (3/2) / (x + ...)))), at most 5000 terms (about 190 terms at x = 1, 10 at x = 10). Not finite input gives InvalidInput. Sources named by the spec were not read.

## erfc

Calculates erfc(x) = 1 - erf(x) for finite x without cancellation in the tail.

Steps the code does: |x| <= 1: 1 - series(x) (the series of erf). x > 1: exp(-x^2) cfx(x) with the continued fraction of erf. x < -1: 2 - exp(-x^2) cfx(-x). It underflows to 0 above about x = 26.5 (f64) and x = 10 (f32). Sources named by the spec were not read.

