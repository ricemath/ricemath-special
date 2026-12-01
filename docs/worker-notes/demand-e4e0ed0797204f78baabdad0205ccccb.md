# SPECIAL-INVERSE-ERF-AND-ERFC

Read AGENTS.md, PLAN.md, src/erf_inv.rs module doc, spec/erf_inv.yaml, and the gamma/erf models.
Write tests/erf_inv.rs first (replay counts plus route P), then implement erf_inv and erfc_inv from the module doc.
Set spec status to implemented. Change only src/erf_inv.rs, tests/erf_inv.rs, spec/erf_inv.yaml.
Run tools/gate.sh and keep it green. No fixtures, no tools, no lib.rs edits.
Measured forward erfc at fixture roots: q=1e-300 round trip is 24 eps at the scipy root and about 1000 eps one ulp away. Solver must hit that float. Writing bracketed Newton now.
- 2026-12-01T09:20:35Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-e4e0ed0797204f78baabdad0205ccccb.md.
- 2026-12-01T09:21:35Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-e4e0ed0797204f78baabdad0205ccccb.md.
- 2026-12-01T09:22:35Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-e4e0ed0797204f78baabdad0205ccccb.md.
- 2026-12-01T09:23:35Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-e4e0ed0797204f78baabdad0205ccccb.md.
- 2026-12-01T09:24:36Z launcher: no commit for 60 s; 330 s elapsed. Files changed so far: docs/worker-notes/demand-e4e0ed0797204f78baabdad0205ccccb.md.
- 2026-12-01T09:25:36Z launcher: no commit for 60 s; 390 s elapsed. Files changed so far: docs/worker-notes/demand-e4e0ed0797204f78baabdad0205ccccb.md.
- 2026-12-01T09:26:36Z launcher: no commit for 60 s; 451 s elapsed. Files changed so far: docs/worker-notes/demand-e4e0ed0797204f78baabdad0205ccccb.md.
- 2026-12-01T09:27:36Z launcher: no commit for 60 s; 511 s elapsed. Files changed so far: docs/worker-notes/demand-e4e0ed0797204f78baabdad0205ccccb.md.
- 2026-12-01T09:28:36Z launcher: no commit for 60 s; 571 s elapsed. Files changed so far: docs/worker-notes/demand-e4e0ed0797204f78baabdad0205ccccb.md.
- 2026-12-01T09:29:36Z launcher: no commit for 60 s; 631 s elapsed. Files changed so far: docs/worker-notes/demand-e4e0ed0797204f78baabdad0205ccccb.md.
- 2026-12-01T09:30:36Z launcher: no commit for 60 s; 691 s elapsed. Files changed so far: docs/worker-notes/demand-e4e0ed0797204f78baabdad0205ccccb.md.
- 2026-12-01T09:31:37Z launcher: no commit for 60 s; 751 s elapsed. Files changed so far: docs/worker-notes/demand-e4e0ed0797204f78baabdad0205ccccb.md.
- 2026-12-01T09:33:07Z launcher: no commit for 60 s; 842 s elapsed. Files changed so far: docs/worker-notes/demand-e4e0ed0797204f78baabdad0205ccccb.md, tests/erf_inv.rs.
- 2026-12-01T09:34:07Z launcher: no commit for 60 s; 902 s elapsed. Files changed so far: docs/worker-notes/demand-e4e0ed0797204f78baabdad0205ccccb.md, tests/erf_inv.rs.
- 2026-12-01T09:35:07Z launcher: no commit for 60 s; 962 s elapsed. Files changed so far: docs/worker-notes/demand-e4e0ed0797204f78baabdad0205ccccb.md, tests/erf_inv.rs.
- 2026-12-01T09:36:08Z launcher: no commit for 60 s; 1023 s elapsed. Files changed so far: docs/worker-notes/demand-e4e0ed0797204f78baabdad0205ccccb.md, tests/erf_inv.rs.
