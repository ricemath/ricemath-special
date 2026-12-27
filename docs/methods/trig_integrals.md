# Methods of src/trig_integrals.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. DLMF section 6.2 was read through the task text that quotes equations 6.2.9 to 6.2.18; the page was not opened. The series are derived by term-by-term integration; no library code was read.

All work is done in f64 and the result is rounded to the type T. Shared pieces:
- si_series(x) = x sum for n >= 0 of (-1)^n x^(2n) / ((2n+1) (2n+1)!), at most 59 terms after the first, stopped when |term| <= 1e-19 |sum|. cin_series(x) = sum for n >= 1 of (-1)^(n+1) x^(2n) / (2n (2n)!), same stop rule. shi_series and chin_series are the same series without the alternating sign.
- aux_f(x) and aux_g(x) are the auxiliary functions f and g (6.2.17, 6.2.18) as Chebyshev series (Clenshaw sum) fitted by tools/oracle/gen_fresnel_trig.py; the constants are in src/fresnel_trig_consts.rs. aux_f = fitted / x and aux_g = fitted / x^2; beyond the last fitted interval the tail series in 1/x^2 is used.
- For x >= 1: Ci(x) = f sin x - g cos x; for x >= 5: Si(x) = pi/2 - f cos x - g sin x.
- hyper_big(x, sign) for x >= 4: (Ei(x) + sign E1(x)) / 2, with Ei(x) from a fitted series of x exp(-x) Ei(x) (applied as exp(x/2) twice, to avoid overflow); E1 comes from expint_e1 and is left out for x >= 40.

## sin_integral

Calculates Si(x) = integral_0^x sin t / t dt for finite x (not finite gives InvalidInput). The result is odd: the code works on |x| and copies the sign of x.

Steps the code does: |x| < 5: si_series. |x| >= 5: pi/2 - f cos x - g sin x.

## sin_integral_si

Calculates si(x) = Si(x) - pi/2 for finite x, without the cancellation of the subtraction for large x.

Steps the code does: x >= 0: |x| < 1 gives si_series(x) - pi/2; x >= 1 gives -f cos x - g sin x. x < 0: -si(-x) - pi.

## cos_integral

Calculates Ci(x) = gamma + ln x + integral_0^x (cos t - 1) / t dt for finite x > 0 (otherwise InvalidInput).

Steps the code does: x < 1: gamma + ln x - cin_series(x). x >= 1: f sin x - g cos x.

## cos_integral_cin

Calculates Cin(x) = gamma + ln x - Ci(x) = integral_0^x (1 - cos t) / t dt for finite x; it is even, and Cin(0) = 0.

Steps the code does: x = 0 gives 0. For |x| < 5, cin_series(|x|). For |x| >= 5, gamma + ln|x| - Ci(|x|).

## sinh_integral

Calculates Shi(x) = integral_0^x sinh t / t dt for finite x; it is odd. An overflow gives NoValue.

Steps the code does: |x| < 4: shi_series. |x| >= 4: hyper_big(|x|, +1). The sign of x is copied to the result.

## cosh_integral

Calculates Chi(x) = gamma + ln x + integral_0^x (cosh t - 1) / t dt for finite x > 0 (otherwise InvalidInput). An overflow gives NoValue.

Steps the code does: x < 4: gamma + ln x + chin_series(x). x >= 4: hyper_big(x, -1).

## sin_cos_integral

Calculates the pair (Si(x), Ci(x)) for finite x > 0 (otherwise InvalidInput).

Steps the code does: the same two branches as sin_integral and cos_integral, one call of each.

## trig_integral_f

Calculates the auxiliary function f(x) = Ci(x) sin x - si(x) cos x (6.2.17) for finite x > 0.

Steps the code does: x >= 1: aux_f(x). x < 1: Ci(x) sin x - (Si(x) - pi/2) cos x with the series branches above.

## trig_integral_g

Calculates the auxiliary function g(x) = -Ci(x) cos x - si(x) sin x (6.2.18) for finite x > 0.

Steps the code does: x >= 1: aux_g(x). x < 1: -Ci(x) cos x - (Si(x) - pi/2) sin x with the series branches above.
