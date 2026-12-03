Will reduce the existing Perl/C binding change to the 400-line task budget.
Preserve the implemented functions, error behavior, and existing acceptance tests.
Inspect the merged changes, reduce repetition, then run focused checks and tools/gate.sh.
Inspected the merged implementation; reducing repeated subclass declarations, POD rows, and duplicate C smoke harness without removing checks.
All 274 Perl assertions and 102 C smoke checks pass; grouped generator module names and shared error class names reduce duplication further.
Gate rejected combined C smoke functions on cognitive complexity; restored separate functions and removed redundant internal POD text instead.
