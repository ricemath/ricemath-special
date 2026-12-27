# Methods of src/polylog.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. DLMF section 25.12 was read through the task text that quotes equations 25.12.10, 25.12.14, 25.12.15 and 25.12.16; the page itself was not opened. The expansions below are derived in the code from these definitions; no other source was read.

Shared pieces: series(sigma, z) = sum of z^n / n^sigma for n = 1 to 1000, stopped when a term no longer changes the sum (NoConvergence after 1000 terms); a check on cancellation (largest term against the sum) gives NoValue "not supported" when digits are lost. polylog_log_form(sigma, mu) is Li_sigma(e^mu) for -ln 2 <= mu <= 0 as the sum of zeta(sigma - k) mu^k / k! for k up to 79 (stopped after two terms of size at most EPSILON/2 of the sum), plus Gamma(1 - sigma) (-mu)^(sigma - 1) when sigma is not a whole number; for a whole sigma = m >= 3 the term k = m - 1 is mu^(m-1)/(m-1)! (H_(m-1) - ln(-mu)). A non-whole sigma within 0.01 of a whole number gives NoValue. polylog_negative_integer(n, x) is Li_(-n)(x) = x A_n(x) / (1 - x)^(n+1) with the Eulerian polynomial A_n (rows for n up to 15), and for |x| > 1 it uses Li_(-n)(x) = (-1)^(n+1) Li_(-n)(1/x). tanh_sinh is a fixed tanh-sinh quadrature with step halving until two levels agree to 64 EPSILON.

## polylog

Calculates Li_s(x) = sum for n >= 1 of x^n / n^s for real s and real x <= 1. Not finite input and x > 1 give InvalidInput; x = 1 gives zeta(s) for s > 1 and InvalidInput otherwise.

Steps the code does: x = 0 gives 0; x = -1 gives -eta(s) (the Dirichlet eta function). A whole s: s = 1 gives -ln(1 - x), s = 0 gives x / (1 - x), s from -15 to -1 gives polylog_negative_integer, s = 2 with x > 1/2 calls dilog. Then |x| <= 1/2 uses series. 1/2 < x < 1 uses polylog_log_form(s, ln x). x < -1/2 with s > 0 gives -fermi_dirac(s - 1, ln(-x)). For -1 <= x < -1/2 and s <= 0 not whole: the series in mu = ln(-x), Li_s(-e^mu) = -sum eta(s - k) mu^k / k!, and if that fails, the duplication formula Li_s(-y) = 2^(1-s) Li_s(y^2) - Li_s(y). All other cases (for example whole s <= 0 below -15 or x < -1 with s <= 0) give NoValue "not supported". Sources: equation 25.12.10 (definition); the expansions are derived in the code.

## fermi_dirac

Calculates F_s(x) = 1/Gamma(s+1) integral_0^inf t^s / (e^(t-x) + 1) dt for s > -1 (s <= -1 gives InvalidInput) and finite x. The factor 1/Gamma(s+1) is part of the value; F_s(x) = -Li_(s+1)(-e^x).

Steps the code does: x <= -ln 2: -series(s + 1, -e^x). Larger x: the integral by tanh-sinh quadrature. On [0, 1] the integrand t^s (g(t) - g(0)) with g(t) = 1/(e^(t-x) + 1) is integrated and g(0)/(s+1) is added by hand; from 1 to x - 12 in geometric pieces (factor 4) in t; around the knee t = x in pieces of length 4 in v = t - x; above x in pieces of doubling length up to x + 45 + 4 max(s, 0). The sum is divided by Gamma(s + 1). A quadrature that does not settle gives NoConvergence. Sources: equations 25.12.14 and 25.12.16.

## bose_einstein

Calculates G_s(x) = 1/Gamma(s+1) integral_0^inf t^s / (e^(t-x) - 1) dt = Li_(s+1)(e^x) for s > -1 and x <= 0 (other input gives InvalidInput; x = 0 gives zeta(s + 1) for s > 0 and InvalidInput otherwise).

Steps the code does: x <= -ln 2: series(s + 1, e^x). Otherwise polylog_log_form(s + 1, x). Sources: equations 25.12.15 and 25.12.16.
