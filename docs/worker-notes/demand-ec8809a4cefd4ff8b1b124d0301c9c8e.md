Will reduce the optional cgo implementation and tests to the requested 400-line budget.
Preserve wrapper coverage, fixture agreement, error isolation, and all four benchmarks.
Run focused Go checks and the project gate; leave changes for launcher commit.
Inspected existing wrappers and tests; replacing closure repetition with shared precision-aware C dispatch, preserving all entry points.
Shared dispatch passes cgo race tests; consolidating duplicate precision tables and reusing invalid-input checks for concurrency coverage.
- 2026-12-02T23:24:12Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/demand-ec8809a4cefd4ff8b1b124d0301c9c8e.md, go/cgo/doc.go, go/cgo/specialcgo.go, go/cgo/specialcgo_test.go.
All 42 entry points still pass race tests. Source now totals 396 lines; checking lint and the full gate next.
Gate passed Rust/C/wasm/Python checks but staticcheck could not write its cache; rerunning with writable cache paths.
Agreement passes: equal bits f64 3328/3738 and f32 2597/2789; all four benchmarks ran and documentation now records this run.
Finished: gate exits 0 with GATE GREEN; no functions or fixture coverage omitted, no git write performed.
