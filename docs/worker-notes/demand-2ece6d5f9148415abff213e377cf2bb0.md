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
Full Perl suite exposed an old fixed export-count assertion (242 versus 274 after the retained additions). I will make it account for the new public functions. Syntax and formatting checks are running.
Part-2 replay passes all 295 assertions in 1 second; Rust source/parity tests pass 13/13, and coverage/page checks pass. Checking full Perl suite and exact gap differences next.
The full suite also requires the user guide to name all new exports. I will add those signatures to docs/perl.md and update the exact export counts, then rerun the complete Perl checks.
Updated both exact export-count assertions to 274, documented every added export on the Perl guide, and formatted Special.pm. The complete Perl suite is rerunning.
Final verification: full Perl suite passes 14,577 assertions; focused Rust checks pass, coverage/pages checks pass, and all 30 assigned names are absent from the Perl gaps. Full gate remains with the factory as required.
Work complete: coverage conflict resolved; paired Fresnel corrected; registry exports, runtime replays and source checks added; no core/C-header changes. Full gate is deferred to factory validation; optional R regeneration has an existing i1 shape failure, with no R files changed.
Corrected the final perltidy alignment in the replay test; the complete syntax, POD, formatting and lint sweep is rerunning.
Clippy with warnings as errors passes for perl_measured; its three tests also pass with the language folder absent, confirming the distributed-crate skip path.
Final checks finished: Perl syntax, POD, perltidy and perlcritic pass; the formatted replay test passes all 295 assertions. Full Perl suite previously passed 14,577 assertions. Coverage/pages and Rust checks pass; ready for factory gate.
