# Worker notes: SPECIAL-STABLE-ELEMENTARY-HELPERS-RS
- Plan: new src/stable.rs (generic over Float, so f32 and f64), tests/stable.rs replaying tests/data/stable*.tsv from tools/oracle/gen_stable.py (mpmath only).
- logistic.yaml draft differs in meaning (draft: Result, logit endpoints NoValue; text: endpoints +-inf), so the draft stays in docs/sverif/proposed.
- Then docs (functions.md, expansion note), CHANGELOG, PLAN.md. Gate needs many tools; run cargo fmt/clippy/test.
- Done: src/stable.rs, tests/stable.rs, generator, docs, CHANGELOG. Next: run gate steps (fmt, check_specs, check_fixtures, no_std build).
