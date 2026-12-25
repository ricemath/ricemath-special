Start: review failed on gate output showing diffs in a rustfmt-like form (one! macro lines, capi test). Plan: run cargo fmt check / gate, fix formatting.
fixed clippy+fmt in capi/tests/lambert_voigt.rs; running gate
- 2026-12-25T03:28:44Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md.
- 2026-12-25T03:29:45Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md.
- 2026-12-25T03:30:45Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md.
- 2026-12-25T03:31:46Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md.
- 2026-12-25T03:32:46Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md.
- 2026-12-25T03:33:47Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md.
- 2026-12-25T03:34:48Z launcher: no commit for 60 s; 544 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md.
- 2026-12-25T03:35:49Z launcher: no commit for 60 s; 605 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md.
- 2026-12-25T03:36:49Z launcher: no commit for 60 s; 666 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md.
gate now fails in R test: r/ lacks lambert/voigt exports; adding
- 2026-12-25T03:39:51Z launcher: no commit for 60 s; 847 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md, r/R/functions.R, r/man/ricemathspecial-functions.Rd, r/src/ricemath.c.
- 2026-12-25T03:40:51Z launcher: no commit for 60 s; 907 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md, r/R/functions.R, r/man/ricemathspecial-functions.Rd, r/src/ricemath.c.
- 2026-12-25T03:41:52Z launcher: no commit for 60 s; 968 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md, r/R/functions.R, r/man/ricemathspecial-functions.Rd, r/src/ricemath.c.
- 2026-12-25T03:42:52Z launcher: no commit for 60 s; 1029 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md, r/R/functions.R, r/man/ricemathspecial-functions.Rd, r/src/ricemath.c.
- 2026-12-25T03:43:53Z launcher: no commit for 60 s; 1089 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md, r/R/functions.R, r/man/ricemathspecial-functions.Rd, r/src/ricemath.c.
- 2026-12-25T03:44:54Z launcher: no commit for 60 s; 1150 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md, r/R/functions.R, r/man/ricemathspecial-functions.Rd, r/src/ricemath.c.
- 2026-12-25T03:45:54Z launcher: no commit for 60 s; 1211 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md, r/R/functions.R, r/man/ricemathspecial-functions.Rd, r/src/ricemath.c.
- 2026-12-25T03:46:54Z launcher: no commit for 60 s; 1271 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md, r/R/functions.R, r/man/ricemathspecial-functions.Rd, r/src/ricemath.c.
- 2026-12-25T03:47:55Z launcher: no commit for 60 s; 1332 s elapsed. Files changed so far: capi/tests/lambert_voigt.rs, docs/worker-notes/demand-aebac9d5f5c04794ac5b4912f68bc654.md, r/R/functions.R, r/man/ricemathspecial-functions.Rd, r/src/ricemath.c.
