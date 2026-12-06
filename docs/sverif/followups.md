KEY_TAIL: SVERIF-FIX-1-CHECK-REMAINING-STATEMENTS
TITLE: Special SVERIF fix 1: check the statements of dod.md that report F1 skipped, with fresh points and tests
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md. Extend tools/sverif/fresh_points.py and tests/sverif.rs with fresh points and tests for the 23 functions of D1.5 to D1.8 (D2.10 to D2.18), the edge and error statements of D3 and D4, and the replay coverage of the present bindings (D5). Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh points file, when it is read, then each of the 23 later functions has 3 to 6 rows absent from tests/fixtures/.
2. Given `cargo test --offline --test sverif`, when it runs, then every test that is not ignored passes and each ignored test names a finding.
3. Given docs/sverif/report.md, when it is read, then no statement of D2, D3 and D4 is SKIPPED without a missing tool as reason.
4. Given `tools/gate.sh`, when it runs, then it exits 0 and its last line is GATE GREEN.
