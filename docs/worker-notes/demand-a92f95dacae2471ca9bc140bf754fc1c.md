# Worker notes: SPECIAL-PYTHON-PYO3-PYRMSPECIAL-2 (attempt: fix pyright findings)

Plan: fix the two pyright lint-red findings in python/pyo3/tests/test_pyo3_functions.py.
- `_native_pyo3` has no stub, so import it with importlib.import_module (module type, attributes are Any).
- `pyrmspecial.__all__` is not in __init__.pyi; read it with vars(pyrmspecial)["__all__"], as python/tests/test_package.py does.
Same import fix in test_pyo3_errors.py for consistency. Then run pyright, ruff, the pyo3 tests and tools/gate.sh.
