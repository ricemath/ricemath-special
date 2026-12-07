# demand-9d5ea5a2 SPECIAL-PYTHON-WHEEL-PYRMSPECIAL
Plan: rename python/ricemath_special -> python/pyrmspecial, extend _native.load() with _lib/ lookup,
add python/pyproject.toml + setup.py (cargo build + copy lib, platform wheel), gate wheel step,
.github/workflows/wheels.yml (cibuildwheel), docs Install section, README line.
- renamed package, extended load() order (env, _lib, target/release); next pyproject/setup.py
