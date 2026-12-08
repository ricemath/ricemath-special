# pyrmathspecial

Python bindings for the `ricemath-special` Rust crate: gamma, beta, error functions and their
incomplete and inverse forms in f64 and f32. The wheel (CPython 3.11+, abi3) holds the compiled
pyo3 module `pyrmathspecial._native_pyo3`, which the package uses, and the ctypes layer over the crate's
C library as the fallback; there is no runtime dependency.

```python
import pyrmathspecial

pyrmathspecial.gamma(5.0)
```

Licence: MIT OR Apache-2.0. Source: https://github.com/ricemath/ricemath-special-rust
