# Methods of src/expint_ei.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml. The definitions (DLMF 6.2.3 to 6.2.8) were read only as quoted in the task text (read: via); the series are derived by term-by-term integration and were not read.

All work is done in f64; an f32 call rounds the f64 result. Not finite input gives InvalidInput. Definitions: Ein(z) = int_0^z (1 - e^-t)/t dt; E1(z) = Ein(z) - ln z - gamma; Ei(x) is the principal value of int_-inf^x e^t/t dt; Ei(-x) = -E1(x); li(x) = Ei(ln x).

Shared steps: for 0 < x <= 40, Ei(x) = gamma + ln x + sum_k x^k / (k k!). For x > 40, Ei(x) = (e^x / x) sum_k k! / x^k, stopping at the smallest term (or when a term is below the sum times EPSILON / 4), the exponential split as e^(x/2) e^(x/2). For 0.25 <= x <= 0.5 (near the zero x0 of Ei) a Taylor step is used: Ei(x0 + h) = e^x0 sum_n c_n h^(n+1) / (n+1) with x0 c_0 = 1 and x0 c_n + c_(n-1) = 1/n!, h = (x - x0_hi) - x0_lo with the zero stored in two parts.

## expint_ein

Calculates Ein(x) for finite x; Ein(0) = 0.

Steps the code does: 0 < x <= 2: the series sum_k (-1)^(k+1) x^k / (k k!). x > 2: E1(x) + ln x + gamma, with the E1 of this crate. x < 0 and -x <= 40: minus the Ei series of -x. x < -40: -(Ei(-x) - ln(-x) - gamma). Sources: the definitions only, via the task text.

## expint_ei

Calculates Ei(x) for finite x. x = 0 gives -infinity. A result that overflows gives NoValue.

Steps the code does: x < 0: -E1(-x). x > 0: the shared steps above. Sources: the definitions only, via the task text.

## expint_ei_scaled

Calculates e^(-x) Ei(x) for finite x; x = 0 gives -infinity.

Steps the code does: x < 0: -e^(-x) E1(-x) computed as -1/f, where for y = -x >= 1 f is the continued fraction y + 1 - ... with terms (-j^2, y + 2j + 1), at most 200000 steps, and for y < 1 it is e^y E1(y). 0 < x <= 40: Ei(x) e^(-x). x > 40: the asymptotic series (sum_k k! / x^k) / x with no exponential. Sources: the definitions only, via the task text.

## log_integral

Calculates li(x) = Ei(ln x) for finite x >= 0; x < 0 gives InvalidInput; li(0) = 0; li(1) = -infinity.

Steps the code does: 1.284 <= x <= 1.6487 (near the zero of li): the Taylor step with h = ln_1p((x - c)/c) - rel, c = e^x0 rounded. x > 1.7: x e^(-t) Ei(t) with t = ln x, so the rounding of t enters only as EPSILON / t. Otherwise Ei(ln x). Sources: the definitions only, via the task text.

## log_integral_offset

Calculates li(x) - li(2) for finite x >= 2; x < 2 gives InvalidInput.

Steps the code does: 2 <= x <= 2.6: a Taylor step with centre ln 2 (e^(ln 2) = 2) and d = ln_1p((x - 2)/2); d = 0 gives 0. x > 2.6: li(x) - li(2). Sources: the definitions only, via the task text.
