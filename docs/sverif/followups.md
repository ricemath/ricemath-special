KEY_TAIL: SVERIF-FIX-R2-1-BINOMIAL-NAMES-N
TITLE: Special SVERIF fix R2 1: make binomial name n for a finite invalid n
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md. The ignored test binomial_invalid_n_names_n still fails: binomial(-1.0, 0.0) names k, not n. Turn the test on. Files it may change: src/gamma_ratio.rs, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given binomial(-1.0_f64, 0.0), when it runs, then it returns InvalidInput with name n.
2. Given tests/sverif.rs, when it runs, then binomial_invalid_n_names_n has no ignore and passes.
3. Given `tools/gate.sh`, when it runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-2-ADJACENT-SWEEPS
TITLE: Special SVERIF fix R2 2: add adjacent-representable sweeps for F3
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md. Add fresh adjacent-value points for the partial rows of D3.4 to D3.20 and D4.6, D4.7. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh points file, when it is read, then each partial row of D3 and D4 has adjacent-value rows absent from tests/fixtures/.
2. Given `cargo test --offline --test sverif`, when it runs, then every test that is not ignored passes.
3. Given `tools/gate.sh`, when it runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-3-CHECK-SKIPPED-D1-D5
TITLE: Special SVERIF fix R2 3: check the SKIPPED statements of D1 and D5
SIZE: m
DEPENDS_ON: none
TEXT: Statements D1.9 to D1.16 and D5.3 to D5.17 of docs/sverif/report.md are still SKIPPED. Check each with a test or a command. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/report.md, when it is read, then no D1 or D5 row is SKIPPED without a missing-tool reason.
2. Given `cargo test --offline --test sverif`, when it runs, then every test that is not ignored passes.
3. Given `tools/gate.sh`, when it runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-4-CHECK-SKIPPED-D6-D7
TITLE: Special SVERIF fix R2 4: check the SKIPPED statements of D6 and D7
SIZE: m
DEPENDS_ON: none
TEXT: Statements D6.1 to D6.5 and D7.1 to D7.7 of docs/sverif/report.md are still SKIPPED. Check each with a test or a command. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/report.md, when it is read, then no D6 or D7 row is SKIPPED without a missing-tool reason.
2. Given `cargo test --offline --test sverif`, when it runs, then every test that is not ignored passes.
3. Given `tools/gate.sh`, when it runs, then it exits 0 and its last line is GATE GREEN.
