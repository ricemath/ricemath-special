# Excel Office.js add-in

Use `=SPECIAL.<NAME>(arguments)` in a worksheet. The add-in runs the library's
WebAssembly module in the Office.js shared runtime. See [the Excel guide](../docs/excel.md)
for building, sideloading, the existing functions, uncertainty rows and error codes.

## Complex zeta and Dirichlet functions

Each name below is registered in the add-in and included in generated `functions.json`.
All numeric inputs must be finite. Complex inputs use separate real and imaginary
arguments; a complex result spills into two cells in one row, real part first.

| Excel name                          | Arguments                                                                                                           | Result                                                         |
| ----------------------------------- | ------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------- |
| `SPECIAL.HURWITZ_ZETA_COMPLEX`      | `re`, `im`, `a`: 0 <= re <= 200, abs(im) <= 10000, 0 < a <= 1000; s = 1 is a pole.                                  | Real part, imaginary part.                                     |
| `SPECIAL.HARDY_Z`                   | `t`: abs(t) <= 1000000.                                                                                             | Real Hardy function Z(t).                                      |
| `SPECIAL.GRAM_POINT`                | `n`: whole index from -1 to 10001.                                                                                  | Gram point g_n.                                                |
| `SPECIAL.DIRICHLET_CHARACTER_VALUE` | `q`, `n`, `m`: whole modulus 1 <= q <= 1000, positive label n coprime to q, nonnegative m. Labels and m fit uint32. | Real part, imaginary part of chi(m).                           |
| `SPECIAL.DIRICHLET_L`               | `re`, `im`, `q`, `n`: 0 <= re <= 100, abs(im) <= 1000; q and n as above. A principal character has a pole at s = 1. | Real part, imaginary part of L(s, chi).                        |
| `SPECIAL.DIRICHLET_CHARACTER_INFO`  | `q`, `n`: modulus and label as above.                                                                               | Order, conductor, even flag, principal flag. Flags are 0 or 1. |

For example, `=SPECIAL.HURWITZ_ZETA_COMPLEX(2,0,1)` spills a real
zeta value and a zero imaginary part. `=SPECIAL.DIRICHLET_CHARACTER_INFO(5,1)`
spills the four character properties. Invalid input or a pole gives `#NUM!`;
convergence or dispatch failures give `#VALUE!`, with the core error message.

The replay test `tests/language-gaps.test.ts` uses the generated files under
`../tests/data/zeta_complex/` and checks the reference tolerances, exact agreement
with the wasm wrapper, spill shapes and invalid inputs. The metadata and add-in
build tests check that these functions reach Office.js registration.

## Further worksheet functions

These calls use the raw C exports already present in the wasm module. They share
its memory and run synchronously through the Excel error adapter. No special
function is reimplemented in JavaScript.

