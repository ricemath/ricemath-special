# Methods of src/hyp2f1.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. The definitions (DLMF 15.2.1, 15.2.2) were read only as quoted in the task text (read: via). The transformations of DLMF 15.8 were confirmed with the generator (tests/data/hyp2f1/hyp2f1_confirm.tsv, test transformations_are_confirmed in src/hyp2f1.rs); the page was not opened, so the register holds that ref as read: none.

All arguments are real and dimensionless; all four must be finite (InvalidInput otherwise), and c must not be within 1e-9 of 0, -1, -2, ... (InvalidInput). Guaranteed region: -1 <= x <= 0.9, |a| <= 30, |b| <= 30, 1e-3 <= |c| <= 60.

Core steps (private, in double-double arithmetic): x = 0 gives 1. When a or b is a whole number <= 0 the series ends and is summed exactly for every x (NoValue "not supported" if the loss bound is above 1e-15). Otherwise three candidates are tried and the one with the smallest bound is kept: the direct series sum (a)_s (b)_s x^s / ((c)_s s!) with t(s+1) = t(s) (a+s)(b+s) x / ((c+s)(s+1)) for -1 < x <= 0.9, accepted when the loss bound is at most 1e-15 (at most 20000 steps); for -1 <= x < 0 the Pfaff transformation F(a, b; c; x) = (1-x)^(-a) F(a, c-b; c; x/(x-1)), also with a and b swapped, accepted when the bound is at most 2e-14; for 0.3 <= x <= 0.9 the two-term form in 1 - x with Gamma(c) Gamma(c-a-b) / (Gamma(c-a) Gamma(c-b)) and (1-x)^(c-a-b) Gamma(c) Gamma(a+b-c) / (Gamma(a) Gamma(b)), accepted at a bound of at most 2e-14. If no candidate is accepted the result is NoValue "not supported" (for example c - a - b a whole number).

## hyp2f1

Calculates F(a, b; c; x), the Gauss hypergeometric function.

Steps the code does: the core steps above. Sources: DLMF 15.2.1 and 15.2.2 via the task text; DLMF 15.8 not read.

## hyp2f1_regularized

Calculates F(a, b; c; x) / Gamma(c).

Steps the code does: the core value divided by gamma(c); a gamma that fails gives NoValue "not supported". Sources: DLMF 15.2.1 and 15.2.2 via the task text; DLMF 15.8 not read.
