# Worker notes demand-11a528c8

Plan: make pyrmspecial/__init__ prefer _native_pyo3, build wheel with maturin (pyo3, abi3) holding pyo3 module + ctypes layer + C lib, gate wheel step installs/imports/replays via pyo3, replay test param over pyo3, wheels.yml to maturin-action, docs note.
Why: task SPECIAL-PYTHON-PYO3-PYRMSPECIAL-3; plain pytest tests (project already uses pytest under python/tests).
- maturin wheel builds (cp311-abi3, holds pyo3 module + ctypes layer + C lib); gate step rewritten; next: replay pyo3 param + test_pyo3_wheel.py
- replay parametrized (package/ctypes/pyo3), test_pyo3_wheel.py written, wheels.yml on maturin-action; next: docs + run tests/ruff
- source-tree tests run; next: full wheel-step check in fresh venv, then gate
- gate run1: prerequisites test broke on maturin in tool list; moved maturin check into wheel step; rerun gate
- 2026-12-07T22:29:42Z launcher: no commit for 60 s; 431 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-11a528c87c6a4c3bbfbc8ff88d07281e.md, python/.gitignore, python/README.md, python/pyo3/tests/test_pyo3_errors.py, python/pyo3/tests/test_pyo3_functions.py, python/pyproject.toml, python/pyrmspecial/__init__.py, python/pyrmspecial/__init__.pyi, python/setup.py, python/tests/test_pyo3_wheel.py.
- 2026-12-07T22:30:47Z launcher: no commit for 62 s; 495 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-11a528c87c6a4c3bbfbc8ff88d07281e.md, python/.gitignore, python/README.md, python/pyo3/tests/test_pyo3_errors.py, python/pyo3/tests/test_pyo3_functions.py, python/pyproject.toml, python/pyrmspecial/__init__.py, python/pyrmspecial/__init__.pyi, python/setup.py, python/tests/test_pyo3_wheel.py.
