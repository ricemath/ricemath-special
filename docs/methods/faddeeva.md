# Methods of src/faddeeva.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. The method is derived from the definition w(z) = exp(-z^2) erfc(-i z); no paper and no library code was read, so no work is read and the functions stay in the gap list.

A complex number is a pair (re, im). The work is done in f64; the result is rounded to the type. Not finite input gives InvalidInput; a result that is not finite gives NoValue.

Core steps (private, for z = x + i y with y >= 0): y = 0: w(x) = exp(-x^2) + 2 i dawson(x)/sqrt(pi). |z| >= 1e9: w = i / (sqrt(pi) z). y >= 1 and |z| >= 5: the Laplace continued fraction w(z) = (i/sqrt(pi)) / (z - (1/2) / (z - 1 / (z - (3/2) / ...))), 80 levels from the inside. Otherwise the trapezoidal rule with pole correction: with step h = 0.3, t_n = n h, q = exp(2 pi i z / h), w(z) = (i h / pi) sum_n exp(-t_n^2) / (z - t_n) - 2 exp(-z^2) q / (1 - q), summed to |t| = 6.6 (n up to 22). Close to a node the node term and the correction nearly cancel, so they are added as (i h / pi) exp(-t^2) (z + t) g(u) + exp(-z^2) B(s), with u = (z - t)(z + t), g(u) = (1 - exp(-u)) / u, s = 2 pi i (z - t) / h, B(s) = -2 (1/expm1(-s) + 1/s), both with series for small arguments. For y < 0: w(z) = 2 exp(-z^2) - w(-z); NoValue when y^2 - x^2 > 709.

## faddeeva_w

Calculates w(z) = exp(-z^2) erfc(-i z) for z = re + i im, and returns (Re w, Im w).

Steps the code does: the core steps above on the pair (re, im). Sources: the trapezoidal rule and the Laplace continued fraction were named by method only; nothing was read.

## erf_complex

Calculates erf(z) for complex z.

Steps the code does: Re z < 0 returns -erf(-z). For |z| < 1 the Maclaurin series (2/sqrt(pi)) sum (-1)^n z^(2n+1) / (n! (2n+1)), at most 79 terms after the first, stopped when a term is below 1e-18 of the sum. Otherwise 1 - erfc(z), with erfc(z) = exp(-z^2) w(i z). NoValue when y^2 - x^2 > 709. Sources: none read.

## erfc_complex

Calculates erfc(z) for complex z.

Steps the code does: Re z < 0 returns 2 - erfc(-z). For |z| < 1 it returns 1 - erf(z) with the series above. Otherwise exp(-z^2) w(i z) (NoValue when y^2 - x^2 > 709). Sources: none read.

## erfi_complex

Calculates erfi(z) = -i erf(i z) for complex z.

Steps the code does: it computes e = erf(-y + i x) = erf(i z) with the erf steps above and returns (Im e, -Re e). Sources: none read.

## voigt_profile

Calculates the Voigt profile V(x; sigma, gamma): a Gaussian of standard deviation sigma convolved with a Lorentz profile of half width gamma, area 1. x is finite; sigma and gamma are finite and at least 0, not both 0 (NoValue).

Steps the code does: with z = (x + i gamma) / (sigma sqrt(2)), V = Re w(z) / (sigma sqrt(2 pi)). When sigma = 0, or |x| + gamma >= 2e9 sigma, the Lorentz profile gamma / (pi (x^2 + gamma^2)) is used, scaled by m = max(|x|, gamma) to avoid overflow. gamma = 0 goes through the same formula and gives the Gaussian. Sources: none read.

## voigt_profile_dx

Calculates dV/dx.

Steps the code does: w'(z) = -2 z w(z) + 2 i / sqrt(pi); dV/dx = Re w' / (2 sigma^2 sqrt(pi)). The Lorentz branch uses -2 xs gs / (pi m^2 d^2) with xs = x/m, gs = gamma/m, d = xs^2 + gs^2. Sources: none read.

## voigt_profile_dsigma

Calculates dV/dsigma.

Steps the code does: dV/dsigma = -(V + Re(z w') / (sigma sqrt(2 pi))) / sigma, with Re(z w') = zx Re w' - zy Im w'. The Lorentz branch returns sigma times gs (6 xs^2 - 2 gs^2) / (pi m^3 d^3), the leading term of the expansion in sigma. Sources: none read.

## voigt_profile_dgamma

Calculates dV/dgamma.

Steps the code does: dV/dgamma = -Im w' / (2 sigma^2 sqrt(pi)). The Lorentz branch uses (xs^2 - gs^2) / (pi m^2 d^2). Sources: none read.
