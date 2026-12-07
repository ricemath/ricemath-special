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
- 2026-12-07T19:15:27Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-9d5ea5a2ff5d4870b4d43ff83c4e9fd7.md, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmspecial/__init__.py, python/pyrmspecial/__init__.pyi.
- 2026-12-07T19:16:29Z launcher: no commit for 60 s; 426 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-9d5ea5a2ff5d4870b4d43ff83c4e9fd7.md, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmspecial/__init__.py, python/pyrmspecial/__init__.pyi.
- 2026-12-07T19:17:31Z launcher: no commit for 62 s; 489 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-9d5ea5a2ff5d4870b4d43ff83c4e9fd7.md, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmspecial/__init__.py, python/pyrmspecial/__init__.pyi.
- 2026-12-07T19:18:35Z launcher: no commit for 60 s; 552 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-9d5ea5a2ff5d4870b4d43ff83c4e9fd7.md, python/.gitignore, python/LICENSE-APACHE, python/LICENSE-MIT, python/README.md, python/examples/example.py, python/pyproject.toml, python/pyrmspecial/__init__.py, python/pyrmspecial/__init__.pyi.
