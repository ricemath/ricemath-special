start: investigate 'airy-bessel failed: every name has replayed rows' (missing bessel_*_nu names). Read AGENTS.md, find check.
found: header has 12 bessel names (nu, ik_nu, j_zero,y_zero,j_prime_zero,j_zeros) absent in wasm/js/special.js + wasm/src/lib.rs. Plan: add to wasm registry+js+d.ts, extend airy-bessel.mjs replay
