Found prior lineage fx15 (same task, contains base); fast-forwarded to it. Next: verify gate-lint issue, check missing languages (fortran, cobol, xll, zeros).
merged fx15 into branch; checking coverage gaps
fortran/cobol/xll have no Bessel at all and no generator; adding fortran wrappers by hand next
wrote fortran wrappers + test/bessel_real.f90; next: build capi lib & run fpm test
fortran done and committed (fpm test bessel_real ok). next: cobol README+test, xll, docs
cobol test done+gate step; next xll, then docs (fortran/cobol/xll pages, functions.md note, expansion note, changelog)
xll udfs added (bessel nu x6 + zero shape x3); building with mingw + wine harness
- 2026-12-26T09:42:54Z launcher: no commit for 65 s; 497 s elapsed. Files changed so far: CHANGELOG.md, capi/include/ricemath_special.h, capi/src/lib.rs, capi/tests/bessel_real_zeros.rs, cobol/tests/bessel_real.cob, csharp/README.md, csharp/src/Native.g.cs, csharp/src/SpecialFunctions.g.cs, csharp/tests/Program.cs, csharp/tools/gen_csharp.py, docs/excel.md, docs/expansion/bessel-real-order-rs.md.
xll done (wine harness 0 failures). next: docs fortran/cobol READMEs, expansion note, CHANGELOG, check_pages/user_text, check_lints
