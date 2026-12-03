Implement Perl part 3 using the existing FFI table and error records.
Read the repository plan, provenance, C exports, and earlier Perl tests before edits.
Write failing coverage first, then add the 21 functions and their f32 twins with POD.
Check missing C exports against the row exception and run the focused tests and project gate.
Found 13 missing C functions; the explicit exact-fix exception permits appended exports, generator/header/docs and C smoke checks. Integer orders require typed ABI handling.
