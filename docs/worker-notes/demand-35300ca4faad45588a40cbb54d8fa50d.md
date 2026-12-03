Will reduce the existing Perl/C binding change to the 400-line task budget.
Preserve the implemented functions, error behavior, and existing acceptance tests.
Inspect the merged changes, reduce repetition, then run focused checks and tools/gate.sh.
Inspected the merged implementation; reducing repeated subclass declarations, POD rows, and duplicate C smoke harness without removing checks.
All 274 Perl assertions and 102 C smoke checks pass; grouped generator module names and shared error class names reduce duplication further.
Gate rejected combined C smoke functions on cognitive complexity; restored separate functions and removed redundant internal POD text instead.
Reduced task implementation by 44 lines, from the reported 444 to 400; gate has passed Rust, C, WebAssembly, Python, Go, and Perl lint checks.
Finished: tools/gate.sh exits 0 with GATE GREEN; all 274 Perl assertions pass, and git diff --check is clean.
