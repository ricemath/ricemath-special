# HANDOFF: unfinished hand work on the `special` crate (2026-12-24)

Status: **WIP snapshot, not finished, gate NOT run on this tree.** Taken while the first author was still writing.
Base: `origin/dev-001` at 1d24a987. Branch of this snapshot: `task/special-hand-20261224-xo-wip`.

What is in it: a new Rust function family `lambert` (the Lambert W function): `src/lambert.rs`, `spec/lambert.yaml`,
`tests/lambert.rs`, oracle data `tests/data/lambert/*.tsv` made by `tools/oracle/gen_lambert.py`, plus one line each in
`src/lib.rs`, `tools/check_specs.py`, `CHANGELOG.md` and two lines in `docs/uncertainty-scope.md`.

To finish (a new Claude session, e.g. on jeltz):
1. Clone `ricemath/ricemath-special`, check out this branch, read `AGENTS.md` and `PLAN.md` (tests first, no `unsafe`/`allow`,
   no Numerical Recipes/GSL/GPL code, never edit `tests/fixtures/`).
2. Check `tools/`: the rules say never edit `tools/`; the snapshot adds `tools/oracle/gen_lambert.py` and one line in
   `tools/check_specs.py`. Confirm that is how earlier rows of this crate did it (`git log -- tools/oracle`); if not, drop them.
3. Run `bash tools/gate.sh` in a private log folder; one gate at a time (overlapping gates collide in maturin). Need `GATE GREEN`.
4. Fix what fails, commit with `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`, and push as a hand branch
   `task/special-hand-20261224-xo` (do not label it factory work).
5. Do not mark any row READY without a writer token.
