# pyrmathspecial: notes for Python users

## Number types

Each function takes real numbers and returns a Python `float`.
You can give a `float` or an `int`.
The functions without a suffix calculate in f64.

```python
import pyrmathspecial as special

assert special.gamma(5) == special.gamma(5.0) == 24.0
assert type(special.gamma(5)) is float
```

## The f32 forms

Each function has an f32 form with the suffix `_f32`, for example `gamma_f32` and `erf_inv_f32`.
An f32 form rounds each argument to f32 and calculates in f32.
It returns the f32 result as a Python `float`.

```python
import pyrmathspecial as special

assert type(special.gamma_f32(4.5)) is float
assert special.erf_f32(0.5) != special.erf(0.5)
```

## Sequences, buffers and arrays

Each argument is one number, and each result is one number.
The functions do not take a `list`, a `tuple`, an `array.array` or a `memoryview`.
Use a comprehension to calculate many values, for example `[special.erf(x) for x in values]`.

## NaN and infinity

Each argument must be finite.
A NaN or an infinite argument raises `InvalidInputError`.
A pole, an infinite endpoint value or an overflow raises `NoValueError`.
An underflow can round to zero without an error.

```python
import pyrmathspecial as special

try:
    special.gamma(float("nan"))
except special.InvalidInputError as error:
    assert (error.name, error.position) == ("x", 0)
```

## Exceptions

The exceptions of a failed calculation are subclasses of `SpecialError`.

| Python class | Also a | Rust error | C status kind |
|---|---|---|---|
| `InvalidInputError` | `ValueError` | `Error::InvalidInput` | 1, `invalid_input` |
| `NoValueError` | `ArithmeticError` | `Error::NoValue` | 2, `no_value` |
| `NoConvergenceError` | `ArithmeticError` | `Error::NoConvergence` | 3, `no_convergence` |

An exception has the fields `code`, `kind`, `kind_name`, `position`, `name` and `reason`.
For an invalid argument, `code` is the kind plus 256 times the argument number, which starts at 1.
`position` starts at 0, and it is -1 when no argument is named.
`LibraryNotFoundError` is an `OSError`, not a `SpecialError`.

```python
import pyrmathspecial as special

try:
    special.gamma_p(2.5, float("inf"))
except ValueError as error:
    assert (error.kind, error.name, error.position, error.code) == (1, "x", 1, 513)
```

## Keyword arguments

You can give each argument by position or by name.
The names are the names in the type stub.
No argument has a default value.

```python
import pyrmathspecial as special

assert special.beta_inc(a=2.0, b=3.0, x=0.5) == special.beta_inc(2.0, 3.0, 0.5)
```

## Threads and the GIL

You can call the functions from many threads.
The pyo3 module releases the GIL during the calculation.
The ctypes layer also releases the GIL during the C call.
The library keeps no error state between calls, so each exception belongs to its own call.

## pyo3 module or ctypes layer

The package uses the compiled module `pyrmathspecial._native_pyo3` when it can import it.
A wheel contains this module.
Otherwise, the package uses a ctypes layer over the C library.
Both give the same names, results and exception names.
The private name `_BACKEND_NAME` shows the layer in use.

```python
import pyrmathspecial

print(pyrmathspecial._BACKEND_NAME)  # pyo3 or ctypes
```

## Differences from the Rust API

- The function names and argument names are the same. Python has all functions in one namespace.
- Rust functions are generic over `f64` and `f32`. Python uses the suffix `_f32` for `f32`.
- Rust returns a `Result`. Python returns a `float` or raises an exception.
- `gamma_sign` returns a `float`, not an `int`. The Rust function also returns a float type.
- The Rust constant `VERSION` is `__version__` in Python. The package reads it from the C library.
- All arguments and results are dimensionless. No function returns a tuple.

## Type information

The package contains `py.typed` and a `.pyi` stub, so type checkers see the signatures.
The stub declares `float` for each argument and result.

## Source package and free-threaded wheels

The workflow job `sdist` builds a source package with `maturin sdist`; the package holds no C library, because the module file `_native_pyo3` exports the C functions through the list in `python/pyo3/src/keep.rs` (made by `tools/gen_keep.py`) and the ctypes layer loads that file as its last choice.
The job `freethreaded` builds wheels for Python 3.14t with `--no-default-features --features free-threaded`, which declares the module with `gil_used = false`; the abi3 wheels cannot serve free-threaded Python.
Both kinds of file are uploaded as artifacts named `extra-...`, and the job `publish` does not take them.
