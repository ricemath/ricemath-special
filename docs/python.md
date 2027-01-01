# Python (`python/pyrmathspecial`)

## Install

```sh
pip install pyrmathspecial
```

```python
import pyrmathspecial

pyrmathspecial.gamma(5.0)
```

The package supports CPython 3.11 and later versions (`requires-python = ">=3.11"`).
The wheel is `pyrmathspecial-<version>-cp311-abi3-<platform>.whl`.
`.github/workflows/wheels.yml` builds wheels for these platforms:

- Linux x86_64 and aarch64, manylinux and musllinux.
- macOS x86_64 and arm64, macOS 11.0 and later.
- Windows amd64.

A wheel holds the compiled pyo3 module, the Python code of the ctypes layer, and the C library of `capi/`
in `pyrmathspecial/_lib/`. A wheel has no runtime dependency, and an installed package needs no Rust toolchain.

To build the wheel from source, you need `maturin` and the Rust toolchain.
Put the C library in `python/pyrmathspecial/_lib/` (git ignores this folder), then run maturin:

```sh
cargo build --release -p ricemath-special-capi
mkdir -p python/pyrmathspecial/_lib && cp target/release/libricemath_special_capi.so python/pyrmathspecial/_lib/
(cd python && maturin build --release --out ../target/wheels)
```

## Status

Parts 1 to 4 are done: the ctypes package, public functions and type stubs, fixture replay,
thread tests, and this checked example. The package also has a compiled pyo3 module,
`pyrmathspecial._native_pyo3` (`python/pyo3/`). The package builds as a platform wheel named `pyrmathspecial`
with maturin (`python/pyproject.toml`, `.github/workflows/wheels.yml`).

## Why ctypes

The ctypes layer is pure Python over the Rust C library, using only the Python standard library at
runtime. It has no numerical implementation of its own. Users need a built shared library but no compiler
when that library is supplied. Building the library from this checkout requires the Rust toolchain.

## Compiled pyo3 module

The wheel uses the compiled pyo3 module `pyrmathspecial._native_pyo3`: `import pyrmathspecial` imports it when it
is present, and otherwise uses the ctypes layer. Both give the same names, signatures, results and error
classes; `pyrmathspecial._BACKEND_NAME` is `"pyo3"` or `"ctypes"`.

Call overhead, ctypes vs pyo3: one scalar call costs about 9 µs through ctypes and about 0.6 µs through
pyo3 (`gamma(2.5)`, best of 5 runs of 200000 calls, CPython 3.14, x86_64 Linux); `beta_inc(2, 3, 0.4)`
costs about 11 µs and 1.3 µs. Most of the ctypes time is argument conversion and the error-detail
structure, not the computation.

## Setup

From the repository root, build the shared library:

```sh
cargo build --release -p ricemath-special-capi
PYTHONPATH=python python3 python/examples/example.py
```

Set `PYTHONPATH=python` to import the package from this checkout. The package looks for the shared
library in this order: `RICEMATH_SPECIAL_LIB`, then `_lib/` next to `_native.py` (an installed wheel),
then the repository's `target/release/` directory: `libricemath_special_capi.so` on Linux,
`libricemath_special_capi.dylib` on macOS, or `ricemath_special_capi.dll` on Windows.
To choose another library location, set `RICEMATH_SPECIAL_LIB` before importing:

```sh
PYTHONPATH=python RICEMATH_SPECIAL_LIB=/path/to/libricemath_special_capi.so python3 python/examples/example.py
```

An explicit library path replaces the default; a missing library raises `LibraryNotFoundError`.

## API

