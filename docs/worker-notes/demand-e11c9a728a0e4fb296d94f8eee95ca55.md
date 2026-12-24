Plan: write tests/hyp1f1.rs, src/hyp1f1.rs (double-double series, Kummer for x<0), tools/oracle/gen_hyp1f1.py generator + data, docs, spec.
- 2026-12-24T22:29:31Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-e11c9a728a0e4fb296d94f8eee95ca55.md.
built src/hyp1f1.rs (dd series); next: generator tools/oracle/gen_hyp1f1.py, tests/hyp1f1.rs, docs, spec
- 2026-12-24T22:32:02Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-e11c9a728a0e4fb296d94f8eee95ca55.md, src/hyp1f1.rs, src/lib.rs, tools/oracle/gen_hyp1f1.py.
- 2026-12-24T22:33:02Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/worker-notes/demand-e11c9a728a0e4fb296d94f8eee95ca55.md, src/hyp1f1.rs, src/lib.rs, tools/oracle/gen_hyp1f1.py.
tests/hyp1f1.rs and generator written; generator running (slow mpmath); next: run tests, document unsupported table, docs+spec
- 2026-12-24T22:35:03Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: docs/worker-notes/demand-e11c9a728a0e4fb296d94f8eee95ca55.md, src/hyp1f1.rs, src/lib.rs, tests/hyp1f1.rs, tools/oracle/gen_hyp1f1.py.
docs sections/spec written; waiting for generator output tests/data/hyp1f1.tsv, then run tests and fill unsupported table
- 2026-12-24T22:37:04Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: docs/worker-notes/demand-e11c9a728a0e4fb296d94f8eee95ca55.md, spec/hyp1f1.yaml, src/hyp1f1.rs, src/lib.rs, tests/hyp1f1.rs, tools/check_specs.py, tools/oracle/gen_hyp1f1.py.
- 2026-12-24T22:38:05Z launcher: no commit for 60 s; 604 s elapsed. Files changed so far: docs/worker-notes/demand-e11c9a728a0e4fb296d94f8eee95ca55.md, spec/hyp1f1.yaml, src/hyp1f1.rs, src/lib.rs, tests/hyp1f1.rs, tools/check_specs.py, tools/oracle/gen_hyp1f1.py.
generator v1 data had out-of-region points; regenerating to /tmp/new.tsv (region filter)
tests pass on filtered v1 data (worst 3e-16 M, 4e-14 ln); regenerating clean data to /tmp/new.tsv then swap in; then docs table, gate
- 2026-12-24T22:41:37Z launcher: no commit for 60 s; 816 s elapsed. Files changed so far: CHANGELOG.md, PROVENANCE.md, docs/expansion/kummer-hypergeometric-rs.md, docs/pages/functions.md, docs/worker-notes/demand-e11c9a728a0e4fb296d94f8eee95ca55.md, spec/hyp1f1.yaml, src/hyp1f1.rs, src/lib.rs, tests/data/hyp1f1.tsv, tests/hyp1f1.rs, tools/check_specs.py, tools/oracle/gen_hyp1f1.py.
