# Methods of src/erf_inv.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. The spec cites the handbook family only; no source text was read.

Shared solver (private): a bracket that holds the root, a start inside it, Newton steps; a step that leaves the bracket, or a derivative that is not finite and nonzero, is replaced by the midpoint; the bracket shrinks at each finite sample. It stops when a step is below 4 EPSILON |x|, or after 100 steps (NoConvergence).

## erf_inv

Calculates x with erf(x) = p, for finite p in [-1, 1]. p = 0 gives 0; p = 1 or -1 gives NoValue (the inverse is infinite); p outside [-1, 1] or not finite gives InvalidInput.

Steps the code does: p < 0 returns -erf_inv(-p). For 0 < p <= 1/2 solve erf(x) = p on the bracket (0, 1) with the shared solver. For p > 1/2 return erfc_inv(1 - p), where 1 - p is exact. Sources named by the spec were not read.

## erfc_inv

Calculates x with erfc(x) = q, for finite q in [0, 2]. q = 1 gives 0; q = 0 or 2 gives NoValue.

Steps the code does: q > 1 returns -erfc_inv(2 - q). For 1/2 <= q < 1 return erf_inv(1 - q) (exact). For 0 < q < 1/2 solve g(x) = erfcx(x) - q exp(x^2) = 0 on the bracket [0, 2 sqrt(-ln q) + 1] with g'(x) = 2 x erfcx(x) - 2/sqrt(pi) - 2 x q exp(x^2). The product q exp(x^2) is used when it is finite; otherwise exp(ln q + x^2) is used so that nothing overflows. Sources named by the spec were not read.

## normal_quantile

Calculates x with Phi(x) = p for the standard normal distribution, p in [0, 1]; p = 0 or 1 gives NoValue.

Steps the code does: p < 1/2 returns -sqrt(2) erfc_inv(2 p); p >= 1/2 returns sqrt(2) erf_inv(2 p - 1). Sources named by the spec were not read.

## normal_quantile_upper

Calculates x with 1 - Phi(x) = q, q in [0, 1].

Steps the code does: it returns -normal_quantile(q), using the symmetry of the normal curve. Sources named by the spec were not read.

## ln_normal_quantile

Calculates x with ln Phi(x) = ln_p, for ln_p in [-MAX, 0]; ln_p = 0 gives NoValue.

Steps the code does: for ln_p > -ln 2 it returns normal_quantile_upper(-expm1(ln_p)). Otherwise p = exp(ln_p); if p is at least the smallest normal number it returns normal_quantile(p). For a smaller p it solves ln Phi(x) - ln_p = 0 with the shared solver on the bracket (-2 s - 1, 0), s = sqrt(-ln_p), start -sqrt(2) s, slope Phi'(x)/Phi(x) = exp(-x^2/2 - ln(2 pi)/2 - ln Phi(x)). An overflow of ln Phi at a sample puts that sample below the root. Sources named by the spec were not read.
