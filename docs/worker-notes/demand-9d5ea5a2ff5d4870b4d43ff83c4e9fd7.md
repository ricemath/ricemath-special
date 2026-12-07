# demand-9d5ea5a2 SPECIAL-PYTHON-WHEEL-PYRMSPECIAL
Plan: rename python/ricemath_special -> python/pyrmspecial, extend _native.load() with _lib/ lookup,
add python/pyproject.toml + setup.py (cargo build + copy lib, platform wheel), gate wheel step,
.github/workflows/wheels.yml (cibuildwheel), docs Install section, README line.
- renamed package, extended load() order (env, _lib, target/release); next pyproject/setup.py
- wheel builds py3-none-linux_x86_64 with _lib; pip needs ./python (bare 'python' is a requirement name); next gate step
- gate wheel step passes in isolation (9 replay tests from installed wheel); next workflow + docs
- wheels.yml written (cibuildwheel/upload-artifact SHAs are owner placeholders: no network to read real commits); docs+README done; running full gate
- gate-prerequisites.mjs forbids tool SKIPPED lines; made setuptools+wheel required like pytest, removed skip branch; rerunning gate
- check_lints forbids noqa: setup.py now uses setuptools self.spawn with --manifest-path; rerunning gate
