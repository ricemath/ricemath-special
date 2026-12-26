# Methods of src/hyp1f1.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. The specs cite DLMF 13.2 through the text that asked for the functions (read: via); the module comment says the page was read on 2026-12-24, the spec says it was not opened; the register keeps the state of the spec (via).

All arguments and results are dimensionless. `hyp1f1_f32`, `hyp1f1_regularized_f32`, `ln_hyp1f1_f32` and `hyperu_f32` call the f64 function and round once to f32 (NoValue "overflow" above the largest f32).

Series (private): M(a, b, x) = sum_s (a)_s x^s / ((b)_s s!) with terms made by t(s+1) = t(s) (a+s) x / ((b+s)(s+1)), summed in double-double arithmetic (two f64, about 32 digits), scaled by a power of two so that the terms stay near 1, at most 20000 terms. For x < 0 the sum is also made with Kummer's transformation M(a, b, x) = e^x M(b - a, b, -x) and the sum with the smaller loss is used. The loss is the largest term divided by the size of the sum; above 1e14 the call gives NoValue "not supported". A nonpositive whole a (or b - a in the transformed sum) ends the series exactly.

## hyp1f1

Calculates M(a, b, x) for |a| <= 50, 1e-3 <= |b| <= 100 with b not within 1e-9 of 0, -1, -2, ..., |x| <= 700. Other input gives InvalidInput; a result above the largest f64 gives NoValue "overflow".

Steps the code does: the series above with the chosen form, times the scale 2^k (times e^x for the transformed sum). Sources: DLMF 13.2.2 (series) and 13.2.39 (Kummer's transformation), via the task text.

## hyp1f1_regularized

Calculates M(a, b, x) / Gamma(b), finite also at b = 0, -1, -2, ... with |b| <= 100.

Steps the code does: for b > 0 the series above times 1 / Gamma(b). For b <= 0, n = floor(-b) and c = b + n + 1: the factor 1 / (b)_s of a term is replaced by the product (b + s) ... (b + n) for s <= n, the sum is multiplied by 1 / Gamma(c), so no Gamma pole is divided. Sources: DLMF 13.2.2 and 13.2.39, via the task text.

## ln_hyp1f1

Calculates (ln |M|, sign) with sign 1, -1 or 0 (M = 0 gives (-infinity, 0)).

Steps the code does: the series above without the final product: ln |sum| + k ln 2 (+ x when the transformed sum was used). The absolute error is at most 1e-13 max(1, |ln|M||). Sources: DLMF 13.2.2 and 13.2.39, via the task text.

## hyperu

Calculates Tricomi's U(a, b, x) for 0 < x <= 700, |a| <= 30, |b| <= 30 (other input gives InvalidInput).

Steps the code does: for a = -m a polynomial, U = (-1)^m (b)_m M(-m, b, x) (DLMF 13.2.7); for a - b + 1 = -m (m <= 59) the same polynomial through x^(1-b) U(a - b + 1, 2 - b, x) (13.2.40); for other a and b not a whole number the two-term form 13.2.42 with the series of hyp1f1. The call is refused (NoValue "not supported") when (|T1| + |T2|) / |U| is above 50 (the two terms cancel), and where the polynomial loses more than 1e14. Sources: DLMF 13.2.6, 13.2.7, 13.2.40 and 13.2.42, via the task text; 2960 points of tools/oracle/gen_hyperu.py confirm them.
