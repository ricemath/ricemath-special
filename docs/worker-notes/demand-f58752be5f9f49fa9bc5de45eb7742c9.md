# Worker notes: SPECIAL-MUTANTS-9 (second run)
Prior run left tests/mutants_9_erf_incomplete_gamma.rs and the doc: 1 killed, 6 equivalent, 2 not caught.
Plan: try to kill erf.rs:56 and incomplete_gamma.rs:221 (step count via test module or f64 bits), else
document them precisely; then rerun cargo mutants on the files and tools/gate.sh.
- f64 scan: erf:56 no bit change in 20000 pts; ig:221 one 1-ulp change; now f32 dense scan vs f64 rounded
- killed ig:221 with gamma_small_a_series_f32_bits (verified fails on mutant); erf:56 documented equivalent; now cargo mutants rerun
- 2026-12-08T04:25:37Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:26:37Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:27:38Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:28:38Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:29:39Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:30:39Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:31:39Z launcher: no commit for 60 s; 573 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- rustfmt fix; tools/gate.sh GATE GREEN; cargo mutants rerun started
- cargo mutants rerun finished, see final message
- 2026-12-08T04:35:04Z launcher: no commit for 60 s; 778 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:36:06Z launcher: no commit for 61 s; 840 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:37:07Z launcher: no commit for 60 s; 901 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:38:08Z launcher: no commit for 60 s; 961 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:39:10Z launcher: no commit for 61 s; 1023 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:40:10Z launcher: no commit for 60 s; 1084 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:41:11Z launcher: no commit for 60 s; 1144 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:42:11Z launcher: no commit for 60 s; 1205 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:43:12Z launcher: no commit for 60 s; 1265 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:44:12Z launcher: no commit for 60 s; 1325 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:45:13Z launcher: no commit for 60 s; 1386 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:46:13Z launcher: no commit for 60 s; 1446 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:47:13Z launcher: no commit for 60 s; 1507 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:48:15Z launcher: no commit for 61 s; 1568 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:49:15Z launcher: no commit for 60 s; 1628 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:50:15Z launcher: no commit for 60 s; 1689 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:51:16Z launcher: no commit for 60 s; 1749 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:52:16Z launcher: no commit for 60 s; 1810 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
- 2026-12-08T04:53:17Z launcher: no commit for 60 s; 1870 s elapsed. Files changed so far: docs/mutants/9-erf-incomplete-gamma.md, docs/worker-notes/demand-f58752be5f9f49fa9bc5de45eb7742c9.md, tests/mutants_9_erf_incomplete_gamma.rs.
