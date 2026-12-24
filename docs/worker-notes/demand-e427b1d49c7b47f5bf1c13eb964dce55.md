# Worker notes: SPECIAL-UNCERTAIN-06-ADA-FORTRAN-COBOL-2 (Fortran)
- Plan: add types measured / measured_result and generic rm_<name> overloads (one per in-scope function, 18 as in the Ada pilot) in a new module file fortran/src/ricemath_special_uncertain.f90 that calls the C _propagate functions; the plain module stays unchanged.
- Note text function rm_note_text; correlation is an optional argument.
- Test program fortran/test/uncertain.f90 (fpm test), Rust test tests/fortran_uncertain.rs reading tests/data/uncertain_reference.tsv, user page docs/fortran.md.
- No pytest in this project: the BDD feature file is not written (project rule).
- Done: module extension (18 generics, note text, correlation), fortran/test/uncertain.f90, tests/fortran_uncertain.rs (3 tests pass), docs/fortran.md, CHANGELOG. Next: gate. No Fortran page link added to the Languages line (would touch every page).
