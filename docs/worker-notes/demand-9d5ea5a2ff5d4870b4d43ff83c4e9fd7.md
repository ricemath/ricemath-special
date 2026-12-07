# demand-9d5ea5a2 SPECIAL-PYTHON-WHEEL-PYRMSPECIAL (post-check fixes)
Plan: fix pyright __all__ findings (static __all__ in stub + runtime), vulture unused attrs (whitelist),
cut new files 7->6 by dropping python/.gitignore (setup.py puts build output under target/), rerun gate.
- edits done (NAMES, stub __all__, whitelist, build under target/, dropped python/.gitignore); running gate
- ruff PYI035 on stub __all__: dropped it, test reads vars(special)['__all__']; gate running
- 2026-12-07T19:28:21Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-9d5ea5a2ff5d4870b4d43ff83c4e9fd7.md, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmspecial/__init__.py, python/pyrmspecial/__init__.pyi, python/pyrmspecial/_errors.py.
- 2026-12-07T19:29:23Z launcher: no commit for 61 s; 273 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-9d5ea5a2ff5d4870b4d43ff83c4e9fd7.md, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmspecial/__init__.py, python/pyrmspecial/__init__.pyi, python/pyrmspecial/_errors.py.
