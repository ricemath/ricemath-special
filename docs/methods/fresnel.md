# Methods of src/fresnel.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. The definitions and the relations of DLMF 7.2 (7.2.7 to 7.2.11) were read only as quoted in the task text (read: via); the power series are derived by term-by-term integration and were not read.

The work is done in f64; the result is rounded to the type. C and S are odd, so each call works with |x| and copies the sign. w = pi x^2 / 2.

Shared steps (private): for |x| < 1 the power series C(x) = x sum (-1)^n w^(2n) / ((2n)! (4n+1)), S(x) = x sum (-1)^n w^(2n+1) / ((2n+1)! (4n+3)), at most 59 terms after the first, stopped when both terms are below 1e-19 of their sums. For 1 <= |x| < 1e17: C = 1/2 + f sin w - g cos w and S = 1/2 - f cos w - g sin w, with f and g the auxiliary functions given by Chebyshev fits (made by tools/oracle/gen_fresnel_trig.py, constants in src/generated), f = fit / (pi x) and g = fit / (pi x)^2 / x; sin w and cos w use w reduced modulo 2 with a double-double x^2 (exact product by two_prod). For |x| >= 1e17 the result is 1/2 for both.

## fresnel_c

Calculates C(x) = int_0^x cos(pi t^2 / 2) dt for finite x. Not finite input gives InvalidInput.

Steps the code does: the shared steps for C, with the sign of x. Sources: DLMF 7.2.7 to 7.2.11 via the task text.

## fresnel_s

Calculates S(x) = int_0^x sin(pi t^2 / 2) dt for finite x.

Steps the code does: the shared steps for S, with the sign of x. Sources: DLMF 7.2.7 to 7.2.11 via the task text.

## fresnel

Calculates the pair (S(x), C(x)) for finite x.

Steps the code does: one run of the shared steps that gives both, with the sign of x. Sources: DLMF 7.2.7 to 7.2.11 via the task text.

## fresnel_f

Calculates the auxiliary function f(x) of DLMF 7.2.10 for x >= 0 (a negative or not finite x gives InvalidInput).

Steps the code does: x < 1: a direct Chebyshev fit (the definition cancels there). x >= 1: the Chebyshev fit divided by pi x. Sources: DLMF 7.2.10 via the task text; the fits are made by the generator of the repository.

## fresnel_g

Calculates the auxiliary function g(x) of DLMF 7.2.11 for x >= 0.

Steps the code does: x < 1: a direct Chebyshev fit. x >= 1: the Chebyshev fit divided by (pi x)^2 x. Sources: DLMF 7.2.11 via the task text.
