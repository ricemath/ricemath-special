KEY_TAIL: SVERIF-FIX-R3-1-ADJACENT-SWEEPS-F3
TITLE: Special SVERIF fix R3 1: widen the adjacent sweeps for F3
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md (no ignored test is open; the proof is a wider sweep). Add more adjacent-representable points for D3.4 to D3.20, D4.6 (negative erfcx), D4.7 (high-precision derivative) and the D5.5 per-symbol C replay. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh points file, when it is read, then each partial row of D3 and D4 has more adjacent-value rows than before, absent from tests/fixtures/.
2. Given `cargo test --offline --test sverif`, when it runs, then every test that is not ignored passes.
3. Given `tools/gate.sh`, when it runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-2-DOCS-F5-F6-F7
TITLE: Special SVERIF fix R3 2: close the documentation findings F5, F6, F7
SIZE: m
DEPENDS_ON: none
TEXT: Findings F5, F6 and F7 of docs/sverif/report.md: missing units, f32 rules and citations in item docs, missing examples for Float, VERSION and error items, and README.md or PLAN.md scope drift. No ignored test turns on. Files it may change: README.md, src/ documentation comments only, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the public items, when their docs are read, then each states units and the f32 computation rule.
2. Given README.md, when it is read, then it lists beta_inc_c and the NoValue case of ln_erfc(+infinity).
3. Given `tools/gate.sh`, when it runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-3-REPLAY-LIMITS-F8
TITLE: Special SVERIF fix R3 3: prove the replay tolerances for F8
SIZE: m
DEPENDS_ON: none
TEXT: Finding F8 of docs/sverif/report.md: the replay tolerances are not proved non-vacuous per assertion. No ignored test turns on. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each replay helper, when a subtle factor mutation is applied, then the replay rejects it in both types.
2. Given `cargo test --offline --test sverif`, when it runs, then every test that is not ignored passes.
3. Given `tools/gate.sh`, when it runs, then it exits 0 and its last line is GATE GREEN.
