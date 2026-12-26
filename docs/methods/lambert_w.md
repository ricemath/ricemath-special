# Methods of src/lambert_w.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. The method is written from the definition; no paper and no library code was read, so no work is read and the functions stay in the gap list.

W solves W exp(W) = x. Branch 0 has W >= -1 (x >= -1/e); branch -1 has W <= -1 (-1/e <= x < 0). The Wright omega function omega(x) = W0(exp(x)) solves omega + ln omega = x. The work is done in f64; the result is rounded to the type. Every argument and result is dimensionless.

Core steps (private): the distance from the branch point is p = x + 1/e, formed with 1/e as a double-double pair (src/lambert_w_consts.rs, written by tools/oracle/gen_lambert_w.py), so p is exact to one rounding. Near the branch point (p < 0.3 for branch 0, p < 0.1 for branch -1): u = 1 + W solves S(u) = (u - 1) exp(u) + 1 = e p with S(u) = sum for k >= 2 of (k - 1) u^k / k!; the start is u = q - q^2/3 + 11 q^3/72 with q = +-sqrt(2 e p) (minus for branch -1); Halley's method on S (S' = u exp(u), S'' = (u + 1) exp(u)), at most 60 steps; W = u - 1. Away from it, branch 0 with x <= 3: Halley's method on w exp(w) - x with the start x - x^2 + 3/2 x^3 for small |x|, else ln(1 + x); branch 0 with x > 3: Halley's method on w + ln w = ln x with the start L1 - L2 + L2/L1, L1 = ln x, L2 = ln L1; branch -1: Halley's method on w + ln(-w) = ln(-x) with L1 = ln(-x), L2 = ln(-L1). Slope: W' = 1 / (exp(W) (1 + W)) near the branch point and W / (x (1 + W)) elsewhere, W0'(0) = 1; an infinite slope (u = 0) gives NoValue.

## lambert_w0

Calculates W0(x) for finite x >= -1/e (InvalidInput below -1/e or for not finite x). W0(0) = 0 and W0(e) = 1.

Steps the code does: p = x + 1/e, then the core steps for branch 0. Sources: none read.

## lambert_wm1

Calculates W-1(x) for finite x in [-1/e, 0). x = 0 gives NoValue (minus infinity); x > 0 gives InvalidInput.

Steps the code does: the core steps for branch -1. Sources: none read.

## lambert_w0_branch

Calculates W0 for the argument given as the distance p = x + 1/e >= 0 from the branch point (p < 0 or not finite gives InvalidInput).

Steps the code does: x = 0 for p < 0.3, else x = p - 1/e; then the core steps with the given p, so a tiny p keeps its relative accuracy. Sources: none read.

## lambert_wm1_branch

Calculates W-1 for the distance p in [0, 1/e] (outside it gives InvalidInput).

Steps the code does: x = 0 for p < 0.1, else x = p - 1/e; for p >= 0.1 with x >= 0 (p = 1/e, x = 0) the result is NoValue (minus infinity); then the core steps. Sources: none read.

## lambert_w0_prime

Calculates dW0/dx = 1 / (exp(W) (1 + W)).

Steps the code does: the core solution, then the slope above. x = -1/e gives NoValue (infinite slope). Sources: none read.

## lambert_wm1_prime

Calculates dW-1/dx.

Steps the code does: as lambert_w0_prime for branch -1, with the x range of lambert_wm1. Sources: none read.

## lambert_w0_prime_branch

Calculates dW0/dx for the distance p >= 0.

Steps the code does: as lambert_w0_branch, then the slope. Sources: none read.

## lambert_wm1_prime_branch

Calculates dW-1/dx for the distance p in [0, 1/e].

Steps the code does: as lambert_wm1_branch, then the slope; x = 0 gives NoValue. Sources: none read.

## wright_omega

Calculates omega(x) = W0(exp(x)) for finite x.

Steps the code does: for x > 1 Halley's method on w + ln w = x; for x <= 1 Newton's method on w = exp(x - w), with x - w formed as a double-double so that exp keeps its relative accuracy. Sources: none read.

## wright_omega_prime

Calculates omega'(x) = omega / (1 + omega).

Steps the code does: omega as above, then w / (1 + w). Sources: none read.
