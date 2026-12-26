# Methods of src/beta.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml.

## beta

Calculates B(a, b) = Gamma(a) Gamma(b) / Gamma(a + b) for a > 0, b > 0.

Steps the code does: swap so that a <= b; c = a + b. If c is below the Gamma limit minus 2 (170 for f64, 34 for f32): gamma_core(a) * (gamma_core(b) / gamma_core(c)). Otherwise exp(ln_beta(a, b)). An overflow gives NoValue; an underflow is returned rounded. Not positive input gives an error. Sources named by the spec (handbook definitions) were not read.

## ln_beta

Calculates ln B(a, b) for a > 0, b > 0.

Steps the code does: swap so that a <= b; c = a + b. c below the limit: ln(gamma_core(a) * (gamma_core(b) / gamma_core(c))). Else if a >= 10: (a - 1/2) (-ln_1p(b/a)) + (b - 1/2) (-ln_1p(a/b)) - ln(c)/2 + ln(sqrt(2 pi)) + S(a) + S(b) - S(c), with S the Stirling correction series (no cancellation of large logarithms). Otherwise ln_gamma_core(a) - L(b, a), with L the log-gamma difference. Sources named by the spec were not read.

