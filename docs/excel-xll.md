# Excel XLL

## Install

Install from a source build. Build the XLL using the steps below. It supports **64-bit Excel for Windows only** and is not signed.

### Build

Build from the repository root with mingw-w64 (`x86_64-w64-mingw32-gcc`),
the Rust `x86_64-pc-windows-gnu` target, and wine.

The output add-in is `target/xll/ricemath_special.xll`.

Build the static library and get its native link flags with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-special-capi
nice -n 10 cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-special-capi --lib --crate-type staticlib -- --print native-static-libs
```

It links the printed native libraries and
`target/x86_64-pc-windows-gnu/release/libricemath_special_capi.a` into the harness
and XLL (`-static-libgcc -shared`). No signing step or certificate placeholder exists.

### Install and unblock

**Do these steps** by hand on Windows:

1. Copy `ricemath_special.xll` to a trusted folder you control. Keep the file there
   while Excel uses it. Confirm it came from your intended build.
2. For a downloaded file, right-click the XLL, select **Properties**, tick
   **Unblock** on the General tab, then select **Apply** and **OK**. Do this before
   adding it to Excel. Unblock appears only when Windows marks the file as
   downloaded; if the option is absent, there is no mark to remove there.
3. Open 64-bit Excel. Select **File > Options > Add-ins**. At **Manage**, select
   **Excel Add-ins**, then **Go > Browse**. Select the XLL and enable its checkbox.
4. Enter a formula such as `=SPECIAL.GAMMA(4.5)`.

The add-in is never code-signed. Windows SmartScreen or Excel may warn about an
unsigned add-in. Unblock removes the download mark; it does not sign the file.
Follow your organization's policy if Excel still blocks it. Do not disable
security checks globally. To unload it, clear its checkbox in Excel Add-ins.

## Which route

Use the Office.js add-in where it exists for Excel on the web, Mac and Windows.
Use the XLL for Windows desktop Excel when you want a native add-in without a web
server. Native calls avoid the Office.js boundary and can be faster on large
sheets; this repository has no performance benchmark. Both routes use the same
names, `SPECIAL.<ID>`, so load only one route at a time.

## Functions

All arguments and results are dimensionless; inputs must be finite. Rows list
arguments in call order and the double-precision C function. See [the C API](c-api.md)
for domains. Function Wizard labels are generic; the table gives their meanings.

| Excel name | Arguments (dimensionless) | C function |
|---|---|---|
| `SPECIAL.BOSE_EINSTEIN` | `s, x` | `rm_special_bose_einstein` |
| `SPECIAL.COS_INTEGRAL` | `x` | `rm_special_cos_integral` |
| `SPECIAL.COS_INTEGRAL_CIN` | `x` | `rm_special_cos_integral_cin` |
| `SPECIAL.COSH_INTEGRAL` | `x` | `rm_special_cosh_integral` |
| `SPECIAL.EXPINT_EI` | `x` | `rm_special_expint_ei` |
| `SPECIAL.EXPINT_EI_SCALED` | `x` | `rm_special_expint_ei_scaled` |
| `SPECIAL.EXPINT_EIN` | `x` | `rm_special_expint_ein` |
| `SPECIAL.ERF` | `x` | `rm_special_erf` |
| `SPECIAL.ERFC` | `x` | `rm_special_erfc` |
| `SPECIAL.ERFCX` | `x` | `rm_special_erfcx` |
| `SPECIAL.DAWSON` | `x` | `rm_special_dawson` |
| `SPECIAL.ERFI` | `x` | `rm_special_erfi` |
| `SPECIAL.LN_ERFC` | `x` | `rm_special_ln_erfc` |
| `SPECIAL.NORMAL_CDF` | `x` | `rm_special_normal_cdf` |
| `SPECIAL.LN_NORMAL_CDF` | `x` | `rm_special_ln_normal_cdf` |
| `SPECIAL.ERF_INV` | `p` | `rm_special_erf_inv` |
| `SPECIAL.ERFC_INV` | `q` | `rm_special_erfc_inv` |
| `SPECIAL.NORMAL_QUANTILE` | `p` | `rm_special_normal_quantile` |
| `SPECIAL.NORMAL_QUANTILE_UPPER` | `q` | `rm_special_normal_quantile_upper` |
| `SPECIAL.LN_NORMAL_QUANTILE` | `ln_p` | `rm_special_ln_normal_quantile` |
| `SPECIAL.GAMMA` | `x` | `rm_special_gamma` |
| `SPECIAL.LN_GAMMA` | `x` | `rm_special_ln_gamma` |
| `SPECIAL.GAMMA_SIGN` | `x` | `rm_special_gamma_sign` |
| `SPECIAL.BETA` | `a, b` | `rm_special_beta` |
| `SPECIAL.LN_BETA` | `a, b` | `rm_special_ln_beta` |
| `SPECIAL.GAMMA_RATIO` | `a, b` | `rm_special_gamma_ratio` |
| `SPECIAL.POCHHAMMER` | `x, n` | `rm_special_pochhammer` |
| `SPECIAL.BINOMIAL` | `n, k` | `rm_special_binomial` |
| `SPECIAL.LN_BINOMIAL` | `n, k` | `rm_special_ln_binomial` |
| `SPECIAL.LN_POCHHAMMER` | `x, n` | `rm_special_ln_pochhammer` |
| `SPECIAL.BETA_INC` | `a, b, x` | `rm_special_beta_inc` |
| `SPECIAL.BETA_INC_C` | `a, b, x` | `rm_special_beta_inc_c` |
| `SPECIAL.STUDENT_T_CDF` | `df, t` | `rm_special_student_t_cdf` |
| `SPECIAL.F_CDF` | `d1, d2, x` | `rm_special_f_cdf` |
| `SPECIAL.F_SF` | `d1, d2, x` | `rm_special_f_sf` |
| `SPECIAL.BINOMIAL_CDF` | `k, n, p` | `rm_special_binomial_cdf` |
| `SPECIAL.BETA_INC_INV` | `a, b, p` | `rm_special_beta_inc_inv` |
| `SPECIAL.EXPINT_EN` | `n, x` | `rm_special_expint_en` |
| `SPECIAL.EXPINT_E1` | `x` | `rm_special_expint_e1` |
| `SPECIAL.GAMMA_P` | `a, x` | `rm_special_gamma_p` |
| `SPECIAL.GAMMA_Q` | `a, x` | `rm_special_gamma_q` |
| `SPECIAL.GAMMA_P_INV` | `a, p` | `rm_special_gamma_p_inv` |
| `SPECIAL.GAMMA_Q_INV` | `a, q` | `rm_special_gamma_q_inv` |
| `SPECIAL.CHI2_CDF` | `x, k` | `rm_special_chi2_cdf` |
| `SPECIAL.CHI2_SF` | `x, k` | `rm_special_chi2_sf` |
| `SPECIAL.CHI_SQUARE_QUANTILE` | `p, k` | `rm_special_chi_square_quantile` |
| `SPECIAL.CHI_SQUARE_QUANTILE_UPPER` | `q, k` | `rm_special_chi_square_quantile_upper` |
| `SPECIAL.POISSON_CDF` | `k, mean` | `rm_special_poisson_cdf` |
| `SPECIAL.POISSON_SF` | `k, mean` | `rm_special_poisson_sf` |
| `SPECIAL.STUDENT_T_SF` | `t, df` | `rm_special_student_t_sf` |
| `SPECIAL.STUDENT_T_PPF` | `p, df` | `rm_special_student_t_ppf` |
| `SPECIAL.STUDENT_T_TWO_SIDED_QUANTILE` | `confidence, df` | `rm_special_student_t_two_sided_quantile` |
| `SPECIAL.BINOMIAL_SF` | `k, n, p` | `rm_special_binomial_sf` |
| `SPECIAL.NEG_BINOMIAL_CDF` | `k, r, p` | `rm_special_neg_binomial_cdf` |
| `SPECIAL.GAMMA_DIST_CDF` | `x, shape, scale` | `rm_special_gamma_dist_cdf` |
| `SPECIAL.GAMMA_DIST_SF` | `x, shape, scale` | `rm_special_gamma_dist_sf` |
| `SPECIAL.GAMMA_DIST_QUANTILE` | `p, shape, scale` | `rm_special_gamma_dist_quantile` |
| `SPECIAL.F_QUANTILE` | `p, d1, d2` | `rm_special_f_quantile` |
| `SPECIAL.F_QUANTILE_UPPER` | `q, d1, d2` | `rm_special_f_quantile_upper` |
| `SPECIAL.DIGAMMA` | `x` | `rm_special_digamma` |
| `SPECIAL.TRIGAMMA` | `x` | `rm_special_trigamma` |
| `SPECIAL.POLYGAMMA` | `n, x` | `rm_special_polygamma` |
| `SPECIAL.HURWITZ_ZETA` | `s, q` | `rm_special_hurwitz_zeta` |
| `SPECIAL.ZETA` | `s` | `rm_special_zeta` |
| `SPECIAL.ZETAC` | `s` | `rm_special_zetac` |
| `SPECIAL.DILOG` | `x` | `rm_special_dilog` |
| `SPECIAL.DIRICHLET_ETA` | `s` | `rm_special_dirichlet_eta` |
| `SPECIAL.STRUVE_H0` | `x` | `rm_special_struve_h0` |
| `SPECIAL.STRUVE_H1` | `x` | `rm_special_struve_h1` |
| `SPECIAL.STRUVE_L0` | `x` | `rm_special_struve_l0` |
| `SPECIAL.STRUVE_L1` | `x` | `rm_special_struve_l1` |
| `SPECIAL.BESSEL_J_NU` | `nu, x` | `rm_special_bessel_j_nu` |
| `SPECIAL.BESSEL_Y_NU` | `nu, x` | `rm_special_bessel_y_nu` |
| `SPECIAL.BESSEL_I_NU` | `nu, x` | `rm_special_bessel_i_nu` |
| `SPECIAL.BESSEL_K_NU` | `nu, x` | `rm_special_bessel_k_nu` |
| `SPECIAL.BESSEL_I_NU_SCALED` | `nu, x` | `rm_special_bessel_i_nu_scaled` |
| `SPECIAL.BESSEL_K_NU_SCALED` | `nu, x` | `rm_special_bessel_k_nu_scaled` |
| `SPECIAL.BESSEL_J_ZERO` | `n, k` | `rm_special_bessel_j_zero` |
| `SPECIAL.BESSEL_Y_ZERO` | `n, k` | `rm_special_bessel_y_zero` |
| `SPECIAL.BESSEL_J_PRIME_ZERO` | `n, k` | `rm_special_bessel_j_prime_zero` |
| `SPECIAL.AIRY_AI` | `x` | `rm_special_airy_ai` |
| `SPECIAL.AIRY_AIP` | `x` | `rm_special_airy_aip` |
| `SPECIAL.AIRY_BI` | `x` | `rm_special_airy_bi` |
| `SPECIAL.AIRY_BIP` | `x` | `rm_special_airy_bip` |
| `SPECIAL.AIRY_AIE` | `x` | `rm_special_airy_aie` |
| `SPECIAL.AIRY_AIPE` | `x` | `rm_special_airy_aipe` |
| `SPECIAL.AIRY_BIE` | `x` | `rm_special_airy_bie` |
| `SPECIAL.AIRY_BIPE` | `x` | `rm_special_airy_bipe` |
| `SPECIAL.BESSEL_J0` | `x` | `rm_special_bessel_j0` |
| `SPECIAL.BESSEL_J1` | `x` | `rm_special_bessel_j1` |
| `SPECIAL.BESSEL_Y0` | `x` | `rm_special_bessel_y0` |
| `SPECIAL.BESSEL_Y1` | `x` | `rm_special_bessel_y1` |
| `SPECIAL.BESSEL_I0` | `x` | `rm_special_bessel_i0` |
| `SPECIAL.BESSEL_I1` | `x` | `rm_special_bessel_i1` |
| `SPECIAL.BESSEL_I0E` | `x` | `rm_special_bessel_i0e` |
| `SPECIAL.BESSEL_I1E` | `x` | `rm_special_bessel_i1e` |
| `SPECIAL.BESSEL_K0` | `x` | `rm_special_bessel_k0` |
| `SPECIAL.BESSEL_K1` | `x` | `rm_special_bessel_k1` |
| `SPECIAL.BESSEL_K0E` | `x` | `rm_special_bessel_k0e` |
| `SPECIAL.BESSEL_K1E` | `x` | `rm_special_bessel_k1e` |
| `SPECIAL.COSM1` | `x` | `rm_special_cosm1` |
| `SPECIAL.ENTR` | `x` | `rm_special_entr` |
| `SPECIAL.EXPIT` | `x` | `rm_special_expit` |
| `SPECIAL.EXPREL` | `x` | `rm_special_exprel` |
| `SPECIAL.HYPOT3` | `a`, `b`, `c` | `rm_special_hypot3` |
| `SPECIAL.LOG1MEXP` | `x` | `rm_special_log1mexp` |
| `SPECIAL.LOG1PEXP` | `x` | `rm_special_log1pexp` |
| `SPECIAL.LOG1PMX` | `x` | `rm_special_log1pmx` |
| `SPECIAL.LOG_EXPIT` | `x` | `rm_special_log_expit` |
| `SPECIAL.LOGADDEXP` | `a`, `b` | `rm_special_logaddexp` |
| `SPECIAL.LOGIT` | `p` | `rm_special_logit` |
| `SPECIAL.SPHERICAL_BESSEL_J` | `n, x` | `rm_special_spherical_bessel_j` |
| `SPECIAL.SPHERICAL_BESSEL_Y` | `n, x` | `rm_special_spherical_bessel_y` |
| `SPECIAL.LOGSUBEXP` | `a`, `b` | `rm_special_logsubexp` |
| `SPECIAL.POWM1` | `a`, `b` | `rm_special_powm1` |
| `SPECIAL.REL_ENTR` | `a`, `b` | `rm_special_rel_entr` |
| `SPECIAL.SINC` | `x` | `rm_special_sinc` |
| `SPECIAL.SINC_PI` | `x` | `rm_special_sinc_pi` |
| `SPECIAL.SQRT1PM1` | `x` | `rm_special_sqrt1pm1` |
| `SPECIAL.XLOG1PY` | `a`, `b` | `rm_special_xlog1py` |
| `SPECIAL.XLOGY` | `a`, `b` | `rm_special_xlogy` |
| `SPECIAL.AIRY` | `x` | `rm_special_airy` |
| `SPECIAL.AIRY_SCALED` | `x` | `rm_special_airy_scaled` |
| `SPECIAL.AIRY_AI_ZEROS` | `len` | `rm_special_airy_ai_zeros` |
| `SPECIAL.AIRY_AIP_ZEROS` | `len` | `rm_special_airy_aip_zeros` |
| `SPECIAL.AIRY_BI_ZEROS` | `len` | `rm_special_airy_bi_zeros` |
| `SPECIAL.AIRY_BIP_ZEROS` | `len` | `rm_special_airy_bip_zeros` |
| `SPECIAL.BESSEL_J_FILL` | `x`, `len` | `rm_special_bessel_j_fill` |
| `SPECIAL.BESSEL_Y_FILL` | `x`, `len` | `rm_special_bessel_y_fill` |
| `SPECIAL.BESSEL_I_FILL` | `x`, `len` | `rm_special_bessel_i_fill` |
| `SPECIAL.BESSEL_IE_FILL` | `x`, `len` | `rm_special_bessel_ie_fill` |
| `SPECIAL.BESSEL_K_FILL` | `x`, `len` | `rm_special_bessel_k_fill` |
| `SPECIAL.BESSEL_KE_FILL` | `x`, `len` | `rm_special_bessel_ke_fill` |

The Airy, Bessel and stable helper functions follow the same rules. `SPECIAL.LOGIT` takes a
probability `p` in [0, 1]; `SPECIAL.LOG1MEXP` takes `x` below 0. These functions have no `_U`
form, because the C library has none for them.

Eight more stable helper functions have a row: `SPECIAL.LOGSUBEXP`, `SPECIAL.POWM1`,
`SPECIAL.REL_ENTR`, `SPECIAL.SINC`, `SPECIAL.SINC_PI`, `SPECIAL.SQRT1PM1`, `SPECIAL.XLOG1PY` and
`SPECIAL.XLOGY`. An input outside the domain gives `#NUM!`, for example `SPECIAL.SQRT1PM1(-2)`, `SPECIAL.LOGSUBEXP(0, 1)` and `SPECIAL.POWM1(-2, 0.5)`.
`SPECIAL.LOGSUMEXP` and `SPECIAL.LOGSUMEXP_WEIGHTED` are not in the XLL: they take a vector of
values (and a vector of weights), and each XLL row takes scalar numbers. Use `SPECIAL.LOGADDEXP`
for two values, or the C library for a vector.

