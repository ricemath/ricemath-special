Found prior lineage fx15 (same task, contains base); fast-forwarded to it. Next: verify gate-lint issue, check missing languages (fortran, cobol, xll, zeros).
merged fx15 into branch; checking coverage gaps
fortran/cobol/xll have no Bessel at all and no generator; adding fortran wrappers by hand next
wrote fortran wrappers + test/bessel_real.f90; next: build capi lib & run fpm test
fortran done and committed (fpm test bessel_real ok). next: cobol README+test, xll, docs
cobol test done+gate step; next xll, then docs (fortran/cobol/xll pages, functions.md note, expansion note, changelog)
xll udfs added (bessel nu x6 + zero shape x3); building with mingw + wine harness
