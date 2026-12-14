Plan: the full row is about 3200 lines of libm Rust; it does not fit one run. Stop at a boundary.
Step 1: Ada f64 ports of exp, log, expm1, log1p (child package Ricemath_Special.Libm).
Step 2: fixture reader + replay helper in ada/tests; row counts, line-number errors.
Step 3: bit test against a table that a Rust test writes from the libm crate (no hand-typed values).
Left for a continuation task: sin, cos, pow, and all f32 ports.
Done: libm f64 exp/log/expm1/log1p, reader, replay, tests pass. Left: sin, cos, pow, f32 ports (continuation).
