# Methods of src/stable.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. Every formula here is a definition or algebra (for example ln(1 + e^x) = x + ln(1 + e^-x) and cos x - 1 = -2 sin^2(x/2)) derived in the code, so the entries are of kind derived and name no work. The switch points were chosen by a test against the mpmath values of tools/oracle/gen_stable.py. The spec states that no text of another library was read. A function with a limited argument gives InvalidInput outside the limit and for NaN; a function without a limit gives NaN for NaN. The words ln_1p and exp_m1 mean ln(1 + x) and e^x - 1 computed without the loss of digits near 0.

## log1pexp

Calculates ln(1 + e^x) for any x. Steps the code does: x > 0: x + ln_1p(e^-x). Otherwise ln_1p(e^x).

## log1mexp

Calculates ln(1 - e^x) for x <= 0 (x > 0 or NaN gives InvalidInput). Steps the code does: x = 0 gives -infinity. x > -ln 2: ln(-exp_m1(x)). Otherwise ln_1p(-e^x).

## logaddexp

Calculates ln(e^a + e^b). Steps the code does: NaN in gives NaN; a = b gives a + ln 2 (this covers equal infinities); otherwise max(a, b) + log1pexp(-|a - b|).

## logsubexp

Calculates ln(e^a - e^b) for a >= b. NaN or b > a gives InvalidInput; a = b = +infinity gives InvalidInput; a = b otherwise gives -infinity; b = -infinity gives a. Otherwise a + log1mexp(b - a).

## logsumexp

Calculates ln of the sum of e^(x_i) for a slice. Steps the code does: any NaN gives NaN; m is the largest element (first index kept); if m is not finite m is returned (an empty slice gives -infinity); otherwise m + ln_1p(sum over the other elements of e^(x_i - m)).

## logsumexp_weighted

Calculates the pair (ln |sum w_i e^(x_i)|, sign) for two slices. Different lengths or a NaN in xs or weights give InvalidInput. Steps the code does: m is the largest x_i with w_i not 0; no such element gives (-infinity, 0). s = sum w_i e^(x_i - m) (if m = +infinity, s is the sum of the weights where x_i = m). s = 0 gives (-infinity, 0); m = +infinity gives (m, sign of s); otherwise (m + ln |s|, sign of s).

## logit

Calculates ln(p / (1 - p)) for p in [0, 1] (other or NaN gives InvalidInput; 0 gives -infinity, 1 gives +infinity). Steps the code does: for 1/4 <= p <= 3/4, ln_1p((2p - 1) / (1 - p)); otherwise ln(p / (1 - p)).

## expit

Calculates 1 / (1 + e^-x). Steps the code does: x >= 0: 1 / (1 + e^-x). x < 0: e^x / (1 + e^x), so that the exponential never overflows.

## log_expit

Calculates ln(1 / (1 + e^-x)). Steps the code does: -log1pexp(-x).

## xlogy

Calculates x ln y with 0 for x = 0 (also when y is 0 or negative). NaN in gives NaN. Otherwise x ln y.

## xlog1py

Calculates x ln(1 + y) with 0 for x = 0. NaN in gives NaN. Otherwise x ln_1p(y).

## entr

Calculates -x ln x for x > 0, 0 for x = 0, -infinity for x < 0, NaN for NaN.

## rel_entr

Calculates x ln(x / y) for x > 0 and y > 0, 0 for x = 0 and y >= 0, +infinity otherwise, NaN for NaN. Steps the code does: r = x / y. For 1/2 < r < 2, x ln_1p((x - y) / y). Else if r is finite and above the smallest normal number, x ln r. Else x (ln x - ln y).

## sinc

Calculates sin(x) / x with 1 at 0, 0 at +-infinity, NaN for NaN. Otherwise sin x / x.

## sinc_pi

Calculates sin(pi x) / (pi x) with 1 at 0, 0 at +-infinity, NaN for NaN. Steps the code does: r = x - 2 round(x / 2) (exact), a = |r|; a = 0 or a = 1 gives 0. For a > 1/2, t = copysign(1 - a, r) (exact, and sin(pi a) = sin(pi (1 - a))), else t = r. The result is sin(pi t) / (pi x).

