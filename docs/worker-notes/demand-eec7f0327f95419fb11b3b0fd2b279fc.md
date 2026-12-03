Implement Perl part 3 using the existing FFI table and error records.
Read the repository plan, provenance, C exports, and earlier Perl tests before edits.
Write failing coverage first, then add the 21 functions and their f32 twins with POD.
Check missing C exports against the row exception and run the focused tests and project gate.
Found 13 missing C functions; the explicit exact-fix exception permits appended exports, generator/header/docs and C smoke checks. Integer orders require typed ABI handling.
- 2026-12-03T10:48:50Z launcher: no commit for 61 s; 216 s elapsed. Files changed so far: docs/worker-notes/demand-eec7f0327f95419fb11b3b0fd2b279fc.md, perl/t/03-part3.t.
Wrote failing export-count coverage first. Direct rustc could not resolve cached libm, so switched core-bit capture to a temporary cargo example. Added table entries, typed integer exports, generated-header support and C smoke checks.
Reference capture needed crate documentation on the temporary example; corrected it. Formatting tools need the same PERL5LIB as the gate. Focused Perl tests are running after the release C build.
Focused Perl tests passed: 726 assertions across parts 2 and 3 in under one second wall-clock as reported by prove. Direct Rust bits now cover all 21 functions twice in both precisions. Full gate started.
C smoke passed 128 checks. First gate stopped on new Python generator formatting diagnostics; correcting those without changing the lint baseline, then rerunning the gate.
