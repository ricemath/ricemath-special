KEY_TAIL: SVERIF-FIX-R4-1-ITEM-DOCS-F5-F6
TITLE: Special SVERIF fix R4 1: item docs state units, f32 rule and examples (F5, F6)
SIZE: m
DEPENDS_ON: none
TEXT: Findings F5 and F6 of docs/sverif/report.md: the public item docs in src/ state no f32 computation rule, not all state units or link their spec citation, and VERSION and the Float operations have no documented example. No ignored test turns on. Files it may change: src/ documentation comments only, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public numeric function in src/, when its doc comment is read, then it states the units (dimensionless) and that f32 computes in f32.
2. Given each public numeric function, when its doc comment is read, then it names its spec/<family>.yaml citation record.
3. Given `pub const VERSION` and the Float trait, when `cargo test --offline --doc` runs, then each has a passing example.
4. Given `cargo test --offline --test sverif`, when it runs, then a test that checks criteria 1 and 2 for every public function passes.

KEY_TAIL: SVERIF-FIX-R4-2-BINDING-DOCS-F7
TITLE: Special SVERIF fix R4 2: binding docs state the ln_erfc infinity case (F7)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F7 of docs/sverif/report.md: docs/c-api.md, docs/python.md, docs/wasm.md, docs/excel.md and docs/excel-xll.md say every input must be finite, but spec/erfi_normal.yaml lets ln_erfc(+infinity) give NoValue; PLAN.md cut 7 predates the zeta, higher polygamma and dilog specs. No ignored test turns on. Files it may change: docs/c-api.md, docs/python.md, docs/wasm.md, docs/excel.md, docs/excel-xll.md, docs/guide/compute-incomplete-gamma-and-inverses.md, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each binding document, when it is read, then its finite-input rule names the ln_erfc(+infinity) NoValue exception.
2. Given each binding document, when it is read, then its function list matches the functions that binding exports.
3. Given `cargo test --offline --test sverif`, when it runs, then a test that checks criteria 1 and 2 passes.
4. Given `tools/gate.sh`, when it runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-3-REPLAY-NONVACUITY-F8
TITLE: Special SVERIF fix R4 3: prove every replay suite rejects a subtle factor (F8)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F8 of docs/sverif/report.md: only eight inverse and tail functions have a subtle-factor mutation proof; the other replay suites and the support-type O/X/P mapping are not proved. No ignored test turns on. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each of the 44 functions, when its replay bound is applied to a value times (1 + 1e-6) in f64 and (1 + 1e-3) in f32, then the replay rejects it.
2. Given the report, when D7.2 to D7.4 are read, then each names the O/X/P route of each support type.
3. Given `cargo test --offline --test sverif`, when it runs, then every test that is not ignored passes in under 5 seconds each.
4. Given `tools/gate.sh`, when it runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-4-C-REPLAY-AND-SWEEPS-F3
TITLE: Special SVERIF fix R4 4: per-symbol C replay and full adjacent sweeps (F3)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md: the adjacent sweeps of D3.4 to D3.20, D4.6 and D4.7 are sampled, and D5.5 does not prove C replay for each of the 23 later symbols. No ignored test turns on. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each pole, root and switch value named in the specs of D3 and D4, when fresh_points.tsv is read, then it has the next 3 f32 values on each side, absent from tests/fixtures/.
2. Given the 44 C symbols, when the sverif test runs, then each symbol is checked against its fresh rows in both precisions.
3. Given `cargo test --offline --test sverif`, when it runs, then every test that is not ignored passes.
4. Given `tools/gate.sh`, when it runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-5-UPSTREAM-INVENTORY-F9
TITLE: Special SVERIF fix R4 5: classify the pinned upstream functions (F9)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F9 of docs/sverif/report.md (statement D1.14): the pinned mpmath 1.3.0 and scipy.special 1.16.3 packages import offline, but their public functions are not classified. No ignored test turns on. Files it may change: tools/sverif/upstream_inventory.py, tests/sverif/generated/upstream_inventory.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the pinned packages, when tools/sverif/upstream_inventory.py runs, then it writes one row per public callable with the class scoped, excluded (with a PLAN.md reason) or neither.
2. Given the inventory file, when the sverif test reads it, then every scoped row names an existing public function and every excluded row has a reason.
3. Given `cargo test --offline --test sverif`, when it runs, then every test that is not ignored passes.
4. Given `tools/gate.sh`, when it runs, then it exits 0 and its last line is GATE GREEN.
