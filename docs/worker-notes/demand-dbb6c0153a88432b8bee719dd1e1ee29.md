Plan: fix 194 ruff findings in tools/oracle/gen_fixtures.py, behaviour unchanged.
Then drop its pair from tools/lint/ruff-baseline.toml and refresh its sha256 line in tests/fixtures/MANIFEST (hash of the generator source).
No scipy here, so the generator cannot be re-run; I check by ruff and by tools/check_fixtures.py.
- start: read AGENTS.md, ruff stats; reading the file next.
