# Worker notes: SPECIAL-PYTHON-PYO3-PYRMSPECIAL-2

Plan: add the 21 ctypes functions (f64 and f32 forms, 42 names) to python/pyo3/src/lib.rs with a macro,
same parameter names (text signature), GIL released with py.detach, panics caught as in capi, errors via
to_pyerr. Tests: plain pytest in python/pyo3/tests/test_pyo3_functions.py (the project has pytest, no
pytest-bdd). The ctypes layer has no slice function, so the slice scenarios check that no slice function exists.
- started: read lib.rs, _functions.py, capi macros.
- lib.rs: function! macro, run() with py.detach + catch_unwind; clippy and fmt clean. Committed.
- test_pyo3_functions.py written (seeded inputs, bit compare, errors, signatures, no unsafe). Running tools/gate.sh.
- gate run 1: 159 passed, 5 failed (ctypes raises ctypes.ArgumentError for a buffer, not TypeError); fixed the test, gate run 2 started.
