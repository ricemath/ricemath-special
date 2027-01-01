# Excel XLL add-in

The add-in supports 64-bit Excel for Windows. See [installation and the full function table](../docs/excel-xll.md).

The integral exports are `SPECIAL.BOSE_EINSTEIN(s,x)`, `SPECIAL.COS_INTEGRAL(x)`,
`SPECIAL.COS_INTEGRAL_CIN(x)`, `SPECIAL.COSH_INTEGRAL(x)`, `SPECIAL.EXPINT_EI(x)`,
`SPECIAL.EXPINT_EI_SCALED(x)` and `SPECIAL.EXPINT_EIN(x)`.
All except `COS_INTEGRAL_CIN` also have `_U` forms: supply the plain arguments,
then their standard deviations. They spill one row: value, std_dev, note.
They accept independent inputs; correlation matrices and gradient outputs are not part of this shape.

The existing scalar and list call shapes cannot represent complex pairs, character records,
mutable bulk-statistics records or column-pointer arrays. The signed-order Bessel calls are
excluded because the order shape is unsigned; the fill functions cover nonnegative orders.
Real-order pairs use the individual scalar functions, and `BESSEL_J_ZERO` supplies each zero
by index. See [the exact coverage reasons](../docs/language-coverage.md).

The C harness replays `tests/data/ei/ei.tsv`, `tests/data/fresnel_trig/fresnel_trig.tsv`
and `tests/data/polylog/polylog.tsv` through these scalar exports, and
`tests/data/uncertain_reference_newer.tsv` through their measured forms.

## Fermi, Fresnel, hypergeometric and Lambert calls

All arguments and results are dimensionless. C domain errors become `#NUM!`;
convergence errors become `#VALUE!`. Inputs must be finite.

| Worksheet call | Arguments and result |
| --- | --- |
| `SPECIAL.FERMI_DIRAC` | Arguments: s,x. Order s and real x; normalized Fermi-Dirac integral. |
| `SPECIAL.FERMI_DIRAC_HALF` | Arguments: x. Order one half. |
| `SPECIAL.FERMI_DIRAC_MINUS_HALF` | Arguments: x. Order minus one half. |
| `SPECIAL.FERMI_DIRAC_THREE_HALVES` | Arguments: x. Order three halves. |
| `SPECIAL.FRESNEL_C` | Arguments: x. Cosine integral with quadratic phase. |
| `SPECIAL.FRESNEL_S` | Arguments: x. Sine integral with quadratic phase. |
| `SPECIAL.FRESNEL_F` | Arguments: x. Auxiliary F integral. |
| `SPECIAL.FRESNEL_G` | Arguments: x. Auxiliary G integral. |
| `SPECIAL.HARDY_Z` | Arguments: t. Real Hardy Z on the critical line. |
| `SPECIAL.GRAM_POINT` | Arguments: n. Gram point; whole signed index from -1 to 10001. |
| `SPECIAL.HYP1F1(a,b,x)` | Kummer M. |
| `SPECIAL.HYP1F1_REGULARIZED(a,b,x)` | Kummer M divided by Gamma(b). |
| `SPECIAL.HYPERU` | Arguments: a,b,x. Tricomi U; x must be positive. |
| `SPECIAL.HYP2F1(a,b,c,x)` | Gauss hypergeometric function. |
| `SPECIAL.HYP2F1_REGULARIZED(a,b,c,x)` | Gauss function divided by Gamma(c). |
| `SPECIAL.LAMBERT_W0(x)` | Principal real W branch. |
| `SPECIAL.LAMBERT_WM1(x)` | Lower real W branch. |
| `SPECIAL.LAMBERT_W0_PRIME(x)` | Derivative of the principal branch. |
| `SPECIAL.LAMBERT_WM1_PRIME(x)` | Derivative of the lower branch. |
| `SPECIAL.LAMBERT_W0_BRANCH(p)` | Principal branch at distance p from -1/e. |
| `SPECIAL.LAMBERT_WM1_BRANCH(p)` | Lower branch at distance p from -1/e. |
| `SPECIAL.LAMBERT_W0_PRIME_BRANCH(p)` | Principal derivative at distance p. |
| `SPECIAL.LAMBERT_WM1_PRIME_BRANCH(p)` | Lower derivative at distance p. |