| Excel name                         | Arguments                                                                                   | Result                                                                                                 |
| ---------------------------------- | ------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| `SPECIAL.BOSE_EINSTEIN`            | `s, x`: finite, dimensionless; the core checks the function domain.                         | Real function value.                                                                                   |
| `SPECIAL.FERMI_DIRAC`              | `s, x`: finite, dimensionless; the core checks the function domain.                         | Real function value.                                                                                   |
| `SPECIAL.FERMI_DIRAC_HALF`         | `x`: finite, dimensionless; the core checks the function domain.                            | Real function value.                                                                                   |
| `SPECIAL.FERMI_DIRAC_MINUS_HALF`   | `x`: finite, dimensionless; the core checks the function domain.                            | Real function value.                                                                                   |
| `SPECIAL.FERMI_DIRAC_THREE_HALVES` | `x`: finite, dimensionless; the core checks the function domain.                            | Real function value.                                                                                   |
| `SPECIAL.HYP1F1`                   | `a, b, x`: finite, dimensionless; the core checks the function domain.                      | Real function value.                                                                                   |
| `SPECIAL.HYP1F1_REGULARIZED`       | `a, b, x`: finite, dimensionless; the core checks the function domain.                      | Real function value.                                                                                   |
| `SPECIAL.HYP2F1`                   | `a, b, c, x`: finite, dimensionless; the core checks the function domain.                   | Real function value.                                                                                   |
| `SPECIAL.HYP2F1_REGULARIZED`       | `a, b, c, x`: finite, dimensionless; the core checks the function domain.                   | Real function value.                                                                                   |
| `SPECIAL.FADDEEVA_W`               | `re, im`: finite complex input.                                                             | One row: real part, imaginary part.                                                                    |
| `SPECIAL.ERF_COMPLEX`              | `re, im`: finite complex input.                                                             | One row: real part, imaginary part.                                                                    |
| `SPECIAL.ERFC_COMPLEX`             | `re, im`: finite complex input.                                                             | One row: real part, imaginary part.                                                                    |
| `SPECIAL.ERFI_COMPLEX`             | `re, im`: finite complex input.                                                             | One row: real part, imaginary part.                                                                    |
| `SPECIAL.BOSE_EINSTEIN_U`          | Plain inputs, then one nonnegative standard deviation for each input in the same order.     | One row: value, standard deviation, note.                                                              |
| `SPECIAL.FERMI_DIRAC_U`            | Plain inputs, then one nonnegative standard deviation for each input in the same order.     | One row: value, standard deviation, note.                                                              |
| `SPECIAL.HYP1F1_U`                 | Plain inputs, then one nonnegative standard deviation for each input in the same order.     | One row: value, standard deviation, note.                                                              |
| `SPECIAL.BOSE_EINSTEIN_PROPAGATE`  | `s, x, s_sd, x_sd, correlation`: a 2 by 2 correlation range.                                | One row: value, standard deviation, note, derivative in s, derivative in x.                            |
| `SPECIAL.FERMI_DIRAC_PROPAGATE`    | `s, x, s_sd, x_sd, correlation`: a 2 by 2 correlation range.                                | One row: value, standard deviation, note, derivative in s, derivative in x.                            |
| `SPECIAL.FUNCTION_COUNT`           | No arguments.                                                                               | Number of functions in the C bulk registry.                                                            |
| `SPECIAL.FUNCTION_ID`              | `name`: exact C bulk function name, without the rm_special prefix.                          | Zero-based ID.                                                                                         |
| `SPECIAL.FUNCTION_NAME`            | `id`: whole C bulk ID.                                                                      | Function name.                                                                                         |
| `SPECIAL.FUNCTION_ARITY`           | `id`: whole C bulk ID.                                                                      | Number of input columns.                                                                               |
| `SPECIAL.CALL_BATCH`               | `name, inputs`: function name, then a range with one call per row and one input per column. | Value and status columns; a failed row has an error cell and nonzero status, and other rows still run. |

For example, `=SPECIAL.FERMI_DIRAC_U(0.5,0.3,0,0.01)` supplies uncertainty
only in x. An empty standard deviation is zero, as for the existing `_U` forms.
A derivative that the core cannot supply shows `#N/A` in its propagation cell.
An unavailable measured result shows `#N/A` in its value and deviation cells,
with a note; invalid inputs show `#NUM!`. Invalid correlations show `#VALUE!`.
The Bose integral requires s > -1 and x <= 0; x = 0 needs s > 0.
The Fermi integral requires s > -1. These are normalized complete integrals.
The three fixed-order Fermi names select s = -1/2, 1/2 and 3/2 respectively.
Kummer and Gauss calls retain the core's pole, unsupported-region and convergence
errors. The regularized forms divide by Gamma(b) and Gamma(c), respectively.
See the corresponding function sections in [the function guide](../docs/pages/functions.md).

`FUNCTION_*` refers to the C bulk registry used by `CALL_BATCH`, which differs
from the numbered JavaScript wrapper's registry. Do not mix their IDs.
The tests in `tests/extended.test.ts` replay generated Fermi, Bose, hypergeometric,
complex-error and uncertainty references, and check registry round trips and
batch failures. All 29 added worksheet calls have replay or registry/batch tests.

## Statistics interface boundary

`call_batch_stats` and `bulk_stats_merge` require caller-owned mutable statistics
structs that hold pointers and opaque accumulator state. Worksheet cells cannot
preserve these records or wasm-memory handles between calls. Their exact reasons
are recorded in [language coverage](../docs/language-coverage.md).

## Lambert, hypergeometric, polylogarithm, Voigt and zeta calls

These functions use the same wasm adapter and error cells as the worksheet calls above.
Complex zeta spills real and imaginary parts in one row. Each `_U` form takes the
plain inputs followed by their standard deviations in the same order. Empty
deviations are zero. `POLYLOG_PROPAGATE` also accepts a two by two correlation range;
its derivative in the order may be unavailable and appear as `#N/A`.

