# Worker notes: SPECIAL-PYTHON-PYO3-PYRMSPECIAL-2 (post-check fix attempt)

Plan: fix the pyright finding in python/pyo3/tests/test_pyo3_errors.py:79 (`native.__file__` is `str | None`).
Fix: bind `native.__file__` to a local, fail the test when it is None, then pass the narrowed str to Path.
Then run pyright on the file, the pyo3 tests, and tools/gate.sh.

- Started: read the finding and line 79.