`FERMI_DIRAC`, `FRESNEL_C`, `FRESNEL_S`, `HYP1F1`, `HYPERU`, `LAMBERT_W0`
and `LAMBERT_WM1` have `_U` forms. Supply the plain arguments followed by one
standard deviation for each argument, in the same order. Exact hypergeometric
parameters and the Fermi order require zero deviation. The result spills value,
standard deviation and note. See the coverage table for the correlation-buffer,
complex, paired-output and registry call exclusions.

The C harness also replays `tests/data/lambert_w/lambert_w.tsv`,
`tests/data/hyp1f1/hyp1f1.tsv`, `tests/data/hyperu/hyperu.tsv`,
`tests/data/hyp2f1/hyp2f1_core.tsv` and `tests/data/zeta_complex/zeta_complex.tsv`.

## Logarithmic, trigonometric, Voigt and zeta calls

| Worksheet call | Arguments and result |
| --- | --- |
| `SPECIAL.LOG_INTEGRAL` | Arguments: x. Logarithmic integral. |
| `SPECIAL.LOG_INTEGRAL_OFFSET` | Arguments: x. Offset logarithmic integral. |
| `SPECIAL.POLYLOG` | Arguments: s,x. Real polylogarithm; order s and x. |
| `SPECIAL.RIEMANN_SIEGEL_THETA` | Arguments: x. Riemann Siegel theta. |
| `SPECIAL.SIN_INTEGRAL` | Arguments: x. Sine integral Si. |
| `SPECIAL.SIN_INTEGRAL_SI` | Arguments: x. Shifted sine integral si. |
| `SPECIAL.SINH_INTEGRAL` | Arguments: x. Hyperbolic sine integral. |
| `SPECIAL.STIELTJES_GAMMA` | Arguments: n. Stieltjes constant at whole index n. |
| `SPECIAL.TRIG_INTEGRAL_F` | Arguments: x. Auxiliary trigonometric integral f. |
| `SPECIAL.TRIG_INTEGRAL_G` | Arguments: x. Auxiliary trigonometric integral g. |
| `SPECIAL.VOIGT_PROFILE` | Arguments: x,sigma,gamma. Voigt profile; x, sigma, gamma. |
| `SPECIAL.VOIGT_PROFILE_DGAMMA` | Arguments: x,sigma,gamma. Voigt derivative in gamma; x, sigma, gamma. |
| `SPECIAL.VOIGT_PROFILE_DSIGMA` | Arguments: x,sigma,gamma. Voigt derivative in sigma; x, sigma, gamma. |
| `SPECIAL.VOIGT_PROFILE_DX` | Arguments: x,sigma,gamma. Voigt derivative in x; x, sigma, gamma. |
| `SPECIAL.WRIGHT_OMEGA` | Arguments: x. Wright omega. |
| `SPECIAL.WRIGHT_OMEGA_PRIME` | Arguments: x. Derivative of Wright omega. |
| `SPECIAL.ZETA_ZERO` | Arguments: n. Positive zeta zero at whole index n. |

`LOG_INTEGRAL`, `LOG_INTEGRAL_OFFSET`, `POLYLOG`, `SIN_INTEGRAL`,
`SINH_INTEGRAL`, `VOIGT_PROFILE` and `WRIGHT_OMEGA` also have `_U` forms.
Supply the plain arguments followed by their standard deviations in the same order.
The result spills value, standard deviation and note; inputs are independent.
`POLYLOG_U` requires zero deviation for the order. `LOG_INTEGRAL_OFFSET`
requires x >= 2. Whole indices are unsigned
32-bit integers; `ZETA_ZERO` starts at 1 and `STIELTJES_GAMMA` starts at 0.
See [language coverage](../docs/language-coverage.md) for array, record, paired, complex and string exclusions.

The harness also replays `tests/data/faddeeva/faddeeva.tsv` through the Voigt
profile, all three derivatives and its measured form. The logarithmic, sine,
hyperbolic sine, Wright omega and zeta calls use the integral, Lambert and
complex-zeta reference files listed above. `LN_HYP1F1` returns a logarithm/sign
pair in C, which the scalar XLL call shape cannot represent.
