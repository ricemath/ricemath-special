start: investigate 'airy-bessel failed: every name has replayed rows' (missing bessel_*_nu names). Read AGENTS.md, find check.
found: header has 12 bessel names (nu, ik_nu, j_zero,y_zero,j_prime_zero,j_zeros) absent in wasm/js/special.js + wasm/src/lib.rs. Plan: add to wasm registry+js+d.ts, extend airy-bessel.mjs replay
added wasm/src/real_order.rs (base 500, 12 fns) + lib.rs wiring; next js/d.ts/test replay, then cargo test -p ricemath-special-wasm
js/d.ts/test replay written; building wasm + running node tests
wasm done+committed (airy-bessel passes, 52 names). checking excel/tests/airy-bessel.test.ts for same header coverage
excel test has same header coverage need: adding 12 custom fns to excel/src/airy_bessel.ts, register.ts, functions.json, docs/excel.md, docs.test count, excel test replay
excel fns+docs committed; now excel test replay + run excel tests/lint
excel tests/lint pass; checking other bindings for header coverage
final: wasm+excel done and verified (node airy-bessel, check-types, excel tests, eslint, prettier, tsc, cargo test wasm, clippy). Other bindings (matlab/java/go/r) not checked.