Six rows return a list that Excel spills: `SPECIAL.AIRY` and `SPECIAL.AIRY_SCALED` give one row
of 4 cells (Ai, Ai', Bi, Bi'); the four `SPECIAL.AIRY_*_ZEROS` functions give one column of the
first `len` zeros; the six `SPECIAL.BESSEL_*_FILL` functions give one column of the orders 0 to
`len` - 1. `len` is a whole number from 1 to 4096; another value gives `#NUM!`. The C functions
`bessel_jn`, `bessel_yn`, `bessel_in`, `bessel_ine`, `bessel_kn` and `bessel_kne` take a signed
order; use the `_FILL` functions here, or the C library.

`p` and `q` are probabilities, except `ERF_INV` accepts `p` in [-1, 1] and
`ERFC_INV` accepts `q` in [0, 2]. `ln_p` is a natural log probability. `df`, `d1`
and `d2` are degrees of freedom. For `EXPINT_EN` and `POLYGAMMA`, `n` must be an
integer in [0, 4294967295]; the core further limits the orders to 1000 and 64,
respectively. For `BINOMIAL_CDF`, `k` and `n` are whole numbers and `n >= 0`.
Other binomial functions allow real `n` and `k` in the C API domain.

The six Bessel functions of real order (`SPECIAL.BESSEL_J_NU`, `BESSEL_Y_NU`, `BESSEL_I_NU`,
`BESSEL_K_NU`, `BESSEL_I_NU_SCALED`, `BESSEL_K_NU_SCALED`) take the order `nu` and `x`. Both are
dimensionless. `nu` is at most 200 in size and `x` is from 0 to 100000. The three zero functions
(`SPECIAL.BESSEL_J_ZERO`, `BESSEL_Y_ZERO`, `BESSEL_J_PRIME_ZERO`) take the whole order `n` (at most 100)
and the index `k` (1 to 1000) and give the k-th positive zero. An input that the library refuses, or
refuses as "not supported", gives `#NUM!`, never a NaN. The pair calls `bessel_jy_nu` and `bessel_ik_nu`
and the fill call `bessel_j_zeros` return more than one value, so a single cell cannot hold their
result; the single-value functions give the same numbers. The measured (`_U`) forms of these functions are not offered on the worksheet.
The C header has `_u` calls for the six real-order functions (the order's standard deviation must be 0).
The zero functions have no uncertain form in C: a zero is a constant of whole-number inputs.

The C error-kind enum numbers are: 0 success, 1 invalid input, 2 no value,
3 no convergence, 4 null pointer, 5 panic and 6 unknown error.
The Excel error enum numbers used here are `xlerrValue = 15` and `xlerrNum = 36`.
There are no enum-valued worksheet arguments.

<!-- distribution functions -->

## Distribution functions

These worksheet functions give the tail and quantile of a named distribution. They take plain numbers. They have no `_U` form yet. A bad input gives `#NUM!`.

| Call | What it does | Inputs |
|---|---|---|
| `SPECIAL.CHI2_CDF(x, k)` | Chance that a chi-square value with `k` degrees of freedom is at most `x`. | `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, no unit, finite and greater than 0. |
| `SPECIAL.CHI2_SF(x, k)` | Chance that a chi-square value is above `x`: the p-value of a chi-square test. | `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, finite and greater than 0. |
| `SPECIAL.CHI_SQUARE_QUANTILE` | Arguments: p, k. The `x` where the chi-square chance of at most `x` is `p`. | `p`: chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0. |
| `SPECIAL.CHI_SQUARE_QUANTILE_UPPER` | Arguments: q, k. The `x` where the chi-square chance of more than `x` is `q`: a critical value from a p-value. | `q`: upper-tail chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0. |
| `SPECIAL.POISSON_CDF` | Arguments: k, mean. Chance of at most `k` events when `mean` events are expected. | `k`: whole number of events, 0 or more. `mean`: expected count, finite and at least 0. |
| `SPECIAL.POISSON_SF` | Arguments: k, mean. Chance of more than `k` events when `mean` events are expected. | As `poisson_cdf`. |
| `SPECIAL.STUDENT_T_SF` | Arguments: t, df. Chance that a Student t value is above `t`. | `t`: finite, no unit. `df`: degrees of freedom, finite and greater than 0. |
| `SPECIAL.STUDENT_T_PPF` | Arguments: p, df. The `t` where the chance of at most `t` is `p` (the Student t quantile; `student_t_quantile` of the task text). | `p`: chance, greater than 0 and less than 1. `df`: finite and greater than 0. |
| `SPECIAL.STUDENT_T_TWO_SIDED_QUANTILE` | Arguments: confidence, df. Critical value of a two-sided Student t interval. | `confidence`: from 0 to 1. `df`: finite and greater than 0. |
| `SPECIAL.GAMMA_DIST_CDF` | Arguments: x, shape, scale. Chance that a gamma value is at most `x`. | `x`: value in the unit of `scale`, finite and at least 0. `shape` and `scale`: finite and greater than 0. |
| `SPECIAL.GAMMA_DIST_SF` | Arguments: x, shape, scale. Chance that a gamma value is above `x`. | As `gamma_dist_cdf`. |
| `SPECIAL.GAMMA_DIST_QUANTILE` | Arguments: p, shape, scale. The `x` where the gamma chance of at most `x` is `p`. | `p`: chance from 0 to 1. `shape` and `scale`: finite and greater than 0; the result has the unit of `scale`. |
| `SPECIAL.F_QUANTILE` | Arguments: p, d1, d2. The `x` where the F chance of at most `x` is `p`. | `p`: from 0 to 1. `d1`, `d2`: degrees of freedom, finite and greater than 0. |
| `SPECIAL.F_QUANTILE_UPPER` | Arguments: q, d1, d2. The `x` where the F chance of more than `x` is `q` (an F critical value). | `q`: from 0 to 1. `d1`, `d2`: finite and greater than 0. |
| `SPECIAL.BINOMIAL_SF` | Arguments: k, n, p. Chance of more than `k` successes in `n` trials. | `k`, `n`: whole numbers, `n` at least 0. `p`: success chance from 0 to 1. |
| `SPECIAL.NEG_BINOMIAL_CDF` | Arguments: k, r, p. Chance of at most `k` failures before the `r`-th success. | `k`: whole number, 0 or more. `r`: finite and greater than 0. `p`: success chance from 0 to 1. |

### Spreadsheet names

This table maps spreadsheet names to the functions of this library, with the argument order of each. Call the function that the table names. The page does not claim equal results.

| Spreadsheet name | Call | Notes |
|---|---|---|
| `CHISQ.DIST(x, k, TRUE)` | `SPECIAL.CHI2_CDF(x, k)` | |
| `CHISQ.DIST.RT(x, k)` | `SPECIAL.CHI2_SF(x, k)` | |
| `CHISQ.INV(p, k)` | `SPECIAL.CHI_SQUARE_QUANTILE` | Arguments: p, k. |
| `CHISQ.INV.RT(q, k)` | `SPECIAL.CHI_SQUARE_QUANTILE_UPPER` | Arguments: q, k. |
| `T.DIST(t, df, TRUE)` | `SPECIAL.STUDENT_T_CDF` | Arguments: df, t. The argument order differs. |
| `T.DIST.2T(t, df)` | `2 * SPECIAL.STUDENT_T_SF(t, df)` | For `t` at least 0. |
| `T.INV(p, df)` | `SPECIAL.STUDENT_T_PPF` | Arguments: p, df. |
| `T.INV.2T(a, df)` | `SPECIAL.STUDENT_T_TWO_SIDED_QUANTILE` | Arguments: 1 - a, df. |
| `F.DIST(x, d1, d2, TRUE)` | `SPECIAL.F_CDF` | Arguments: d1, d2, x. The argument order differs. |
| `F.DIST.RT(x, d1, d2)` | `SPECIAL.F_SF` | Arguments: d1, d2, x. The argument order differs. |
| `F.INV(p, d1, d2)` | `SPECIAL.F_QUANTILE` | Arguments: p, d1, d2. |
| `F.INV.RT(q, d1, d2)` | `SPECIAL.F_QUANTILE_UPPER` | Arguments: q, d1, d2. |
| `GAMMA.DIST(x, shape, scale, TRUE)` | `SPECIAL.GAMMA_DIST_CDF` | Arguments: x, shape, scale. |
| `GAMMA.INV(p, shape, scale)` | `SPECIAL.GAMMA_DIST_QUANTILE` | Arguments: p, shape, scale. |
| `POISSON.DIST(k, mean, TRUE)` | `SPECIAL.POISSON_CDF` | Arguments: k, mean. |
| `BETA.DIST(x, a, b, TRUE)` | `SPECIAL.BETA_INC` | Arguments: a, b, x. The argument order differs. |
| `BETA.INV(p, a, b)` | `SPECIAL.BETA_INC_INV` | Arguments: a, b, p. The argument order differs. |
| `BINOM.DIST(k, n, p, TRUE)` | `SPECIAL.BINOMIAL_CDF` | Arguments: k, n, p. |
| `NEGBINOM.DIST(k, r, p, TRUE)` | `SPECIAL.NEG_BINOMIAL_CDF` | Arguments: k, r, p. |


## Uncertainty

Existing formulas do not change. A `_U` function takes the same inputs in the same order, then one standard
deviation for each input. It returns a row: value, std_dev, note. The note cell is empty or holds the
`near_limit` warning. An unavailable output shows `#N/A` in the first two cells and the reason in the note
cell. An empty standard deviation cell counts as 0. The same name cannot work, because a cell holds one number.

Plain: `=SPECIAL.ERF(0.5)`. Uncertain: `=SPECIAL.ERF_U(0.5, 0.01)`.

Each function of the C header with a `_u` or `_propagate` form has a `_U` function in the add-in. The test `tests/xll_uncertain_coverage.rs` reads the header and `excel-xll/src/udf_list_u.h` in each gate run and fails with the function name when one `_U` form is missing. Its list of functions that cannot have a form is empty.

| Excel name | Arguments | C function |
|---|---|---|
| `SPECIAL.ERF_U` | `x, x_sd` | `rm_special_erf_u` |
| `SPECIAL.ERFC_U` | `x, x_sd` | `rm_special_erfc_u` |
| `SPECIAL.ERFCX_U` | `x, x_sd` | `rm_special_erfcx_u` |
| `SPECIAL.DAWSON_U` | `x, x_sd` | `rm_special_dawson_u` |
| `SPECIAL.ERFI_U` | `x, x_sd` | `rm_special_erfi_u` |
| `SPECIAL.LN_ERFC_U` | `x, x_sd` | `rm_special_ln_erfc_u` |
| `SPECIAL.NORMAL_CDF_U` | `x, x_sd` | `rm_special_normal_cdf_u` |
| `SPECIAL.LN_NORMAL_CDF_U` | `x, x_sd` | `rm_special_ln_normal_cdf_u` |
| `SPECIAL.ERF_INV_U` | `p, p_sd` | `rm_special_erf_inv_u` |
| `SPECIAL.ERFC_INV_U` | `q, q_sd` | `rm_special_erfc_inv_u` |
| `SPECIAL.NORMAL_QUANTILE_U` | `p, p_sd` | `rm_special_normal_quantile_u` |
| `SPECIAL.NORMAL_QUANTILE_UPPER_U` | `q, q_sd` | `rm_special_normal_quantile_upper_u` |
| `SPECIAL.LN_NORMAL_QUANTILE_U` | `ln_p, ln_p_sd` | `rm_special_ln_normal_quantile_u` |
| `SPECIAL.GAMMA_U` | `x, x_sd` | `rm_special_gamma_u` |
| `SPECIAL.LN_GAMMA_U` | `x, x_sd` | `rm_special_ln_gamma_u` |
| `SPECIAL.BETA_U` | `a, b, a_sd, b_sd` | `rm_special_beta_u` |
| `SPECIAL.LN_BETA_U` | `a, b, a_sd, b_sd` | `rm_special_ln_beta_u` |
| `SPECIAL.GAMMA_RATIO_U` | `a, b, a_sd, b_sd` | `rm_special_gamma_ratio_u` |
| `SPECIAL.POCHHAMMER_U` | `x, n, x_sd, n_sd` | `rm_special_pochhammer_u` |
| `SPECIAL.BINOMIAL_U` | `n, k, n_sd, k_sd` | `rm_special_binomial_u` |
| `SPECIAL.LN_BINOMIAL_U` | `n, k, n_sd, k_sd` | `rm_special_ln_binomial_u` |
| `SPECIAL.LN_POCHHAMMER_U` | `x, n, x_sd, n_sd` | `rm_special_ln_pochhammer_u` |
| `SPECIAL.BETA_INC_U` | `a, b, x, a_sd, b_sd, x_sd` | `rm_special_beta_inc_u` |
| `SPECIAL.BETA_INC_C_U` | `a, b, x, a_sd, b_sd, x_sd` | `rm_special_beta_inc_c_u` |
| `SPECIAL.STUDENT_T_CDF_U` | `df, t, df_sd, t_sd` | `rm_special_student_t_cdf_u` |
| `SPECIAL.F_CDF_U` | `d1, d2, x, d1_sd, d2_sd, x_sd` | `rm_special_f_cdf_u` |
| `SPECIAL.F_SF_U` | `d1, d2, x, d1_sd, d2_sd, x_sd` | `rm_special_f_sf_u` |
| `SPECIAL.BINOMIAL_CDF_U` | `k, n, p, k_sd, n_sd, p_sd` | `rm_special_binomial_cdf_u` |
| `SPECIAL.BETA_INC_INV_U` | `a, b, p, a_sd, b_sd, p_sd` | `rm_special_beta_inc_inv_u` |
| `SPECIAL.EXPINT_EN_U` | `n, x, n_sd, x_sd` | `rm_special_expint_en_u` |
| `SPECIAL.EXPINT_E1_U` | `x, x_sd` | `rm_special_expint_e1_u` |
| `SPECIAL.GAMMA_P_U` | `a, x, a_sd, x_sd` | `rm_special_gamma_p_u` |
| `SPECIAL.GAMMA_Q_U` | `a, x, a_sd, x_sd` | `rm_special_gamma_q_u` |
| `SPECIAL.GAMMA_P_INV_U` | `a, p, a_sd, p_sd` | `rm_special_gamma_p_inv_u` |
| `SPECIAL.GAMMA_Q_INV_U` | `a, q, a_sd, q_sd` | `rm_special_gamma_q_inv_u` |
| `SPECIAL.DIGAMMA_U` | `x, x_sd` | `rm_special_digamma_u` |
| `SPECIAL.TRIGAMMA_U` | `x, x_sd` | `rm_special_trigamma_u` |
| `SPECIAL.POLYGAMMA_U` | `n, x, n_sd, x_sd` | `rm_special_polygamma_u` |
| `SPECIAL.HURWITZ_ZETA_U` | `s, q, s_sd, q_sd` | `rm_special_hurwitz_zeta_u` |
| `SPECIAL.ZETA_U` | `s, s_sd` | `rm_special_zeta_u` |
| `SPECIAL.ZETAC_U` | `s, s_sd` | `rm_special_zetac_u` |
| `SPECIAL.DILOG_U` | `x, x_sd` | `rm_special_dilog_u` |
| `SPECIAL.DIRICHLET_ETA_U` | `s, s_sd` | `rm_special_dirichlet_eta_u` |
| `SPECIAL.STRUVE_H0_U` | `x, x_sd` | `rm_special_struve_h0_u` |
| `SPECIAL.STRUVE_H1_U` | `x, x_sd` | `rm_special_struve_h1_u` |
| `SPECIAL.STRUVE_L0_U` | `x, x_sd` | `rm_special_struve_l0_u` |
| `SPECIAL.STRUVE_L1_U` | `x, x_sd` | `rm_special_struve_l1_u` |

## Errors

Invalid inputs (including NaN, infinity and invalid orders), poles, infinite endpoints
and overflow map to `#NUM!`. Other failures, including no convergence and caught panics,
map to `#VALUE!`. Underflow can round to zero. Errors are worksheet values, not text.

Not in this language: call_array, call_array_stats

The bulk call (`call_array`) is not in the Excel add-in yet.

## The declarations

`excel-xll/src/xll_abi.h` contains this project's own declarations from the public reference.
No Microsoft Excel SDK file is in the tree or fetched by the build. The declarations
use the repository's **MIT OR Apache-2.0** licence; no Microsoft SDK code is redistributed.
Windows platform headers come from the compiler toolchain, not an Excel SDK.

Compile-time size checks pin the layout: `XCHAR` is 2 bytes (UTF-16), `XLOPER12`
is 32 bytes, and its 4-byte `xltype` is at offset 24 after a 24-byte union.
Declarations cover only this add-in's scalar operations. The harness checks registration,
callbacks and returned values. Test in real Excel too.

## Example

The harness calls three exported UDFs from different modules and one pole case,
printing 12 significant digits (`%.12g`). Lines are checked against the loaded XLL.

<!-- expected output of the XLL harness example -->
```text
SPECIAL.GAMMA(4.5) = 11.6317283966
SPECIAL.ERF(0.5) = 0.520499877813
SPECIAL.BETA_INC(2.5, 3.5, 0.4) = 0.486904191526
SPECIAL.GAMMA(0) = #NUM!
```

## Technical notes

### Build steps of the gate

```sh
nice -n 10 tools/gate.sh
```

The XLL gate steps build the C static library, cross-build the XLL and harness,
lint the C files, and run the harness under wine. Missing optional tools produce
`SKIPPED` lines; check that all four XLL steps actually run for XLL validation.
A successful full gate ends with `GATE GREEN`. The output add-in is
`target/xll/ricemath_special.xll`; the harness is `target/xll/harness.exe`.

### Lint and tests

The gate compiles both the XLL and harness as C11 with these gcc flags:

```text
-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion
-Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes
-Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference
-Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src
```

It runs clang-tidy with `excel-xll/.clang-tidy`, the Windows target and mingw
system headers. It runs cppcheck with `--platform=win64`,
`--enable=warning,style,performance,portability`, `--error-exitcode=1`,
`--inline-suppr` and `--std=c11`. Lint exceptions require a reason, using exactly
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

The gate makes reference results through the Rust fixture-results example and
runs this command from the repository root:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all \
  WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_special.xll \
  target/xll/fixture_results.tsv tests/fixtures
```

The private prefix is `target/xll/wine`; DLL overrides disable mscoree and mshtml.
The harness checks all 48 registrations, f64 fixture results bit for bit, errors
and integer orders. Included `excel-xll/tests/docs.inc` checks each registered name
against exactly one table row and reports the first differing example line.
For a focused check, replace the reference-results argument with `--docs-only`
to skip fixture replay. The document path is relative to the repository root.
Run the full gate before handing in.

The integral functions above also have `SPECIAL.BOSE_EINSTEIN_U(s,x,s_sd,x_sd)`,
`SPECIAL.COS_INTEGRAL_U`, `SPECIAL.COSH_INTEGRAL_U`, `SPECIAL.EXPINT_EI_U`,
`SPECIAL.EXPINT_EI_SCALED_U` and `SPECIAL.EXPINT_EIN_U` (each unary form takes `x,x_sd`).
They return the same three cells as other measured forms: value, std_dev and note.
These forms assume independent inputs; they do not accept correlation matrices or return gradients.
See [language coverage](language-coverage.md) for the C functions whose buffers or records do not fit the supported XLL shapes.

## More special functions

Arguments are finite real numbers without units. The argument order is listed in
[the XLL function list](../excel-xll/README.md); C domain errors return `#NUM!`.

| Function | Meaning |
| --- | --- |
| `SPECIAL.FERMI_DIRAC_HALF` | fermi dirac half. Dimensionless finite inputs and result. |
| `SPECIAL.FERMI_DIRAC_MINUS_HALF` | fermi dirac minus half. Dimensionless finite inputs and result. |
| `SPECIAL.FERMI_DIRAC_THREE_HALVES` | fermi dirac three halves. Dimensionless finite inputs and result. |
| `SPECIAL.FRESNEL_C` | Cosine integral with quadratic phase. Dimensionless finite inputs and result. |
| `SPECIAL.FRESNEL_S` | Sine integral with quadratic phase. Dimensionless finite inputs and result. |
| `SPECIAL.FRESNEL_F` | Auxiliary F integral with quadratic phase. Dimensionless finite inputs and result. |
| `SPECIAL.FRESNEL_G` | Auxiliary G integral with quadratic phase. Dimensionless finite inputs and result. |
| `SPECIAL.HARDY_Z` | hardy z. Dimensionless finite inputs and result. |
| `SPECIAL.LAMBERT_W0` | lambert w0. Dimensionless finite inputs and result. |
| `SPECIAL.LAMBERT_W0_BRANCH` | lambert w0 branch. Dimensionless finite inputs and result. |
| `SPECIAL.LAMBERT_W0_PRIME` | lambert w0 prime. Dimensionless finite inputs and result. |
| `SPECIAL.LAMBERT_W0_PRIME_BRANCH` | lambert w0 prime branch. Dimensionless finite inputs and result. |
| `SPECIAL.LAMBERT_WM1` | lambert wm1. Dimensionless finite inputs and result. |
| `SPECIAL.LAMBERT_WM1_BRANCH` | lambert wm1 branch. Dimensionless finite inputs and result. |
| `SPECIAL.LAMBERT_WM1_PRIME` | lambert wm1 prime. Dimensionless finite inputs and result. |
| `SPECIAL.LAMBERT_WM1_PRIME_BRANCH` | lambert wm1 prime branch. Dimensionless finite inputs and result. |
| `SPECIAL.FERMI_DIRAC` | fermi dirac. Dimensionless finite inputs and result. |
| `SPECIAL.GRAM_POINT` | gram point. Dimensionless finite inputs and result. |
| `SPECIAL.HYP1F1` | hyp1f1. Dimensionless finite inputs and result. |
| `SPECIAL.HYP1F1_REGULARIZED` | hyp1f1 regularized. Dimensionless finite inputs and result. |
| `SPECIAL.HYPERU` | hyperu. Dimensionless finite inputs and result. |
| `SPECIAL.HYP2F1` | hyp2f1. Dimensionless finite inputs and result. |
| `SPECIAL.HYP2F1_REGULARIZED` | hyp2f1 regularized. Dimensionless finite inputs and result. |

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
`POLYLOG_U` requires zero deviation for the order. Whole indices are unsigned
32-bit integers; `ZETA_ZERO` starts at 1 and `STIELTJES_GAMMA` starts at 0.
See [language coverage](language-coverage.md) for array, record, paired, complex and string exclusions.
