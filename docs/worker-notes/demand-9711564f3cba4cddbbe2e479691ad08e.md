Trace the reported Ada uncertainty coverage failures for the new real-order Bessel C bindings.
Reproduce the failing Rust tests before changing coverage declarations.
Keep the C ABI and existing Ada API intact; run focused gate steps only.
Full gate is deferred to the factory under the session time limit.
Reproduced all three coverage failures: six Bessel measured declarations are absent from Ada.
The new C forms hold order exact and measure x; inspect the existing Ada C bridge before adding matching wrappers.
Added six working Ada measured wrappers and C _u imports; the original coverage tests now pass (3/3).
These measured-only C exports provide no gradient; Ada returns Count=0 and documents that contract. Next: runtime regression tests and Ada gate checks.
Ada library builds cleanly after wrapping an overlong comment; C release library builds successfully.
Runtime tests now cover all six forms at Float and Long_Float, numerical slopes, exact inputs, invalid inputs, and derivative boundaries.
AUnit project is not on the default search path; locate the installed project and run the existing harness.
Ada format check and gnatcheck passed; SPARK proof is running. C header generator checks passed.
The installed AUnit project is under /usr/share/gpr; retry the harness with that explicit project search path.
Ada lint and SPARK proof passed (all 30 checks); C Bessel integration suite passed (8 tests).
Companion Go and XLL coverage checks fail on the same six new C names; these are additional binding gaps beyond the reported Ada failure.
AUnit initially exceeded the default stack; rerunning with an unlimited stack. Removed unrelated test formatting changes.
Restored exact test sources via /usr/bin/git: the launcher git shim truncates captured show output, so it cannot restore files safely.
Only the intended Bessel test additions remain; rerunning the harness under the debugger to locate its runtime storage error.
Runtime diagnosis found the new C records must use Ada C_Pass_By_Copy; corrected that ABI declaration.
Rebuilding the harness and repeating runtime tests after the ABI fix.
Finished the reported Ada repair: original coverage tests 3/3, C Bessel integration 8/8, Ada runtime 25/25. Go coverage (2 failures) and XLL coverage (3 failures) remain separate binding gaps; no coverage exemptions were added.
Ada AUnit runtime suite passed: 25 tests, zero failed assertions, zero unexpected errors, including all six new forms for both Float types.
Final checks repeat format, warnings-as-errors build, lint and proof after C_Pass_By_Copy correction; full gate remains reserved for the factory.
