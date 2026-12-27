# Methods of src/gamma_inv.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. The spec cites the handbook family only; no source text was read.

## gamma_p_inv

Calculates x >= 0 with P(a, x) = p, the inverse in x of the regularized lower incomplete gamma function, for a > 0 and p in [0, 1]. p = 0 gives 0; p = 1 gives NoValue (the inverse is infinite). a <= 0, or p outside [0, 1], gives InvalidInput.

Steps the code does: (1) work in f64 with the smaller tail: p <= 1/2 solves P(a, x) = p, else it solves Q(a, x) = 1 - p. (2) Solve in t = ln x for the residual ln(tail(x)) - ln(target), so a tail of 1e-300 keeps its relative accuracy. The bracket starts at x = a (x = 1 for a < 1) and is multiplied or divided by 4 until the residual changes sign (at most 2000 steps, else NoConvergence). (3) Newton steps in t with the derivative of ln-residual taken as x times the density, exp(a t - x - ln Gamma(a) - ln tail); a step that leaves the bracket is replaced by the middle of the bracket in t. A step below 4 EPSILON ends the loop; the last value is corrected by x exp(-step) and kept if its residual is smaller than the best seen. After 200 steps the result is NoConvergence. Sources named by the spec were not read.

## gamma_q_inv

Calculates x >= 0 with Q(a, x) = q, for a > 0 and q in [0, 1]. q = 1 gives 0; q = 0 gives NoValue.

Steps the code does: the same solver as gamma_p_inv with the roles of the tails changed (q <= 1/2 solves Q(a, x) = q, else it solves P(a, x) = 1 - q). Sources named by the spec were not read.
