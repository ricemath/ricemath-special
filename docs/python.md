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
in f32. Both return a Python `float`; a successful f32 result is widened exactly to f64.
Every argument must be finite. Domains and endpoint errors follow the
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