The unsuffixed functions take f64 arguments. Their `_f32` twins round arguments to f32 and compute
in f32. Both return a Python `float` (`fresnel` and `sin_cos_integral` return a tuple of two floats); a successful f32 result is widened exactly to f64.
Every argument must be finite. Domains and endpoint errors follow the The exception is `ln_erfc(+infinity)`: it reports `NoValue` (an infinite logarithmic limit), as specified in `spec/erfi_normal.yaml`.
[C API table](c-api.md#functions) and the Rust API. Invalid arguments are checked in signature order.

| Python f64 function | C f64 function | Python f32 twin | C f32 twin |
|---|---|---|---|
| `gamma` | `rm_special_gamma` | `gamma_f32` | `rm_special_gamma_f32` |
| `ln_gamma` | `rm_special_ln_gamma` | `ln_gamma_f32` | `rm_special_ln_gamma_f32` |
| `gamma_sign` | `rm_special_gamma_sign` | `gamma_sign_f32` | `rm_special_gamma_sign_f32` |
| `digamma` | `rm_special_digamma` | `digamma_f32` | `rm_special_digamma_f32` |
| `trigamma` | `rm_special_trigamma` | `trigamma_f32` | `rm_special_trigamma_f32` |
| `erf` | `rm_special_erf` | `erf_f32` | `rm_special_erf_f32` |
| `erfc` | `rm_special_erfc` | `erfc_f32` | `rm_special_erfc_f32` |
| `erfcx` | `rm_special_erfcx` | `erfcx_f32` | `rm_special_erfcx_f32` |
| `dawson` | `rm_special_dawson` | `dawson_f32` | `rm_special_dawson_f32` |
| `erf_inv` | `rm_special_erf_inv` | `erf_inv_f32` | `rm_special_erf_inv_f32` |
| `erfc_inv` | `rm_special_erfc_inv` | `erfc_inv_f32` | `rm_special_erfc_inv_f32` |
| `beta` | `rm_special_beta` | `beta_f32` | `rm_special_beta_f32` |
| `ln_beta` | `rm_special_ln_beta` | `ln_beta_f32` | `rm_special_ln_beta_f32` |
| `gamma_ratio` | `rm_special_gamma_ratio` | `gamma_ratio_f32` | `rm_special_gamma_ratio_f32` |
| `pochhammer` | `rm_special_pochhammer` | `pochhammer_f32` | `rm_special_pochhammer_f32` |
| `gamma_p` | `rm_special_gamma_p` | `gamma_p_f32` | `rm_special_gamma_p_f32` |
| `gamma_q` | `rm_special_gamma_q` | `gamma_q_f32` | `rm_special_gamma_q_f32` |
| `gamma_p_inv` | `rm_special_gamma_p_inv` | `gamma_p_inv_f32` | `rm_special_gamma_p_inv_f32` |
| `gamma_q_inv` | `rm_special_gamma_q_inv` | `gamma_q_inv_f32` | `rm_special_gamma_q_inv_f32` |
| `beta_inc` | `rm_special_beta_inc` | `beta_inc_f32` | `rm_special_beta_inc_f32` |
| `beta_inc_inv` | `rm_special_beta_inc_inv` | `beta_inc_inv_f32` | `rm_special_beta_inc_inv_f32` |
| `struve_h0` | `rm_special_struve_h0` | `struve_h0_f32` | `rm_special_struve_h0_f32` |
| `struve_h1` | `rm_special_struve_h1` | `struve_h1_f32` | `rm_special_struve_h1_f32` |
| `struve_l0` | `rm_special_struve_l0` | `struve_l0_f32` | `rm_special_struve_l0_f32` |
| `struve_l1` | `rm_special_struve_l1` | `struve_l1_f32` | `rm_special_struve_l1_f32` |
| `hyp1f1` | `rm_special_hyp1f1` | `hyp1f1_f32` | `rm_special_hyp1f1_f32` |
| `hyp1f1_regularized` | `rm_special_hyp1f1_regularized` | `hyp1f1_regularized_f32` | `rm_special_hyp1f1_regularized_f32` |
| `hyperu` | `rm_special_hyperu` | `hyperu_f32` | `rm_special_hyperu_f32` |
| `hyp2f1` | `rm_special_hyp2f1` | `hyp2f1_f32` | `rm_special_hyp2f1_f32` |
| `hyp2f1_regularized` | `rm_special_hyp2f1_regularized` | `hyp2f1_regularized_f32` | `rm_special_hyp2f1_regularized_f32` |
| `polylog` | `rm_special_polylog` | `polylog_f32` | `rm_special_polylog_f32` |
| `fermi_dirac` | `rm_special_fermi_dirac` | `fermi_dirac_f32` | `rm_special_fermi_dirac_f32` |
| `fermi_dirac_minus_half` | `rm_special_fermi_dirac_minus_half` | `fermi_dirac_minus_half_f32` | `rm_special_fermi_dirac_minus_half_f32` |
| `fermi_dirac_half` | `rm_special_fermi_dirac_half` | `fermi_dirac_half_f32` | `rm_special_fermi_dirac_half_f32` |
| `fermi_dirac_three_halves` | `rm_special_fermi_dirac_three_halves` | `fermi_dirac_three_halves_f32` | `rm_special_fermi_dirac_three_halves_f32` |
| `bose_einstein` | `rm_special_bose_einstein` | `bose_einstein_f32` | `rm_special_bose_einstein_f32` |
| `ln_hyp1f1` | `rm_special_ln_hyp1f1` | `ln_hyp1f1_f32` | `rm_special_ln_hyp1f1_f32` |
| `log1pexp` | `rm_special_log1pexp` | `log1pexp_f32` | `rm_special_log1pexp_f32` |
| `log1mexp` | `rm_special_log1mexp` | `log1mexp_f32` | `rm_special_log1mexp_f32` |
| `logaddexp` | `rm_special_logaddexp` | `logaddexp_f32` | `rm_special_logaddexp_f32` |
| `logsubexp` | `rm_special_logsubexp` | `logsubexp_f32` | `rm_special_logsubexp_f32` |
| `logit` | `rm_special_logit` | `logit_f32` | `rm_special_logit_f32` |
| `expit` | `rm_special_expit` | `expit_f32` | `rm_special_expit_f32` |
| `log_expit` | `rm_special_log_expit` | `log_expit_f32` | `rm_special_log_expit_f32` |
| `xlogy` | `rm_special_xlogy` | `xlogy_f32` | `rm_special_xlogy_f32` |
| `xlog1py` | `rm_special_xlog1py` | `xlog1py_f32` | `rm_special_xlog1py_f32` |
| `entr` | `rm_special_entr` | `entr_f32` | `rm_special_entr_f32` |
| `rel_entr` | `rm_special_rel_entr` | `rel_entr_f32` | `rm_special_rel_entr_f32` |
| `sinc` | `rm_special_sinc` | `sinc_f32` | `rm_special_sinc_f32` |
| `sinc_pi` | `rm_special_sinc_pi` | `sinc_pi_f32` | `rm_special_sinc_pi_f32` |
| `cosm1` | `rm_special_cosm1` | `cosm1_f32` | `rm_special_cosm1_f32` |
| `exprel` | `rm_special_exprel` | `exprel_f32` | `rm_special_exprel_f32` |
| `powm1` | `rm_special_powm1` | `powm1_f32` | `rm_special_powm1_f32` |
| `sqrt1pm1` | `rm_special_sqrt1pm1` | `sqrt1pm1_f32` | `rm_special_sqrt1pm1_f32` |
| `log1pmx` | `rm_special_log1pmx` | `log1pmx_f32` | `rm_special_log1pmx_f32` |
| `hypot3` | `rm_special_hypot3` | `hypot3_f32` | `rm_special_hypot3_f32` |
| `logsumexp` | `rm_special_logsumexp` | `logsumexp_f32` | `rm_special_logsumexp_f32` |
| `logsumexp_weighted` | `rm_special_logsumexp_weighted` | `logsumexp_weighted_f32` | `rm_special_logsumexp_weighted_f32` |
| `beta_inc_c` | `rm_special_beta_inc_c` | `beta_inc_c_f32` | `rm_special_beta_inc_c_f32` |
| `binomial` | `rm_special_binomial` | `binomial_f32` | `rm_special_binomial_f32` |
| `binomial_cdf` | `rm_special_binomial_cdf` | `binomial_cdf_f32` | `rm_special_binomial_cdf_f32` |
| `dilog` | `rm_special_dilog` | `dilog_f32` | `rm_special_dilog_f32` |
| `dirichlet_eta` | `rm_special_dirichlet_eta` | `dirichlet_eta_f32` | `rm_special_dirichlet_eta_f32` |
| `expint_e1` | `rm_special_expint_e1` | `expint_e1_f32` | `rm_special_expint_e1_f32` |
| `expint_en` | `rm_special_expint_en` | `expint_en_f32` | `rm_special_expint_en_f32` |
| `f_cdf` | `rm_special_f_cdf` | `f_cdf_f32` | `rm_special_f_cdf_f32` |
| `f_sf` | `rm_special_f_sf` | `f_sf_f32` | `rm_special_f_sf_f32` |
| `hurwitz_zeta` | `rm_special_hurwitz_zeta` | `hurwitz_zeta_f32` | `rm_special_hurwitz_zeta_f32` |
| `ln_binomial` | `rm_special_ln_binomial` | `ln_binomial_f32` | `rm_special_ln_binomial_f32` |
| `ln_erfc` | `rm_special_ln_erfc` | `ln_erfc_f32` | `rm_special_ln_erfc_f32` |
| `ln_normal_cdf` | `rm_special_ln_normal_cdf` | `ln_normal_cdf_f32` | `rm_special_ln_normal_cdf_f32` |
| `ln_normal_quantile` | `rm_special_ln_normal_quantile` | `ln_normal_quantile_f32` | `rm_special_ln_normal_quantile_f32` |
| `ln_pochhammer` | `rm_special_ln_pochhammer` | `ln_pochhammer_f32` | `rm_special_ln_pochhammer_f32` |
| `normal_cdf` | `rm_special_normal_cdf` | `normal_cdf_f32` | `rm_special_normal_cdf_f32` |
| `normal_quantile` | `rm_special_normal_quantile` | `normal_quantile_f32` | `rm_special_normal_quantile_f32` |
| `normal_quantile_upper` | `rm_special_normal_quantile_upper` | `normal_quantile_upper_f32` | `rm_special_normal_quantile_upper_f32` |
| `polygamma` | `rm_special_polygamma` | `polygamma_f32` | `rm_special_polygamma_f32` |
| `student_t_cdf` | `rm_special_student_t_cdf` | `student_t_cdf_f32` | `rm_special_student_t_cdf_f32` |
| `zeta` | `rm_special_zeta` | `zeta_f32` | `rm_special_zeta_f32` |
| `zetac` | `rm_special_zetac` | `zetac_f32` | `rm_special_zetac_f32` |
| `fresnel_c` | `rm_special_fresnel_c` | `fresnel_c_f32` | `rm_special_fresnel_c_f32` |
| `fresnel_s` | `rm_special_fresnel_s` | `fresnel_s_f32` | `rm_special_fresnel_s_f32` |
| `fresnel_f` | `rm_special_fresnel_f` | `fresnel_f_f32` | `rm_special_fresnel_f_f32` |
| `fresnel_g` | `rm_special_fresnel_g` | `fresnel_g_f32` | `rm_special_fresnel_g_f32` |
| `sin_integral` | `rm_special_sin_integral` | `sin_integral_f32` | `rm_special_sin_integral_f32` |
| `sin_integral_si` | `rm_special_sin_integral_si` | `sin_integral_si_f32` | `rm_special_sin_integral_si_f32` |
| `cos_integral` | `rm_special_cos_integral` | `cos_integral_f32` | `rm_special_cos_integral_f32` |
| `cos_integral_cin` | `rm_special_cos_integral_cin` | `cos_integral_cin_f32` | `rm_special_cos_integral_cin_f32` |
| `sinh_integral` | `rm_special_sinh_integral` | `sinh_integral_f32` | `rm_special_sinh_integral_f32` |
| `cosh_integral` | `rm_special_cosh_integral` | `cosh_integral_f32` | `rm_special_cosh_integral_f32` |
| `trig_integral_f` | `rm_special_trig_integral_f` | `trig_integral_f_f32` | `rm_special_trig_integral_f_f32` |
| `trig_integral_g` | `rm_special_trig_integral_g` | `trig_integral_g_f32` | `rm_special_trig_integral_g_f32` |
| `fresnel` | `rm_special_fresnel` | `fresnel_f32` | `rm_special_fresnel_f32` |
| `sin_cos_integral` | `rm_special_sin_cos_integral` | `sin_cos_integral_f32` | `rm_special_sin_cos_integral_f32` |
| `expint_ein` | `rm_special_expint_ein` | `expint_ein_f32` | `rm_special_expint_ein_f32` |
| `expint_ei` | `rm_special_expint_ei` | `expint_ei_f32` | `rm_special_expint_ei_f32` |
| `expint_ei_scaled` | `rm_special_expint_ei_scaled` | `expint_ei_scaled_f32` | `rm_special_expint_ei_scaled_f32` |
| `log_integral` | `rm_special_log_integral` | `log_integral_f32` | `rm_special_log_integral_f32` |
| `log_integral_offset` | `rm_special_log_integral_offset` | `log_integral_offset_f32` | `rm_special_log_integral_offset_f32` |
| `bessel_j_nu` | `rm_special_bessel_j_nu` | `bessel_j_nu_f32` | `rm_special_bessel_j_nu_f32` |
| `bessel_y_nu` | `rm_special_bessel_y_nu` | `bessel_y_nu_f32` | `rm_special_bessel_y_nu_f32` |
| `bessel_i_nu` | `rm_special_bessel_i_nu` | `bessel_i_nu_f32` | `rm_special_bessel_i_nu_f32` |
| `bessel_k_nu` | `rm_special_bessel_k_nu` | `bessel_k_nu_f32` | `rm_special_bessel_k_nu_f32` |
| `bessel_i_nu_scaled` | `rm_special_bessel_i_nu_scaled` | `bessel_i_nu_scaled_f32` | `rm_special_bessel_i_nu_scaled_f32` |
| `bessel_k_nu_scaled` | `rm_special_bessel_k_nu_scaled` | `bessel_k_nu_scaled_f32` | `rm_special_bessel_k_nu_scaled_f32` |
| `bessel_jy_nu` | `rm_special_bessel_jy_nu` | `bessel_jy_nu_f32` | `rm_special_bessel_jy_nu_f32` |
| `bessel_ik_nu` | `rm_special_bessel_ik_nu` | `bessel_ik_nu_f32` | `rm_special_bessel_ik_nu_f32` |
| `bessel_j_zero` | `rm_special_bessel_j_zero` | `bessel_j_zero_f32` | `rm_special_bessel_j_zero_f32` |
| `bessel_y_zero` | `rm_special_bessel_y_zero` | `bessel_y_zero_f32` | `rm_special_bessel_y_zero_f32` |
| `bessel_j_prime_zero` | `rm_special_bessel_j_prime_zero` | `bessel_j_prime_zero_f32` | `rm_special_bessel_j_prime_zero_f32` |
| `bessel_j_zeros` | `rm_special_bessel_j_zeros` | `bessel_j_zeros_f32` | `rm_special_bessel_j_zeros_f32` |

| Other public name | Meaning |
|---|---|
| `SpecialError` | Base exception for a failed C call; carries all fields below. |
| `InvalidInputError` | Also a `ValueError`; a nonfinite argument or an argument outside its domain. |
| `NearLimitWarning` | A `UserWarning` for a measured input near a limit. |
| `NoValueError` | Also an `ArithmeticError`; a pole, infinite endpoint value, or overflow. |
| `NoConvergenceError` | Also an `ArithmeticError`; the iteration limit was reached. |
| `LibraryNotFoundError` | An `OSError` raised when the shared library cannot be found at import time. |
| `__version__` | Version string read from `rm_special_version`. |
| `chi2_cdf` | `rm_special_chi2_cdf` | `chi2_cdf_f32` | `rm_special_chi2_cdf_f32` |
| `chi2_sf` | `rm_special_chi2_sf` | `chi2_sf_f32` | `rm_special_chi2_sf_f32` |
| `chi_square_quantile` | `rm_special_chi_square_quantile` | `chi_square_quantile_f32` | `rm_special_chi_square_quantile_f32` |
| `chi_square_quantile_upper` | `rm_special_chi_square_quantile_upper` | `chi_square_quantile_upper_f32` | `rm_special_chi_square_quantile_upper_f32` |
| `poisson_cdf` | `rm_special_poisson_cdf` | `poisson_cdf_f32` | `rm_special_poisson_cdf_f32` |
| `poisson_sf` | `rm_special_poisson_sf` | `poisson_sf_f32` | `rm_special_poisson_sf_f32` |
| `student_t_sf` | `rm_special_student_t_sf` | `student_t_sf_f32` | `rm_special_student_t_sf_f32` |
| `student_t_ppf` | `rm_special_student_t_ppf` | `student_t_ppf_f32` | `rm_special_student_t_ppf_f32` |
| `student_t_two_sided_quantile` | `rm_special_student_t_two_sided_quantile` | `student_t_two_sided_quantile_f32` | `rm_special_student_t_two_sided_quantile_f32` |
| `gamma_dist_cdf` | `rm_special_gamma_dist_cdf` | `gamma_dist_cdf_f32` | `rm_special_gamma_dist_cdf_f32` |
| `gamma_dist_sf` | `rm_special_gamma_dist_sf` | `gamma_dist_sf_f32` | `rm_special_gamma_dist_sf_f32` |
| `gamma_dist_quantile` | `rm_special_gamma_dist_quantile` | `gamma_dist_quantile_f32` | `rm_special_gamma_dist_quantile_f32` |
| `f_quantile` | `rm_special_f_quantile` | `f_quantile_f32` | `rm_special_f_quantile_f32` |
| `f_quantile_upper` | `rm_special_f_quantile_upper` | `f_quantile_upper_f32` | `rm_special_f_quantile_upper_f32` |
| `binomial_sf` | `rm_special_binomial_sf` | `binomial_sf_f32` | `rm_special_binomial_sf_f32` |
| `neg_binomial_cdf` | `rm_special_neg_binomial_cdf` | `neg_binomial_cdf_f32` | `rm_special_neg_binomial_cdf_f32` |

The four `SpecialError` classes expose these fields (the loader's `LibraryNotFoundError` does not):

| Field | Meaning |
|---|---|
| `code` | Full C return code, including the argument position when present. |
| `kind` | Numeric C error kind: 1 invalid input, 2 no value, 3 no convergence. |
| `kind_name` | C kind text, such as `invalid_input` or `no_value`. |
| `position` | Zero-based C argument index, or -1 if no argument is named: `(code >> 8) - 1`. |
| `name` | Core argument name copied from the detail's `field`, empty if unnamed. |
| `reason` | Core explanation copied from the detail's `reason`. |

Errors are raised rather than returned. Underflow can round to zero without raising an error.


### Bulk calls

One call into the library for a whole array. Each row has the bits of the plain call. A bad row
gets NaN and a status that is not 0, and the other rows are unchanged. The interpreter lock is
released during the call, so parts of the rows can run on several threads.

| Python function | C function | Call and input |
|---|---|---|
| `call_batch` | `rm_special_call_batch` | `call_batch(name, inputs, outputs, status)`: float64 buffers (`array.array`, NumPy, `memoryview`); needs no package |
| `call_array` | `rm_special_call_batch` | `call_array(name, inputs)`: lists, NumPy arrays, pandas columns; returns `(values, status)`; needs the extra `pip install pyrmathspecial[numpy]` |
| `BulkStatistics` | `rm_special_call_batch_stats` | The statistics object that `call_array` and `call_batch` return when a statistics parameter is given; fields `summary`, `limits`, `histogram`, `groups`; method `merge` |
| `function_id` (in `pyrmathspecial._bulk`) | `rm_special_function_id` | the id of a name; `KeyError` for an unknown name |

Both calls take optional statistics parameters (the library calculates them in the same pass, not a Python loop): `summary=True`, `limits=[...]`, `histogram=(low, high, bins)`, `groups=ids`, `values=False` (statistics only, no result array), `first_row=` (the number of the first row of a chunk in the whole file) and `stats=` (continue an earlier `BulkStatistics`). They then return a `BulkStatistics` (`call_array` returns `(values, status, statistics)`) with the fields `summary`, `limits`, `histogram`, `groups` and the method `merge` for threads. With no such parameter the return value is the same as before. The statistics describe the results of the formula, not the error margin of the inputs; a failed row is counted and left out; a percentile from a histogram is a range between two bin edges (`Histogram.quantile_bounds`). The C function is `rm_special_call_batch_stats`.

See the [bulk data guide](guide/bulk-data.md) for examples (one column, a constant input, failed rows, chunks, threads) and [benchmarks](benchmarks.md#bulk-calls).

## Threads

The C library has no state; its [Thread rule](c-api.md#rules) permits calls from any thread at the
same time with separate output and detail storage. The Python wrapper creates its own `ErrorDetail`
and output for every call and copies the error strings into the exception. ctypes releases the
Python lock during the C call. No global last-error value is used.

`python/tests/test_threads.py` compares serial results with eight worker threads, repeating all
fixture arguments four times in both precisions. It compares result bits and error class, code,
and name. Two threads also repeatedly make different failing calls together to check that details
stay with their own call. The complete replay test must finish in under 20 seconds.

## Equal bits

Part 3's `python/tests/test_replay.py` reads the Rust result records supplied by the gate through
`RICEMATH_SPECIAL_RESULTS`. It replays all 7,196 fixture rows: 4,057 f64 and 3,139 f32, covering all
21 functions and their twins. Successful Python results have exactly the Rust result bits, including
signed zero and exactly widened f32 results. Errors match the Rust code and corresponding Python
exception class; invalid-input errors also match the core argument name.

This proves equality for the fixture arguments, including their errors and boundary cases. It is
not an accuracy guarantee over the full domain. See the [validation report](validation-report.json)
and [accuracy discussion](../README.md#accuracy-and-validation) for the numerical checks.

## Example

Run [python/examples/example.py](../python/examples/example.py) with the setup above. It computes
Gamma, log Gamma, the error function and its inverse, incomplete Gamma and beta, and an f32 Gamma.
It then catches a pole and a NaN argument error. Output uses 17 significant digits for f64 and
9 for f32, matching the [C example](c-api.md#example).

The error lines deliberately show `code >> 8`, as the C example does: 0 means no named argument
and 2 means the second argument. This display differs from the Python exception's zero-based
`position` field described above. `python/tests/test_example.py` runs the script in a subprocess,
compares its output to this block and the C guide's block, and checks API table coverage.

<!-- expected output of python/examples/example.py -->
```text
gamma(4.5) = 11.63172839656745
ln_gamma(100) = 359.1342053695754
erf(0.5) = 0.52049987781304652
erf_inv(erf(0.5)) = 0.5
gamma_p(2.5, 1.5) = 0.30001416412137244
beta_inc(2.5, 3.5, 0.4) = 0.48690419152611697
gamma_f32(4.5) = 11.6317282
gamma(-3): code 2, kind 2, position 0, name no_value
gamma_p(2.5, NaN): code 513, kind 1, position 2, name invalid_input
detail field x
```
## Uncertain inputs

A measurement is any object with numeric `nominal` and `std_dev` attributes. The same function
accepts it in place of a number, next to plain numbers or other measurements. Plain calls do not
change. This example compares the two calls side by side:

```python
import pyrmathspecial as special


class Measurement:
    """A first-order measurement: a nominal value and a standard deviation."""

    def __init__(self, nominal: float, std_dev: float) -> None:
        """Keep the two numbers."""
        self.nominal = nominal
        self.std_dev = std_dev

    def __sub__(self, shift: float) -> "Measurement":
        return Measurement(self.nominal - shift, self.std_dev)

    def __rmul__(self, scale: float) -> "Measurement":
        return Measurement(scale * self.nominal, abs(scale) * self.std_dev)

    def __radd__(self, shift: float) -> "Measurement":
        return Measurement(shift + self.nominal, self.std_dev)


plain = special.erf(0.5)
measured = special.erf(Measurement(0.5, 0.01))
print(plain)
print(measured.nominal, measured.std_dev)
```

```text
0.5204998778130465
0.5204998778130465 0.008787825789354447
```

The result is built with your operators as `value + sum(g[i] * (x[i] - x[i].nominal))`, where the
gradient `g` comes from the C library. If a measurement has a `covariance(other)` method, the
correlations go to the C library, and the same object in two arguments has correlation 1. A
nominal value out of range, or a negative or non-finite `std_dev`, raises the usual error classes
and the message names `std_dev` or the input. An input near a limit issues `special.NearLimitWarning`
(a `UserWarning`) that names the input. An output without a valid deviation raises
`special.SpecialError`. The Struve functions and `gamma_sign` take plain numbers only, and a list or
an array of measurements raises `TypeError`.

