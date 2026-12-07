# pyrmspecial

Python bindings for the `ricemath-special` Rust crate: gamma, beta, error functions and their
incomplete and inverse forms in f64 and f32. The wheel holds the crate's C library and calls it
with ctypes (standard library only); there is no runtime dependency.

```python
import pyrmspecial

pyrmspecial.gamma(5.0)
```

Licence: MIT OR Apache-2.0. Source: https://github.com/ricemath/ricemath-special-rust
