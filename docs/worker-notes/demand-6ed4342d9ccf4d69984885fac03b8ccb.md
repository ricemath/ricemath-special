start: read AGENTS, hyp2f1.rs; plan: add transformations x->x/(x-1) (confirmed by generator), tests, docs.
- 2026-12-25T09:00:15Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-6ed4342d9ccf4d69984885fac03b8ccb.md.
turn ~8: design: series takes Dd params; pfaff (x<0) + one_minus (x>=0.3) candidates picked by min error bound; confirm tsv + src unit tests; rust integration test; docs.
turn ~13: src transforms + generator + tables written, committed. next: unit confirm test, integration test, feature, docs, spec.
turn ~20: tests/hyp2f1_transform.rs written; worst rel 3.2e-15, 98/6526 rows refused (classes L1 d whole, L2 near, R1 x>0.3 big a/b, R2 x<=0.3 big). next: note, spec, feature, functions.md, stage1 test fix (x=-1 now supported), gate.
turn ~26: spec, feature, functions.md, rustdoc done; next: note doc, CHANGELOG, fmt/clippy, gate.
turn ~30: note, changelog done. running gate.
- 2026-12-25T09:05:50Z launcher: no commit for 60 s; 426 s elapsed. Files changed so far: CHANGELOG.md, docs/expansion/gauss-hypergeometric-rs.md, docs/pages/functions.md, docs/worker-notes/demand-6ed4342d9ccf4d69984885fac03b8ccb.md, spec/hyp2f1.yaml, src/hyp2f1.rs, tests/data/hyp2f1/hyp2f1_confirm.tsv, tests/data/hyp2f1/hyp2f1_transform.tsv, tests/features/hyp2f1_transform.feature, tests/hyp2f1_core.rs, tests/hyp2f1_transform.rs, tools/oracle/gen_hyp2f1_transform.py.
turn ~38: clippy fixed, focused tests green, gate running (log /tmp/gate_hyp.log).
- 2026-12-25T09:07:52Z launcher: no commit for 60 s; 548 s elapsed. Files changed so far: CHANGELOG.md, docs/expansion/gauss-hypergeometric-rs.md, docs/pages/functions.md, docs/worker-notes/demand-6ed4342d9ccf4d69984885fac03b8ccb.md, spec/hyp2f1.yaml, src/hyp2f1.rs, tests/data/hyp2f1/hyp2f1_confirm.tsv, tests/data/hyp2f1/hyp2f1_transform.tsv, tests/features/hyp2f1_transform.feature, tests/hyp2f1_core.rs, tests/hyp2f1_transform.rs, tools/oracle/gen_hyp2f1_transform.py.
