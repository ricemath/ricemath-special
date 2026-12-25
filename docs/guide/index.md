# Guide index: which ricemath-special function computes my quantity

This index lists every how-to page of the ricemath-special crate and maps common questions and synonyms to the page that answers them.
All inputs and outputs are dimensionless real numbers of type `f32` or `f64`. See the [README](../../README.md) for installation.

## Pages

- [Compute gamma, log gamma, digamma and trigamma](compute-gamma-and-derivatives.md): gamma, ln of abs gamma, gamma sign, digamma and trigamma, with poles at zero and negative integers.
- [Compute beta, gamma ratios and rising factorials](compute-beta-and-gamma-ratios.md): beta B(a, b), ln B(a, b), Gamma(a) / Gamma(b) and the Pochhammer symbol without overflow of separate gamma values.
- [Compute error functions, their inverses and Dawson's integral](compute-error-functions-and-inverses.md): erf, erfc, erfcx, erf_inv, erfc_inv and Dawson's integral.
- [Compute regularized incomplete gamma functions and their inverses](compute-incomplete-gamma-and-inverses.md): lower P(a, x) and upper Q(a, x), and the x for a given P or Q.
- [Compute regularized incomplete beta and its inverse](compute-incomplete-beta-and-inverse.md): I_x(a, b) and the x for a given probability.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): when a measured input has a standard deviation, the uncertain call next to the plain call, warnings, unavailable outputs and correlated inputs.

## Which function do I need?

| Question or synonym | Function | Page |
|---|---|---|
| Factorial of a non-integer, Gamma(x), (x-1)! | `gamma` | [gamma](compute-gamma-and-derivatives.md) |
| Gamma overflows; I need the logarithm | `ln_gamma`, with `gamma_sign` for the sign | [gamma](compute-gamma-and-derivatives.md) |
| Digamma, psi, derivative of log gamma | `digamma` | [gamma](compute-gamma-and-derivatives.md) |
| Trigamma, psi', second derivative of log gamma | `trigamma` | [gamma](compute-gamma-and-derivatives.md) |
| Beta function, Euler integral of the first kind | `beta`, `ln_beta` | [beta](compute-beta-and-gamma-ratios.md) |
| Ratio of two gamma values | `gamma_ratio` | [beta](compute-beta-and-gamma-ratios.md) |
| Pochhammer symbol, rising factorial, (x)_n | `pochhammer` | [beta](compute-beta-and-gamma-ratios.md) |
| Error function, Gauss error function, normal CDF building block | `erf`, `erfc` | [erf](compute-error-functions-and-inverses.md) |
| Scaled complementary error function, Mills ratio building block | `erfcx` | [erf](compute-error-functions-and-inverses.md) |
| Inverse error function, probit building block | `erf_inv`, `erfc_inv` | [erf](compute-error-functions-and-inverses.md) |
| Dawson function, Dawson integral | `dawson` | [erf](compute-error-functions-and-inverses.md) |
| Regularized incomplete gamma, chi-square or Poisson tail, gammainc | `gamma_p`, `gamma_q` | [incomplete gamma](compute-incomplete-gamma-and-inverses.md) |
| Inverse incomplete gamma, gammaincinv | `gamma_p_inv`, `gamma_q_inv` | [incomplete gamma](compute-incomplete-gamma-and-inverses.md) |
| Regularized incomplete beta, beta CDF, binomial or Student t tail, betainc | `beta_inc` | [incomplete beta](compute-incomplete-beta-and-inverse.md) |
| Inverse incomplete beta, beta quantile, betaincinv | `beta_inc_inv` | [incomplete beta](compute-incomplete-beta-and-inverse.md) |

## Pages still to write

None. Every task group of the README has a page.
