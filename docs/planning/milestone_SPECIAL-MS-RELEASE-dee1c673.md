# Milestone SPECIAL-MS-RELEASE-dee1c673: Release: the next version

- SPECIAL-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/special: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | 1805b83128ad5f5f4600081bdbe1eacfccfa8c07
- SPECIAL-PYTHON-PYO3-PYRMATHSPECIAL | Python pyrmathspecial by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - SPECIAL-PYTHON-PYO3-PYRMATHSPECIAL-1 | pyo3 package and exception classes for pyrmathspecial._native_pyo3 | 67dfdc9fbbee9b96069a2e949880062677325829
    - SPECIAL-PYTHON-WHEEL-PYRMATHSPECIAL | Python wheel pyrmathspecial: the Rust C library inside a platform wheel, import package pyrmathspecial, gate step, wheel workflow | 360f0362073e9548ca11423c05982d4326d77aa7
  - SPECIAL-PYTHON-PYO3-PYRMATHSPECIAL-2 | pyo3 functions with the same names, parameters and defaults as the ctypes package | 2e863af6b88965bdf111de62af076da53f8b2759
  - SPECIAL-PYTHON-PYO3-PYRMATHSPECIAL-3 | pyrmathspecial imports pyo3 first, replay through pyo3, maturin wheel, workflow and docs | 6177eb510fb56dbcf400682c1c6fc0494311e67c
