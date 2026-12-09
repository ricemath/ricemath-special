# pyrmathspecial

This package calculates real special functions in Python: gamma, beta and error functions.
It also calculates their incomplete and inverse forms.
It is for engineers and scientists who need these functions with known accuracy.
Each function is available in f64 and in f32.
The calculation uses Stirling series, reflection formulas, recurrences and continued fractions.

## Install

```sh
pip install pyrmathspecial
```

The package supports CPython 3.11 and later versions.
Each wheel is one abi3 wheel (`cp311-abi3`) for all these Python versions.
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux).
- macOS x86_64 and arm64 (macOS 11.0 and later).
- Windows amd64.

A wheel has no runtime dependency.
You do not need a Rust toolchain or a compiler to install a wheel.
See the [install guide](https://github.com/ricemath/ricemath-special/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-special/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-special/blob/main/docs/python-notes.md).

## Example

This example calculates gamma, the error function and an f32 gamma value.
Then it catches the error of a pole.

```python
import pyrmathspecial as special

print(f"{special.gamma(4.5):.17g}")
print(f"{special.erf(0.5):.17g}")
print(f"{special.gamma_f32(4.5):.9g}")
try:
    special.gamma(-3.0)
except special.NoValueError as error:
    print(error.kind_name)
```

The example prints this output:

```text
11.63172839656745
0.52049987781304652
11.6317282
no_value
```

## What you can calculate

Each function below has an f32 twin with the suffix `_f32`, for example `gamma_f32`.
All arguments and results are dimensionless.

- Gamma: `gamma`, `ln_gamma` (log of the absolute value), `gamma_sign`, `digamma` and `trigamma`.
- Beta and ratios: `beta`, `ln_beta`, `gamma_ratio` (Gamma(a) / Gamma(b)) and `pochhammer` (rising factorial).
- Error functions: `erf`, `erfc`, `erfcx` (scaled complement) and `dawson` (Dawson's integral).
- Inverse error functions: `erf_inv` and `erfc_inv`.
- Incomplete gamma: `gamma_p` (lower), `gamma_q` (upper), `gamma_p_inv` and `gamma_q_inv`.
- Incomplete beta: `beta_inc` (regularized) and `beta_inc_inv`.

The package also gives `__version__`, the version of the library.

## Errors and number types

The functions without a suffix take f64 arguments.
The `_f32` twins round the arguments to f32 and calculate in f32.
All functions return a Python `float`.
A good f32 result is widened exactly to f64.
Every argument must be finite.
The functions check the arguments in signature order.

A failed call raises an exception. The function does not return an error value.

- `SpecialError`: the base class of a failed call.
- `InvalidInputError`: also a `ValueError`. An argument is not finite or is outside its domain.
- `NoValueError`: also an `ArithmeticError`. The result is a pole, an infinite endpoint value or an overflow.
- `NoConvergenceError`: also an `ArithmeticError`. The method reached its iteration limit.
- `LibraryNotFoundError`: an `OSError`. The import cannot find the shared library.

A `SpecialError` has these fields: `code`, `kind` (1 invalid input, 2 no value, 3 no convergence),
`kind_name`, `position` (zero-based argument index, or -1), `name` (argument name) and `reason`.
An underflow can round to zero. An underflow is not an error.

## Accuracy

The results of the package have the same bits as the results of the Rust crate.
The validation report covers 21 root functions with 7,196 fixture rows: 4,057 rows in f64 and 3,139 rows in f32.
The fixtures compare the Rust results with mpmath at 60 or more digits.
They also use other identities and scipy.special.
The `worst` value in the report is the largest error divided by `eps * scale`.
The scale includes input sensitivity, so this value is not an ulp bound.
The largest `worst` value is 6.312 in f64 (`beta`) and 18.44 in f32 (`beta_inc_inv`).
These are fixture results, not guarantees over the full domain.
See the [validation report](https://github.com/ricemath/ricemath-special/blob/main/docs/validation-report.json)
and the [Python guide](https://github.com/ricemath/ricemath-special/blob/main/docs/python.md).

## Rust core

The package calls the Rust crate [`ricemath-special`](https://crates.io/crates/ricemath-special).
The wheel contains a compiled pyo3 module, `pyrmathspecial._native_pyo3`.
When that module is not present, the package uses a ctypes layer over the C library of the crate.
The two layers give the same names, results and exceptions.

## Licence

`MIT OR Apache-2.0`.
