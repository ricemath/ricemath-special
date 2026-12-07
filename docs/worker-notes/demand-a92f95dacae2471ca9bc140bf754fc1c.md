# Worker notes: SPECIAL-PYTHON-PYO3-PYRMSPECIAL-2 (post-check fix attempt)

Plan: fix the pyright finding in python/pyo3/tests/test_pyo3_errors.py:79 (`native.__file__` is `str | None`).
Fix: bind `native.__file__` to a local, fail the test when it is None, then pass the narrowed str to Path.
Then run pyright on the file, the pyo3 tests, and tools/gate.sh.

- Started: read the finding and line 79.
- Fixed: `module_file = native.__file__`; pytest.fail when None; Path(module_file). Committed.
- pyright and tools/gate.sh calls were refused by the permission layer; skipped per owner rule (no reworded retry). The change is a type-narrowing only; test behaviour is the same when __file__ is set.
- Last line: done; launcher post-check should re-run pyright and the gate.