| Excel name                         | Arguments                                   | Result                                                                      |
| ---------------------------------- | ------------------------------------------- | --------------------------------------------------------------------------- |
| `SPECIAL.HYPERU`                   | `a, b, x`                                   | Real function value.                                                        |
| `SPECIAL.LN_HYP1F1`                | `a, b, x`                                   | One row: logarithm of the absolute value, sign.                             |
| `SPECIAL.POLYLOG`                  | `s, x`                                      | Real function value.                                                        |
| `SPECIAL.LAMBERT_W0`               | `x`                                         | Real function value.                                                        |
| `SPECIAL.LAMBERT_WM1`              | `x`                                         | Real function value.                                                        |
| `SPECIAL.LAMBERT_W0_PRIME`         | `x`                                         | Real function value.                                                        |
| `SPECIAL.LAMBERT_WM1_PRIME`        | `x`                                         | Real function value.                                                        |
| `SPECIAL.LAMBERT_W0_BRANCH`        | `p`                                         | Real function value.                                                        |
| `SPECIAL.LAMBERT_WM1_BRANCH`       | `p`                                         | Real function value.                                                        |
| `SPECIAL.LAMBERT_W0_PRIME_BRANCH`  | `p`                                         | Real function value.                                                        |
| `SPECIAL.LAMBERT_WM1_PRIME_BRANCH` | `p`                                         | Real function value.                                                        |
| `SPECIAL.WRIGHT_OMEGA`             | `x`                                         | Real function value.                                                        |
| `SPECIAL.WRIGHT_OMEGA_PRIME`       | `x`                                         | Real function value.                                                        |
| `SPECIAL.VOIGT_PROFILE`            | `x, sigma, gamma`                           | Real function value.                                                        |
| `SPECIAL.VOIGT_PROFILE_DX`         | `x, sigma, gamma`                           | Real function value.                                                        |
| `SPECIAL.VOIGT_PROFILE_DSIGMA`     | `x, sigma, gamma`                           | Real function value.                                                        |
| `SPECIAL.VOIGT_PROFILE_DGAMMA`     | `x, sigma, gamma`                           | Real function value.                                                        |
| `SPECIAL.RIEMANN_SIEGEL_THETA`     | `t`                                         | Real function value.                                                        |
| `SPECIAL.STIELTJES_GAMMA`          | `k`                                         | Real function value.                                                        |
| `SPECIAL.ZETA_ZERO`                | `n`                                         | Real function value.                                                        |
| `SPECIAL.ZETA_COMPLEX`             | `re, im`                                    | One row: real part, imaginary part.                                         |
| `SPECIAL.HYPERU_U`                 | `a, b, x, a_sd, b_sd, x_sd`                 | One row: value, standard deviation, note.                                   |
| `SPECIAL.LAMBERT_W0_U`             | `x, x_sd`                                   | One row: value, standard deviation, note.                                   |
| `SPECIAL.LAMBERT_WM1_U`            | `x, x_sd`                                   | One row: value, standard deviation, note.                                   |
| `SPECIAL.POLYLOG_U`                | `s, x, s_sd, x_sd`                          | One row: value, standard deviation, note.                                   |
| `SPECIAL.VOIGT_PROFILE_U`          | `x, sigma, gamma, x_sd, sigma_sd, gamma_sd` | One row: value, standard deviation, note.                                   |
| `SPECIAL.WRIGHT_OMEGA_U`           | `x, x_sd`                                   | One row: value, standard deviation, note.                                   |
| `SPECIAL.POLYLOG_PROPAGATE`        | `s, x, s_sd, x_sd, correlation`             | One row: value, standard deviation, note, derivative in s, derivative in x. |

Lambert branch calls take the positive distance p from -1/e; their prime calls
return the derivative with respect to x. The principal real branch requires
x > -1/e; the lower branch requires -1/e < x < 0. Wright omega accepts finite x.
Voigt inputs use the same units for x, sigma and gamma, with sigma >= 0 and gamma >= 0 (not both zero);
the profile has reciprocal units and its derivatives have squared reciprocal units.
`ZETA_ZERO` takes a whole index from 1 to 10000; `STIELTJES_GAMMA` takes a whole
index from 0 to 20. Integer inputs are checked before wasm conversion.
The core validates the remaining function domains and returns its original errors.

The replay tests in `tests/special.test.ts` use the generated Lambert, Kummer,
polylogarithm, Voigt, complex zeta and uncertainty data under `../tests/data/`.
The summary operations `summary_init`, `summary_merge` and `summary_values_get`
require the opaque mutable accumulator used by the statistics interface; worksheet
cells cannot retain that state. See [language coverage](../docs/language-coverage.md).