## cosm1

Calculates cos(x) - 1 for finite x. Steps the code does: s = sin(x/2), the result is -2 s^2.

## exprel

Calculates (e^x - 1) / x with 1 at 0, NaN for NaN. Steps the code does: x > 700 (f64) or 80 (f32): with h = e^(x/2), (h / x) h so that e^x / x can be finite when e^x is not. Otherwise exp_m1(x) / x.

## powm1

Calculates x^y - 1. NaN gives InvalidInput; y = 0 or x = 1 gives 0. x < 0: a whole number y gives powf(x, y) - 1, else InvalidInput. For finite x > 0 and finite y with |y ln x| < 1/2, exp_m1(y ln x); otherwise powf(x, y) - 1.

## sqrt1pm1

Calculates sqrt(1 + x) - 1 for x >= -1 (NaN or x < -1 gives InvalidInput; +infinity gives +infinity). The result is x / (sqrt(1 + x) + 1).

## log1pmx

Calculates ln(1 + x) - x for x > -1 (NaN or x <= -1 gives InvalidInput; +infinity gives -infinity). Steps the code does: |x| < 1/2: -x^2 (1/2 - x/3 + x^2/4 - ...) summed by Horner's rule from the first power with |x|^n at most EPSILON / 100 (at most 200 terms). Otherwise ln_1p(x) - x.

## hypot3

Calculates sqrt(x^2 + y^2 + z^2). Steps the code does: any infinite input gives +infinity (before NaN); a NaN gives NaN; all zero gives 0. When the largest absolute value m is between about sqrt(MIN_POSITIVE) 4 / EPSILON and sqrt(MAX) / 4, sqrt of the plain sum of squares. Otherwise m sqrt((x/m)^2 + (y/m)^2 + (z/m)^2).

## Uncertainty forms

The _u and _propagate functions of this module use the exact first derivative of the plain function (see the rules in src/stable.rs).

## logsumexp_u

The derivative of `ln(sum exp(x_j))` in `x_i` is the softmax weight
`exp(x_i-m) / sum exp(x_j-m)`, with `m = max(x_j)`. For independent inputs,
combine the derivative times each input standard deviation with `hypot`.
Caller-owned scratch stores the nominal inputs; the plain call supplies the value.
No external source was read; this is differentiation of the defining sum.

Precision: nominal values match the plain f32 or f64 call bit for bit. Derivatives
and accumulation use f64, then the standard deviation is rounded to the result type.
Inputs must be finite; an empty list has no finite logarithm or slope. First-order
propagation assumes small independent perturbations and does not include curvature.
Validation: `tests/uncertain_rest4.rs::logsum_analytic_slopes_and_plain_bits`
and `exact_inputs_and_f32_values` compare analytic spreads to relative tolerance 1e-6.

## logsumexp_weighted_u

For `S = sum w_i exp(x_i)`, differentiate `ln|S|`: the slopes are
`w_i exp(x_i)/S` in `x_i` and `exp(x_i)/S` in `w_i`. Both sets of measured
inputs are independent. Scale by the largest input with a nonzero nominal weight.
Compute nonzero uncertainty contributions through logarithms to avoid overflow
of an intermediate derivative when the final contribution is finite. Exact zero
weights do not contribute an x slope. The plain call supplies logarithm and sign;
the sign is an exact class, outside continuous uncertainty propagation.
No external source was read; this is differentiation of the defining sum.

Precision: nominal values match the plain call bit for bit for both float types;
slopes and accumulation use f64. Return unavailable for a zero sum or an
unrepresentable standard deviation. Warn with `NearLimit` when the linearized
spread of S reaches half its magnitude. This local model does not model a sign
change or the nonlinear distribution close to cancellation.
Validation: `tests/uncertain_rest4.rs::weighted_analytic_slopes_both_signs_and_plain_bits`,
`zero_weights_tiny_weights_and_cancellation_warning`, `exact_inputs_and_f32_values`
and `domain_and_workspace_errors` test derivatives, values, limits and errors.
