Plan: add src/airy.rs (Ai,Bi,derivs,scaled,all-four,zeros), oracle gen_airy.py, tests/airy.rs, spec, docs.
- 2026-12-24T13:37:08Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-bc2ab8a1faac41e0b131731b9ede66fc.md.
- 2026-12-24T13:39:08Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-bc2ab8a1faac41e0b131731b9ede66fc.md, src/generated/airy_consts.rs, tests/data/airy/airy.tsv, tests/data/airy/airy_f32.tsv, tests/data/airy/zeros.tsv, tools/oracle/gen_airy.py.
- 2026-12-24T13:40:09Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-bc2ab8a1faac41e0b131731b9ede66fc.md, src/generated/airy_consts.rs, tests/data/airy/airy.tsv, tests/data/airy/airy_f32.tsv, tests/data/airy/zeros.tsv, tools/oracle/gen_airy.py.
airy.rs, gen_airy.py written; now tests/airy.rs, wiring, run
tests/airy.rs 7 pass; next spec, docs, gate
spec, functions.md done; next expansion note, PLAN, CHANGELOG, gate
gate rerun after moving consts to src/airy_consts.rs
gate rerun 3 after footer fix
waiting gate run 4 (after rustfmt)
