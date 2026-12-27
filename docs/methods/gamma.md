# Methods of src/gamma.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. The spec cites the handbook family only; no source text was read.

Shared steps (private): XS = 10. For x >= XS, Stirling: ln Gamma(x) = x (ln x - 1) - ln(x)/2 + ln sqrt(2 pi) + S(x), with S(x) the series sum of STIRLING[k-1] / x^(2k-1) for k = 1 to 8 (generated constants, B_2k / (2k (2k - 1))); Gamma(x) = h exp(-x) h sqrt(2 pi) exp(S(x)) with h = x^((x - 1/2)/2), so the parts stay in range up to the overflow. For 0 < x < XS the recurrence up: Gamma(x) = Gamma(x + n) / (x (x+1) ... (x+n-1)) with the smallest n that gives x + n >= XS. For x < 0 the reflection Gamma(x) = pi / (sin_pi(x) Gamma(1 - x)); when Gamma(1 - x) overflows, |Gamma(x)| = exp(ln pi - ln|sin_pi(x)| - ln Gamma(1 - x)). sin_pi(x) = sin(pi r) with the exact reduction r = x - 2 round(x/2) to [-1/2, 1/2], so the zeros at the integers are exact. Poles: 0 and the negative integers give Pole.

## gamma

Calculates Gamma(x) for finite x. A pole gives the Pole error; a result above the range of the type (above 171.62 for f64, 35.04 for f32) gives NoValue.

Steps the code does: the shared steps for Gamma. Sources named by the spec were not read.

## ln_gamma

Calculates ln |Gamma(x)| for finite x; a pole gives Pole.

Steps the code does: x >= 10: Stirling. 0 < x < EPSILON: -ln x - gamma_E x. Near the zeros (|x - 1| <= 1/4 and |x - 2| <= 1/4): the function ln_gamma_1p. Other 0 < x < 10: ln(Gamma(x)). x < 0: the reflection ln pi - ln|sin_pi(x)| - ln Gamma(1 - x). Sources named by the spec were not read.

## gamma_sign

Calculates the sign of Gamma(x) as +1 or -1, for finite x that is not a pole.

Steps the code does: +1 when x > 0 or sin_pi(x) > 0, else -1. Sources named by the spec were not read.
