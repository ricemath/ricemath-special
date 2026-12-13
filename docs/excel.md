# ricemath-special, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#vb)

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The library works on real numbers.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `GAMMA_Q`.
Each function checks its inputs. When an input is not valid, the cell shows an error and not a wrong number.
In Excel, each function is a worksheet formula in the `SPECIAL` namespace, for example `=SPECIAL.GAMMA(4.5)`. There are 44 functions. All of them use double precision (`f64`). There is no single-precision worksheet function.

## Install

This add-in is in this repository only. It is in no package registry and has no AppSource listing. You build it from a checkout. There are two routes. Choose one. Load only one at a time, because both use the same names:

- **Office add-in (this page).** It works in Excel on the web, Mac and Windows. It runs the Rust code as WebAssembly (a compact program that runs inside the add-in). It needs a local HTTPS server. Choose it when you use Excel on the web or on a Mac.
- **XLL add-in.** It works in 64-bit Excel for Windows only. It is a native file that Excel loads, and it needs no web server. Choose it for Windows desktop Excel. The page [Excel XLL](https://github.com/ricemath/ricemath-special/blob/main/docs/excel-xll.md) has its steps.

Steps for the Office add-in. You need Rust with the `wasm32-unknown-unknown` target and Node 22. From the repository root:

1. Build the module and the add-in:

   ```sh
   cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-special-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_special_wasm.wasm target/wasm/
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The output has `manifest.xml`, the runtime page, the generated metadata and JavaScript, the module and the wrapper under `wasm/js/`. Keep the directory layout, so that the imports resolve.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000` with a locally trusted certificate. The manifest URLs `https://localhost:3000/...` are for sideloading (loading an add-in from your own computer). They are not a hosted service.
3. In Excel, use **Insert > Add-ins > Upload My Add-in** and select the built `manifest.xml`. Wait for the runtime to load. Then type a formula such as `=SPECIAL.ERF(0.5)`.
4. As a separate check, run `office-addin-manifest validate target/excel/dist/manifest.xml` with a validator that you installed.

Owner steps 2 to 4 are not run by the gate. The gate runs the offline build and local checks only. Use an Excel version that supports custom functions and the shared runtime. The examples use a comma between arguments. Use the separator that your Excel locale needs.

## Quick start

Type these formulas in cells. The right side shows the cell value to 12 significant digits. The `#NUM!` row shows an error cell, with the message that Excel shows when you hover over the cell. The last row is a test of the add-in, not a formula: it makes a bad call on purpose to show `#VALUE!`. Run the example script from the Technical notes to see it.

<!-- expected output of excel/examples/example.ts -->

```text
Formula / diagnostic | Cell value (12 significant digits)
=SPECIAL.GAMMA(4.5) | 11.6317283966
=SPECIAL.ERF(0.5) | 0.520499877813
=SPECIAL.GAMMA_P(2.5,1.5) | 0.300014164121
=SPECIAL.BETA_INC(2.5,3.5,0.4) | 0.486904191526
=SPECIAL.ZETA(2) | 1.64493406685
=SPECIAL.GAMMA(-3) | #NUM!: no_value (code 2): the argument is a pole of the function
Engine bad call (diagnostic) | #VALUE!: bad_call (code 100): wrong argument count
```

To handle an error in a sheet, use the Excel function `IFERROR`, for example `=IFERROR(SPECIAL.GAMMA(A1), "no value")`.

## Functions

Use `=SPECIAL.<NAME>(arguments)` in a cell. All inputs and outputs have no unit. Convert physical values before the call. Every number argument must be finite. An argument can be a number, a cell or a formula that gives one number. A range of cells is not an input: each function takes single values. To calculate many values, fill the formula down a column.

| Excel name | Arguments | Section |
|---|---|---|
| `SPECIAL.BETA` | `a, b` | [beta](#beta) |
| `SPECIAL.BETA_INC` | `a, b, x` | [beta_inc](#beta_inc) |
| `SPECIAL.BETA_INC_C` | `a, b, x` | [beta_inc_c](#beta_inc_c) |
| `SPECIAL.BETA_INC_INV` | `a, b, p` | [beta_inc_inv](#beta_inc_inv) |
| `SPECIAL.BINOMIAL` | `n, k` | [binomial](#binomial) |
| `SPECIAL.BINOMIAL_CDF` | `k, n, p` | [binomial_cdf](#binomial_cdf) |
| `SPECIAL.DAWSON` | `x` | [dawson](#dawson) |
| `SPECIAL.DIGAMMA` | `x` | [digamma](#digamma) |
| `SPECIAL.DILOG` | `x` | [dilog](#dilog) |
| `SPECIAL.DIRICHLET_ETA` | `s` | [dirichlet_eta](#dirichlet_eta) |
| `SPECIAL.ERF` | `x` | [erf](#erf) |
| `SPECIAL.ERF_INV` | `p` | [erf_inv](#erf_inv) |
| `SPECIAL.ERFC` | `x` | [erfc](#erfc) |
| `SPECIAL.ERFC_INV` | `q` | [erfc_inv](#erfc_inv) |
| `SPECIAL.ERFCX` | `x` | [erfcx](#erfcx) |
| `SPECIAL.ERFI` | `x` | [erfi](#erfi) |
| `SPECIAL.EXPINT_E1` | `x` | [expint_e1](#expint_e1) |
| `SPECIAL.EXPINT_EN` | `n, x` | [expint_en](#expint_en) |
| `SPECIAL.F_CDF` | `d1, d2, x` | [f_cdf](#f_cdf) |
| `SPECIAL.F_SF` | `d1, d2, x` | [f_sf](#f_sf) |
| `SPECIAL.GAMMA` | `x` | [gamma](#gamma) |
| `SPECIAL.GAMMA_P` | `a, x` | [gamma_p](#gamma_p) |
| `SPECIAL.GAMMA_P_INV` | `a, p` | [gamma_p_inv](#gamma_p_inv) |
| `SPECIAL.GAMMA_Q` | `a, x` | [gamma_q](#gamma_q) |
| `SPECIAL.GAMMA_Q_INV` | `a, q` | [gamma_q_inv](#gamma_q_inv) |
| `SPECIAL.GAMMA_RATIO` | `a, b` | [gamma_ratio](#gamma_ratio) |
| `SPECIAL.GAMMA_SIGN` | `x` | [gamma_sign](#gamma_sign) |
| `SPECIAL.HURWITZ_ZETA` | `s, q` | [hurwitz_zeta](#hurwitz_zeta) |
| `SPECIAL.LN_BETA` | `a, b` | [ln_beta](#ln_beta) |
| `SPECIAL.LN_BINOMIAL` | `n, k` | [ln_binomial](#ln_binomial) |
| `SPECIAL.LN_ERFC` | `x` | [ln_erfc](#ln_erfc) |
| `SPECIAL.LN_GAMMA` | `x` | [ln_gamma](#ln_gamma) |
| `SPECIAL.LN_NORMAL_CDF` | `x` | [ln_normal_cdf](#ln_normal_cdf) |
| `SPECIAL.LN_NORMAL_QUANTILE` | `ln_p` | [ln_normal_quantile](#ln_normal_quantile) |
| `SPECIAL.LN_POCHHAMMER` | `x, n` | [ln_pochhammer](#ln_pochhammer) |
| `SPECIAL.NORMAL_CDF` | `x` | [normal_cdf](#normal_cdf) |
| `SPECIAL.NORMAL_QUANTILE` | `p` | [normal_quantile](#normal_quantile) |
| `SPECIAL.NORMAL_QUANTILE_UPPER` | `q` | [normal_quantile_upper](#normal_quantile_upper) |
| `SPECIAL.POCHHAMMER` | `x, n` | [pochhammer](#pochhammer) |
| `SPECIAL.POLYGAMMA` | `n, x` | [polygamma](#polygamma) |
| `SPECIAL.STUDENT_T_CDF` | `df, t` | [student_t_cdf](#student_t_cdf) |
| `SPECIAL.TRIGAMMA` | `x` | [trigamma](#trigamma) |
| `SPECIAL.ZETA` | `s` | [zeta](#zeta) |
| `SPECIAL.ZETAC` | `s` | [zetac](#zetac) |

### `beta`

- **In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.
- **Call:** `=SPECIAL.BETA(a, b)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | number (`f64`) | none | shape | Must be finite and greater than 0. |
  | `b` | number (`f64`) | none | shape | Must be finite and greater than 0. |

- **Result:** a number in the cell, no unit. The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).
- **Errors:**
  - `#NUM!`: `a` or `b` is not finite or not above 0. Use an input inside the limits in the Inputs table.
  - `#NUM!`: The result is larger than the biggest number of the type. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.BETA(2.5, 3.5) | 0.0368155389093
```

- **Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

### `beta_inc`

- **In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.
- **Call:** `=SPECIAL.BETA_INC(a, b, x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | number (`f64`) | none | shape | Must be finite and greater than 0. |
  | `b` | number (`f64`) | none | shape | Must be finite and greater than 0. |
  | `x` | number (`f64`) | none | upper limit | Must be finite and from 0 to 1. |

- **Result:** a number in the cell, no unit. A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`.
- **Errors:**
  - `#NUM!`: `a`, `b` or `x` is not valid. Use an input inside the limits in the Inputs table.
  - `#VALUE!`: The continued fraction does not converge. Use less extreme inputs.
  - `#NUM!`: The result is not finite. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.BETA_INC(2.5, 3.5, 0.4) | 0.486904191526
```

- **Method:** A continued fraction, with a swap of the two shapes when `x` is large.

### `beta_inc_c`

- **In plain words:** Gives the chance that a beta-distributed random value is more than `x`. It is 1 minus beta_inc, kept exact when that chance is small.
- **Call:** `=SPECIAL.BETA_INC_C(a, b, x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | number (`f64`) | none | shape | Finite and greater than 0. |
  | `b` | number (`f64`) | none | shape | Finite and greater than 0. |
  | `x` | number (`f64`) | none | upper limit | Finite, from 0 to 1. |

- **Result:** a number in the cell, no unit. A value from 0 to 1.
- **Errors:**
  - `#NUM!`: `a`, `b` or `x` is not valid. Use an input inside the limits in the Inputs table.
  - `#VALUE!`: The continued fraction does not converge. Use less extreme inputs.
- **Example:**

```text
=SPECIAL.BETA_INC_C(2.5, 3.5, 0.4) | 0.513095808474
```

- **Method:** The same continued fraction as beta_inc, for the upper tail.

### `beta_inc_inv`

- **In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.
- **Call:** `=SPECIAL.BETA_INC_INV(a, b, p)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | number (`f64`) | none | shape | Must be finite and greater than 0. |
  | `b` | number (`f64`) | none | shape | Must be finite and greater than 0. |
  | `p` | number (`f64`) | none | a chance | Must be finite and from 0 to 1. Do not use percent. |

- **Result:** a number in the cell, no unit. The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`.
- **Errors:**
  - `#NUM!`: `a`, `b` or `p` is not valid. Use an input inside the limits in the Inputs table.
  - `#VALUE!`: The solver does not converge. Use less extreme inputs.
  - `#NUM!`: A step has no finite value. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.BETA_INC_INV(2.5, 3.5, 0.5) | 0.406844940893
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails. --- **[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library. Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option. <!-- user-page -->

### `binomial`

- **In plain words:** Gives the binomial coefficient: the number of ways to choose `k` items from `n` items. Real `n` and `k` are allowed.
- **Call:** `=SPECIAL.BINOMIAL(n, k)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | number (`f64`) | none | real number | Finite and greater than -1. n - k must be greater than -1. |
  | `k` | number (`f64`) | none | real number | Finite and greater than -1. n - k must be greater than -1. |

- **Result:** a number in the cell, no unit. The binomial coefficient.
- **Errors:**
  - `#NUM!`: `n` or `k` is not valid. Use an input inside the limits in the Inputs table.
  - `#NUM!`: The result is too large for the type. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.BINOMIAL(10, 3) | 120.000000000
```

- **Method:** The gamma function: gamma(n + 1) / (gamma(k + 1) gamma(n - k + 1)).

### `binomial_cdf`

- **In plain words:** Gives the chance of `k` successes or fewer in `n` tries, when each try succeeds with the chance `p`.
- **Call:** `=SPECIAL.BINOMIAL_CDF(k, n, p)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | number (`f64`) | none | success count | Finite and a whole number. |
  | `n` | number (`f64`) | none | number of tries | Finite, a whole number, 0 or more. |
  | `p` | number (`f64`) | none | chance of success | Finite, from 0 to 1. |

- **Result:** a number in the cell, no unit. A value from 0 to 1.
- **Errors:**
  - `#NUM!`: `k`, `n` or `p` is not valid. Use an input inside the limits in the Inputs table.
- **Example:**

```text
=SPECIAL.BINOMIAL_CDF(3, 10, 0.5) | 0.171875000000
```

- **Method:** The incomplete beta function, beta_inc.

### `dawson`

- **In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.
- **Call:** `=SPECIAL.DAWSON(x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number (`f64`) | none | a real number | Must be finite. |

- **Result:** a number in the cell, no unit. The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.
- **Errors:**
  - `#NUM!`: `x` is not finite. Use an input inside the limits in the Inputs table.
- **Example:**

```text
=SPECIAL.DAWSON(1) | 0.538079506913
```

- **Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

### `digamma`

- **In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.
- **Call:** `=SPECIAL.DIGAMMA(x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number (`f64`) | none | a real number | Must be finite. |

- **Result:** a number in the cell, no unit. The value of digamma at `x`.
- **Errors:**
  - `#NUM!`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `#NUM!`: `x` is 0 or a negative whole number. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.DIGAMMA(1) | -0.577215664902
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `dilog`

- **In plain words:** Gives the dilogarithm: the sum of x^k / k^2 for k = 1, 2, 3 and so on, continued to all `x` up to 1.
- **Call:** `=SPECIAL.DILOG(x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number (`f64`) | none | real number | Finite and 1 or less. |

- **Result:** a number in the cell, no unit. The value of the dilogarithm at `x`.
- **Errors:**
  - `#NUM!`: `x` is not valid. Use an input inside the limits in the Inputs table.
- **Example:**

```text
=SPECIAL.DILOG(0.5) | 0.582240526465
```

- **Method:** A series, with identities that move `x` into the range where the series works.

### `dirichlet_eta`

- **In plain words:** Gives the Dirichlet eta function: the sum of (-1)^(k+1) / k^s for k = 1, 2, 3 and so on. It is the alternating form of zeta.
- **Call:** `=SPECIAL.DIRICHLET_ETA(s)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | number (`f64`) | none | real exponent | Finite. |

- **Result:** a number in the cell, no unit. The value of eta at `s`.
- **Errors:**
  - `#NUM!`: `s` is not valid. Use an input inside the limits in the Inputs table.
- **Example:**

```text
=SPECIAL.DIRICHLET_ETA(2) | 0.822467033424
```

- **Method:** The relation eta(s) = (1 - 2^(1 - s)) zeta(s).

### `erf`

- **In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.
- **Call:** `=SPECIAL.ERF(x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number (`f64`) | none | a real number | Must be finite. |

- **Result:** a number in the cell, no unit. A value from -1 to 1. It is 0 at `x = 0`.
- **Errors:**
  - `#NUM!`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `#VALUE!`: The continued fraction does not converge; this is rare. Use less extreme inputs.
- **Example:**

```text
=SPECIAL.ERF(0.5) | 0.520499877813
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erf_inv`

- **In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.
- **Call:** `=SPECIAL.ERF_INV(p)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number (`f64`) | none | a value of the error function | Must be finite and from -1 to 1. |

- **Result:** a number in the cell, no unit. The `x` with `erf(x) = p`.
- **Errors:**
  - `#NUM!`: `p` is not finite or is outside -1 to 1. Use an input inside the limits in the Inputs table.
  - `p` is exactly -1 or 1 (no value, because the answer is infinite).
  - `#VALUE!`: The solver does not stop within 100 steps. Use less extreme inputs.
- **Example:**

```text
=SPECIAL.ERF_INV(0.5) | 0.476936276204
```

- **Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

### `erfc`

- **In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.
- **Call:** `=SPECIAL.ERFC(x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number (`f64`) | none | a real number | Must be finite. |

- **Result:** a number in the cell, no unit. A value from 0 to 2.
- **Errors:**
  - `#NUM!`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `#VALUE!`: The continued fraction does not converge; this is rare. Use less extreme inputs.
- **Example:**

```text
=SPECIAL.ERFC(1.5) | 0.0338948535247
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfc_inv`

- **In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.
- **Call:** `=SPECIAL.ERFC_INV(q)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | number (`f64`) | none | a value of the complementary error function | Must be finite and from 0 to 2. |

- **Result:** a number in the cell, no unit. The `x` with `erfc(x) = q`.
- **Errors:**
  - `#NUM!`: `q` is not finite or is outside 0 to 2. Use an input inside the limits in the Inputs table.
  - `q` is exactly 0 or 2 (no value, because the answer is infinite).
  - `#VALUE!`: The solver does not stop within 100 steps. Use less extreme inputs.
- **Example:**

```text
=SPECIAL.ERFC_INV(0.5) | 0.476936276204
```

- **Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

### `erfcx`

- **In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.
- **Call:** `=SPECIAL.ERFCX(x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number (`f64`) | none | a real number | Must be finite. |

- **Result:** a number in the cell, no unit. A positive value. It is 1 at `x = 0`.
- **Errors:**
  - `#NUM!`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `#NUM!`: The result is larger than the biggest number of the type, for a very negative `x`. Move the input away from the pole or the end point, or use a smaller input.
  - `#VALUE!`: The continued fraction does not converge. Use less extreme inputs.
- **Example:**

```text
=SPECIAL.ERFCX(10) | 0.0561409927438
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfi`

- **In plain words:** Gives the imaginary error function. It is the error function with an imaginary input, divided by i. It grows very fast for large positive `x`.
- **Call:** `=SPECIAL.ERFI(x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number (`f64`) | none | real number | Finite. |

- **Result:** a number in the cell, no unit. The value of erfi at `x`. It has the sign of `x`.
- **Errors:**
  - `#NUM!`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `#NUM!`: The result is too large for the type. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.ERFI(0.5) | 0.614952094697
```

- **Method:** erfi(x) is 2 / sqrt(pi) times the integral of exp(t^2) from 0 to x.

### `expint_e1`

- **In plain words:** Gives the exponential integral E1. It is the integral of exp(-t) / t for t from `x` to infinity.
- **Call:** `=SPECIAL.EXPINT_E1(x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number (`f64`) | none | real number | Finite and 0 or more. Zero is a pole. |

- **Result:** a number in the cell, no unit. The value of E1 at `x`.
- **Errors:**
  - `#NUM!`: `x` is not valid. Use an input inside the limits in the Inputs table.
  - `#NUM!`: `x` is 0. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.EXPINT_E1(1.5) | 0.100019582407
```

- **Method:** The integral that defines the function, with a series and a continued fraction.

### `expint_en`

- **In plain words:** Gives the exponential integral of whole order `n`. It is the integral of exp(-x t) / t^n for t from 1 to infinity.
- **Call:** `=SPECIAL.EXPINT_EN(n, x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | whole number | none | order | A whole number from 0 to 1000. |
  | `x` | number (`f64`) | none | real number | Finite and 0 or more. Zero is a pole when n is 0 or 1. |

- **Result:** a number in the cell, no unit. The value of the exponential integral.
- **Errors:**
  - `#NUM!`: `n` or `x` is not valid. Use an input inside the limits in the Inputs table.
  - `#NUM!`: `x` is 0 and `n` is 0 or 1. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.EXPINT_EN(2, 1.5) | 0.0731007865385
```

- **Method:** The integral that defines the function, with a series and a continued fraction.

### `f_cdf`

- **In plain words:** Gives the chance that an F random value is at most `x`. Use it for the p-value of an F test (a test that compares two spreads).
- **Call:** `=SPECIAL.F_CDF(d1, d2, x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d1` | number (`f64`) | none | numerator degrees of freedom | Finite and greater than 0. |
  | `d2` | number (`f64`) | none | denominator degrees of freedom | Finite and greater than 0. |
  | `x` | number (`f64`) | none | test value | Finite and 0 or more. |

- **Result:** a number in the cell, no unit. A value from 0 to 1.
- **Errors:**
  - `#NUM!`: `d1`, `d2` or `x` is not valid. Use an input inside the limits in the Inputs table.
- **Example:**

```text
=SPECIAL.F_CDF(4, 10, 2.5) | 0.890625000000
```

- **Method:** The incomplete beta function, beta_inc, with the shapes d1 / 2 and d2 / 2.

### `f_sf`

- **In plain words:** Gives the chance that an F random value is more than `x`. Use it when you need the small upper tail, for example a p-value.
- **Call:** `=SPECIAL.F_SF(d1, d2, x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d1` | number (`f64`) | none | numerator degrees of freedom | Finite and greater than 0. |
  | `d2` | number (`f64`) | none | denominator degrees of freedom | Finite and greater than 0. |
  | `x` | number (`f64`) | none | test value | Finite and 0 or more. |

- **Result:** a number in the cell, no unit. A value from 0 to 1.
- **Errors:**
  - `#NUM!`: `d1`, `d2` or `x` is not valid. Use an input inside the limits in the Inputs table.
- **Example:**

```text
=SPECIAL.F_SF(4, 10, 2.5) | 0.109375000000
```

- **Method:** The upper tail of the incomplete beta function, beta_inc_c.

### `gamma`

- **In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.
- **Call:** `=SPECIAL.GAMMA(x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number (`f64`) | none | a real number | Must be finite (not NaN and not infinite). |

- **Result:** a number in the cell, no unit. The value of gamma at `x`. It is negative for some negative `x`.
- **Errors:**
  - `#NUM!`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `#NUM!`: `x` is 0 or a negative whole number. Move the input away from the pole or the end point, or use a smaller input.
  - `#NUM!`: The result is larger than the biggest number of the type; for `f64` this starts at about `x = 171.62`. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.GAMMA(4.5) | 11.6317283966
```

- **Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

### `gamma_p`

- **In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.
- **Call:** `=SPECIAL.GAMMA_P(a, x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | number (`f64`) | none | shape | Must be finite and greater than 0. |
  | `x` | number (`f64`) | none | upper limit | Must be finite and at least 0. |

- **Result:** a number in the cell, no unit. A value from 0 to 1 (the regularized lower incomplete gamma function).
- **Errors:**
  - `#NUM!`: `a` is not finite or not above 0. Use an input inside the limits in the Inputs table.
  - `#NUM!`: `x` is not finite or is negative. Use an input inside the limits in the Inputs table.
  - `#VALUE!`: A series or fraction does not converge. Use less extreme inputs.
  - `#NUM!`: The tail is not finite. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.GAMMA_P(2.5, 1.5) | 0.300014164121
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gamma_p_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.
- **Call:** `=SPECIAL.GAMMA_P_INV(a, p)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | number (`f64`) | none | shape | Must be finite and greater than 0. |
  | `p` | number (`f64`) | none | a chance | Must be finite and from 0 to 1. |

- **Result:** a number in the cell, no unit. The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0.
- **Errors:**
  - `#NUM!`: `a` or `p` is not valid. Use an input inside the limits in the Inputs table.
  - `p` is exactly 1 (no value, because the answer is infinite).
  - `#VALUE!`: The solver does not converge. Use less extreme inputs.
- **Example:**

```text
=SPECIAL.GAMMA_P_INV(2.5, 0.3) | 1.49995406638
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `gamma_q`

- **In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.
- **Call:** `=SPECIAL.GAMMA_Q(a, x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | number (`f64`) | none | shape | Must be finite and greater than 0. |
  | `x` | number (`f64`) | none | lower limit | Must be finite and at least 0. |

- **Result:** a number in the cell, no unit. A value from 0 to 1. It is `1 - gamma_p(a, x)`.
- **Errors:**
  - `#NUM!`: `a` is not finite or not above 0. Use an input inside the limits in the Inputs table.
  - `#NUM!`: `x` is not finite or is negative. Use an input inside the limits in the Inputs table.
  - `#VALUE!`: A series or fraction does not converge. Use less extreme inputs.
  - `#NUM!`: The tail is not finite. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.GAMMA_Q(2.5, 1.5) | 0.699985835879
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gamma_q_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.
- **Call:** `=SPECIAL.GAMMA_Q_INV(a, q)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | number (`f64`) | none | shape | Must be finite and greater than 0. |
  | `q` | number (`f64`) | none | a chance | Must be finite and from 0 to 1. |

- **Result:** a number in the cell, no unit. The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1.
- **Errors:**
  - `#NUM!`: `a` or `q` is not valid. Use an input inside the limits in the Inputs table.
  - `q` is exactly 0 (no value, because the answer is infinite).
  - `#VALUE!`: The solver does not converge. Use less extreme inputs.
- **Example:**

```text
=SPECIAL.GAMMA_Q_INV(2.5, 0.99) | 0.277149038364
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `gamma_ratio`

- **In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.
- **Call:** `=SPECIAL.GAMMA_RATIO(a, b)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | number (`f64`) | none | no unit | Must be finite and greater than 0. |
  | `b` | number (`f64`) | none | no unit | Must be finite and greater than 0. |

- **Result:** a number in the cell, no unit. The value of gamma(a) / gamma(b).
- **Errors:**
  - `#NUM!`: `a` or `b` is not finite or not above 0. Use an input inside the limits in the Inputs table.
  - `#NUM!`: The result is larger than the biggest number of the type. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.GAMMA_RATIO(10.5, 10) | 3.12301143339
```

- **Method:** It takes the difference of two log-gamma values in a way that loses few digits.

### `gamma_sign`

- **In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.
- **Call:** `=SPECIAL.GAMMA_SIGN(x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number (`f64`) | none | a real number | Must be finite. |

- **Result:** a number in the cell, no unit. `1` if gamma(x) is positive, `-1` if it is negative.
- **Errors:**
  - `#NUM!`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `#NUM!`: `x` is 0 or a negative whole number. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.GAMMA_SIGN(-2.5) | -1.00000000000
```

- **Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

### `hurwitz_zeta`

- **In plain words:** Gives the Hurwitz zeta function: the sum of 1 / (q + k)^s for k = 0, 1, 2 and so on.
- **Call:** `=SPECIAL.HURWITZ_ZETA(s, q)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | number (`f64`) | none | exponent | Finite and greater than 1. |
  | `q` | number (`f64`) | none | shift | Finite and greater than 0. |

- **Result:** a number in the cell, no unit. The value of the sum.
- **Errors:**
  - `#NUM!`: `s` or `q` is not valid. Use an input inside the limits in the Inputs table.
- **Example:**

```text
=SPECIAL.HURWITZ_ZETA(2, 1.5) | 0.934802200545
```

- **Method:** A sum of terms, with a correction for the rest of the sum.

### `ln_beta`

- **In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.
- **Call:** `=SPECIAL.LN_BETA(a, b)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | number (`f64`) | none | shape | Must be finite and greater than 0. |
  | `b` | number (`f64`) | none | shape | Must be finite and greater than 0. |

- **Result:** a number in the cell, no unit. The value of ln(beta(a, b)).
- **Errors:**
  - `#NUM!`: `a` or `b` is not finite or not above 0. Use an input inside the limits in the Inputs table.
  - `#NUM!`: The result is not finite in the type. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.LN_BETA(100, 200) | -192.134192275
```

- **Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

### `ln_binomial`

- **In plain words:** Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too large to store.
- **Call:** `=SPECIAL.LN_BINOMIAL(n, k)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | number (`f64`) | none | real number | Finite and greater than -1. n - k must be greater than -1. |
  | `k` | number (`f64`) | none | real number | Finite and greater than -1. n - k must be greater than -1. |

- **Result:** a number in the cell, no unit. The value of ln of the binomial coefficient.
- **Errors:**
  - `#NUM!`: `n` or `k` is not valid. Use an input inside the limits in the Inputs table.
- **Example:**

```text
=SPECIAL.LN_BINOMIAL(100, 40) | 64.7905624171
```

- **Method:** The log-gamma function: ln_gamma(n + 1) - ln_gamma(k + 1) - ln_gamma(n - k + 1).

### `ln_erfc`

- **In plain words:** Gives the natural logarithm of erfc. Use it when erfc is too small to store.
- **Call:** `=SPECIAL.LN_ERFC(x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number (`f64`) | none | real number | Finite. Positive infinity gives no value. |

- **Result:** a number in the cell, no unit. The value of ln(erfc(x)).
- **Errors:**
  - `#NUM!`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `#NUM!`: The result has no finite value. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.LN_ERFC(5) | -27.2008895455
```

- **Method:** The logarithm of the complementary error function, kept exact for large `x`.

### `ln_gamma`

- **In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.
- **Call:** `=SPECIAL.LN_GAMMA(x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number (`f64`) | none | a real number | Must be finite. |

- **Result:** a number in the cell, no unit. The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.
- **Errors:**
  - `#NUM!`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `#NUM!`: `x` is 0 or a negative whole number. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.LN_GAMMA(1000) | 5905.22042321
```

- **Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

### `ln_normal_cdf`

- **In plain words:** Gives the natural logarithm of the standard normal chance below `x`. Use it when that chance is too small to store.
- **Call:** `=SPECIAL.LN_NORMAL_CDF(x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number (`f64`) | none | real number, in units of the spread | Finite. |

- **Result:** a number in the cell, no unit. The value of ln(normal_cdf(x)). It is 0 or less.
- **Errors:**
  - `#NUM!`: `x` is not finite. Use an input inside the limits in the Inputs table.
- **Example:**

```text
=SPECIAL.LN_NORMAL_CDF(-10) | -53.2312851505
```

- **Method:** The logarithm of normal_cdf, kept exact for very negative `x`.

### `ln_normal_quantile`

- **In plain words:** Answers this question: which `x` gives a normal chance with the natural logarithm `ln_p`? Use it when the chance is too small to store.
- **Call:** `=SPECIAL.LN_NORMAL_QUANTILE(ln_p)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ln_p` | number (`f64`) | none | natural logarithm of a chance | Finite and 0 or less. Zero gives no value. |

- **Result:** a number in the cell, no unit. The `x` with `ln(normal_cdf(x)) = ln_p`.
- **Errors:**
  - `#NUM!`: `ln_p` is not valid. Use an input inside the limits in the Inputs table.
  - `#NUM!`: `ln_p` is 0. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.LN_NORMAL_QUANTILE(-2) | -1.10151962850
```

- **Method:** The inverse of ln_normal_cdf.

### `ln_pochhammer`

- **In plain words:** Gives the natural logarithm of the rising factorial. Use it when the rising factorial is too large to store.
- **Call:** `=SPECIAL.LN_POCHHAMMER(x, n)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number (`f64`) | none | start value | Finite and greater than 0. |
  | `n` | number (`f64`) | none | number of steps | Finite and 0 or more. |

- **Result:** a number in the cell, no unit. The value of ln of pochhammer(x, n).
- **Errors:**
  - `#NUM!`: `x` or `n` is not valid. Use an input inside the limits in the Inputs table.
- **Example:**

```text
=SPECIAL.LN_POCHHAMMER(2.5, 10) | 18.4496646415
```

- **Method:** The log-gamma function: ln_gamma(x + n) - ln_gamma(x).

### `normal_cdf`

- **In plain words:** Gives the chance that a standard normal random value is at most `x`. A standard normal value has mean 0 and spread 1.
- **Call:** `=SPECIAL.NORMAL_CDF(x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number (`f64`) | none | real number, in units of the spread | Finite. |

- **Result:** a number in the cell, no unit. A value from 0 to 1.
- **Errors:**
  - `#NUM!`: `x` is not finite. Use an input inside the limits in the Inputs table.
- **Example:**

```text
=SPECIAL.NORMAL_CDF(1.5) | 0.933192798731
```

- **Method:** normal_cdf(x) is erfc(-x / sqrt(2)) / 2.

### `normal_quantile`

- **In plain words:** Answers this question: which `x` gives `normal_cdf(x) = p`? Use it to find a limit for a given chance.
- **Call:** `=SPECIAL.NORMAL_QUANTILE(p)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number (`f64`) | none | chance | Finite, from 0 to 1. The ends 0 and 1 give no value. |

- **Result:** a number in the cell, no unit. The `x` with `normal_cdf(x) = p`.
- **Errors:**
  - `#NUM!`: `p` is not valid. Use an input inside the limits in the Inputs table.
  - `#NUM!`: `p` is 0 or 1. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.NORMAL_QUANTILE(0.975) | 1.95996398454
```

- **Method:** The inverse of normal_cdf.

### `normal_quantile_upper`

- **In plain words:** Answers this question: which `x` leaves the chance `q` above it? Use it when you know the upper tail chance.
- **Call:** `=SPECIAL.NORMAL_QUANTILE_UPPER(q)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | number (`f64`) | none | upper tail chance | Finite, from 0 to 1. The ends 0 and 1 give no value. |

- **Result:** a number in the cell, no unit. The `x` with `1 - normal_cdf(x) = q`.
- **Errors:**
  - `#NUM!`: `q` is not valid. Use an input inside the limits in the Inputs table.
  - `#NUM!`: `q` is 0 or 1. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.NORMAL_QUANTILE_UPPER(0.025) | 1.95996398454
```

- **Method:** The inverse of the upper tail of the normal distribution.

### `pochhammer`

- **In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.
- **Call:** `=SPECIAL.POCHHAMMER(x, n)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number (`f64`) | none | start of the product | Must be finite and greater than 0. |
  | `n` | number (`f64`) | none | count of factors | Must be finite and at least 0. |

- **Result:** a number in the cell, no unit. The value of gamma(x + n) / gamma(x).
- **Errors:**
  - `#NUM!`: `x` is not finite or not above 0. Use an input inside the limits in the Inputs table.
  - `#NUM!`: `n` is not finite or below 0. Use an input inside the limits in the Inputs table.
  - `#NUM!`: The result is larger than the biggest number of the type. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.POCHHAMMER(2.5, 4) | 216.562500000
```

- **Method:** It uses the gamma ratio method.

### `polygamma`

- **In plain words:** Gives the derivative of digamma of order `n`. Order 0 is digamma and order 1 is trigamma.
- **Call:** `=SPECIAL.POLYGAMMA(n, x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | whole number | none | order | A whole number from 0 to 64. |
  | `x` | number (`f64`) | none | real number | Finite. Must be greater than 0 when n is 2 or more. Poles give no value. |

- **Result:** a number in the cell, no unit. The value of the polygamma function.
- **Errors:**
  - `#NUM!`: `n` or `x` is not valid. Use an input inside the limits in the Inputs table.
  - `#NUM!`: `x` is a pole. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.POLYGAMMA(2, 3.5) | -0.108204051642
```

- **Method:** The Hurwitz zeta function: the n-th derivative is (-1)^(n+1) n! times hurwitz_zeta(n + 1, x).

### `student_t_cdf`

- **In plain words:** Gives the chance that a Student t random value is at most `t`. Use it for the p-value of a t test.
- **Call:** `=SPECIAL.STUDENT_T_CDF(df, t)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `df` | number (`f64`) | none | degrees of freedom | Finite and greater than 0. |
  | `t` | number (`f64`) | none | test value | Finite. |

- **Result:** a number in the cell, no unit. A value from 0 to 1.
- **Errors:**
  - `#NUM!`: `df` or `t` is not valid. Use an input inside the limits in the Inputs table.
- **Example:**

```text
=SPECIAL.STUDENT_T_CDF(5, 2) | 0.949030260585
```

- **Method:** The incomplete beta function, beta_inc, with the shapes df / 2 and 1 / 2.

### `trigamma`

- **In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.
- **Call:** `=SPECIAL.TRIGAMMA(x)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number (`f64`) | none | a real number | Must be finite. |

- **Result:** a number in the cell, no unit. The value of trigamma at `x`. It is positive for `x > 0`.
- **Errors:**
  - `#NUM!`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `#NUM!`: `x` is 0 or a negative whole number. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.TRIGAMMA(1) | 1.64493406685
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `zeta`

- **In plain words:** Gives the Riemann zeta function: the sum of 1 / k^s for k = 1, 2, 3 and so on, continued to all real `s`.
- **Call:** `=SPECIAL.ZETA(s)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | number (`f64`) | none | real exponent | Finite. The value 1 is a pole and gives no value. |

- **Result:** a number in the cell, no unit. The value of zeta at `s`.
- **Errors:**
  - `#NUM!`: `s` is not finite. Use an input inside the limits in the Inputs table.
  - `#NUM!`: `s` is 1. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.ZETA(2) | 1.64493406685
```

- **Method:** A sum of terms and a reflection formula for negative `s`.

### `zetac`

- **In plain words:** Gives zeta(s) - 1. Use it when `s` is large and zeta(s) is very close to 1.
- **Call:** `=SPECIAL.ZETAC(s)`
- **Inputs:** a number or a cell with one value each (no range).

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | number (`f64`) | none | real exponent | Finite. The value 1 is a pole and gives no value. |

- **Result:** a number in the cell, no unit. The value of zeta(s) - 1.
- **Errors:**
  - `#NUM!`: `s` is not finite. Use an input inside the limits in the Inputs table.
  - `#NUM!`: `s` is 1. Move the input away from the pole or the end point, or use a smaller input.
- **Example:**

```text
=SPECIAL.ZETAC(10) | 0.000994575127818
```

- **Method:** The same method as zeta, with the 1 taken out of the sum.

## Errors

| Kind of error | Excel cell | Cause |
|---|---|---|
| `invalid_input` | `#NUM!` | An argument is outside its limits, is not finite, or is an invalid whole-number order. |
| `no_value` | `#NUM!` | The input is a pole, or the result is too large to store, or the input is an end point that has no finite result. |
| `no_convergence` | `#VALUE!` | The calculation did not finish in its step limit. |
| `null_pointer`, `panic`, `unknown_error`, `bad_call` | `#VALUE!` | The add-in or its engine failed. |

Excel shows the full message when you hover over the cell. The message has the kind, the status code, and the argument name and reason when they exist. For example, `=SPECIAL.GAMMA(-3)` gives `#NUM!` with the explanation that the argument is a pole. The add-in never replaces an error with a number. No kind of error gives `#N/A` today.

## Number types

- All worksheet functions use double precision (`f64`). An Excel number is a double.
- A whole-number order, such as `n` in `EXPINT_EN` and `POLYGAMMA`, is an Excel number with a whole value. `EXPINT_EN` takes `n` from 0 to 1000 and `POLYGAMMA` takes `n` from 0 to 64.
- Text, empty cells and booleans are not numbers for these functions.
- There is no single-precision (`f32`) function.

## Accuracy

The worksheet functions call the same Rust code as the other languages. The results have the same bits as the Rust results. The tests replay every reference row in `f64` and compare the bits and the error kinds. The reference rows come from mpmath at 60 or more digits, other identities and scipy.special. They cover the 21 root functions with 4,057 rows in `f64`. The largest error is 6.312 in the unit `eps * scale` (`beta`), where `scale` includes the sensitivity of the input. These are results at the tested inputs, not a guarantee over the whole domain. Excel can show fewer digits than the cell holds. See the [validation report](https://github.com/ricemath/ricemath-special/blob/main/docs/validation-report.json).

## Release notes

Newest first. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-special/blob/main/CHANGELOG.md).

- **Unreleased:** plain-language pages for each function and a page for each language.
- **0.1.1 (2026-12-08):** the Office add-in has 44 worksheet functions in the `SPECIAL` namespace. The XLL add-in is for 64-bit Excel for Windows. Both are in this repository only, not in a package registry.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-special/issues). For the XLL add-in, see [Excel XLL](https://github.com/ricemath/ricemath-special/blob/main/docs/excel-xll.md).

## Technical notes

### Status

Nothing is published: no AppSource listing and no npm release. The package is private. The Office.js function, metadata, manifest, runtime and build rows are present. The native XLL is a separate binding.

### How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and `register.js`. After Office is ready, registration fetches the adjacent `ricemath_special_wasm.wasm`, loads it with `wasm/js/special.js`, calls `setEngine`, installs the Office error factory and links every id. A failed module fetch stops the link. The worksheet functions call the `f64` methods of the wrapper; the wrapper calls the Rust bits in `wasm/`, which call the core crate. TypeScript does no special-function calculation.

`excel/generated/functions.json` comes from the JSDoc in `excel/src/functions.ts`, through `excel/tools/addin.mjs functions-json`. It gives names, descriptions, parameters and result types. The manifest connects that metadata and the runtime to the namespace `SPECIAL`. The build checks the metadata and the manifest, emits JavaScript and copies the wrapper, module and page in their relative layout. It does not bundle Office.js and does not publish an add-in.

The adapter passes the full error message to `CustomFunctions.Error`. Exceptions other than `SpecialError` pass through the adapter; a raw WebAssembly trap is not converted.

### Build and sideload

The install steps are in the Install section. These steps are owner steps and are not run by the gate as a sideload workflow. The gate does not install packages, start an HTTPS server, upload a manifest or validate it online.

### Lint and tests

Install host tooling outside the repository (owner setup):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The gate adds the `node_modules/.bin` of that directory to `PATH`; `RICEMATH_JS_TOOLS` can select another prefix. Node 22 with type stripping runs the TypeScript tests without Excel. No runtime npm dependency is installed. Run `nice -n 10 tools/gate.sh` from the checkout. Its Excel steps are:

- `Excel: functions.json matches the JSDoc`: checks the generated metadata against the source comments.
- `Excel: tsc --strict --noEmit`: checks the functions and the Node test types.
- `Excel: eslint (typescript-eslint strict) and prettier --check`: checks the lint and the format of `excel/`, and the syntax of the exceptions.
- `Excel: manifest check`: checks the local manifest resources, namespace and version.
- `Excel: custom functions under Node over the wasm module`: runs every `excel/tests/*.test.ts`: the replay of reference rows, dispatch and error mapping, the build checks, and the examples of this page.
- `Excel: add-in build`: writes the offline build to `target/excel/dist`.

Missing host tools or a missing WebAssembly target give explicit `SKIPPED:` lines. The full gate ends with `GATE GREEN`. An ESLint exception names the rule and the reason: `// eslint-disable-next-line <rule> -- <reason>`. To run the page tests alone:

```sh
RICEMATH_SPECIAL_WASM="$PWD/target/wasm/ricemath_special_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

`docs.test.ts` runs the example script and compares its output line by line. It replays every formula line of this page (`=SPECIAL.NAME(...) | value`) through the worksheet functions and compares the value or the error. It compares the TypeScript block with the example source and needs a table row for every id in `functions.json`.

### Example script

Run from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_special_wasm.wasm
```

The first argument names the built module. The complete source is:

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/special.js";
import { call, setEngine } from "../src/engine.ts";
import { beta_inc, erf, gamma, gamma_p, zeta } from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: node excel/examples/example.ts module.wasm");
const special = await load(readFileSync(path));
setEngine(special);

const rows: [string, () => unknown][] = [
  ["=SPECIAL.GAMMA(4.5)", (): number => gamma(4.5)],
  ["=SPECIAL.ERF(0.5)", (): number => erf(0.5)],
  ["=SPECIAL.GAMMA_P(2.5,1.5)", (): number => gamma_p(2.5, 1.5)],
  ["=SPECIAL.BETA_INC(2.5,3.5,0.4)", (): number => beta_inc(2.5, 3.5, 0.4)],
  ["=SPECIAL.ZETA(2)", (): number => zeta(2)],
  ["=SPECIAL.GAMMA(-3)", (): number => gamma(-3)],
  // Exercise the same Excel error adapter with a deliberately malformed engine call.
  [
    "Engine bad call (diagnostic)",
    (): unknown => call((): Float64Array => special.f64.call("gamma", [])),
  ],
];

console.log("Formula / diagnostic | Cell value (12 significant digits)");
for (const [formula, evaluate] of rows) {
  try {
    const value = evaluate();
    if (typeof value !== "number") throw new Error("Expected a scalar result");
    console.log(`${formula} | ${value.toPrecision(12)}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !["#NUM!", "#VALUE!"].includes(error.name)) throw error;
    console.log(`${formula} | ${error.name}: ${error.message}`);
  }
}
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
