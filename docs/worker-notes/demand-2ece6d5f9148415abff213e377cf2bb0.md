I will resolve the retained coverage-table merge conflict while keeping both languages' coverage intent.
I will reproduce and repair the Perl measured-export regression without changing the core or C header.
I will run the focused Perl tests, coverage checks, and relevant generated-page checks; the factory runs the full gate.
Reproduced the missing fresnel_f propagation-symbol failure; resolved coverage rows and updated the source contract plus runtime rejection regression tests.
Coverage and page checks pass after conflict resolution. The focused Rust test is rerunning; I am checking runtime replay coverage for the retained part-2 implementation.
The focused Rust tests now pass (13 tests via mw-test --full). Native C build is in progress for Perl replay and rejection checks.
Added measured replay for log integral and Fresnel C/S, registry round trips, zeta helpers and paired Fresnel checks using existing generated data.
Registry queries now have public wrappers, input checks and documentation. Split Fresnel replay into its own subroutine to preserve the existing complexity limit without exceptions.
Replay exposed the paired Fresnel output ordering. All requested generator checks pass except the additional R generator invocation, which cannot handle an existing integer-only header signature; R generation is not a gate step.
Fixed the paired Fresnel call to map the C ABI S,C outputs into the documented Perl C,S result; runtime registry and zeta replay passed before that remaining fix.
