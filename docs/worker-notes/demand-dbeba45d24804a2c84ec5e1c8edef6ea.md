# Worker notes: SPECIAL-STABLE-ELEMENTARY-HELPERS-RS
- Plan: new src/stable.rs (generic over Float, so f32 and f64), tests/stable.rs replaying tests/data/stable*.tsv from tools/oracle/gen_stable.py (mpmath only).
- logistic.yaml draft differs in meaning (draft: Result, logit endpoints NoValue; text: endpoints +-inf), so the draft stays in docs/sverif/proposed.
- Then docs (functions.md, expansion note), CHANGELOG, PLAN.md. Gate needs many tools; run cargo fmt/clippy/test.
- Done: src/stable.rs, tests/stable.rs, generator, docs, CHANGELOG. Next: run gate steps (fmt, check_specs, check_fixtures, no_std build).
- 2026-12-25T01:03:59Z launcher: no commit for 60 s; 1002 s elapsed. Files changed so far: CHANGELOG.md, docs/expansion/stable-elementary-helpers-rs.md, docs/pages/functions.md, docs/worker-notes/demand-dbeba45d24804a2c84ec5e1c8edef6ea.md, src/lib.rs, src/stable.rs, tests/data/stable.tsv, tests/data/stable_f32.tsv, tests/stable.rs, tools/oracle/gen_stable.py.
- Final: all cargo tests, clippy, fmt, lint checks pass; full tools/gate.sh not run (needs many external tools).
- 2026-12-25T01:06:00Z launcher: no commit for 60 s; 1123 s elapsed. Files changed so far: CHANGELOG.md, docs/expansion/stable-elementary-helpers-rs.md, docs/pages/functions.md, docs/uncertainty-scope.md, docs/worker-notes/demand-dbeba45d24804a2c84ec5e1c8edef6ea.md, src/lib.rs, src/stable.rs, tests/data/stable.tsv, tests/data/stable_f32.tsv, tests/stable.rs, tools/oracle/gen_stable.py.
