Continue the C number forms implementation and resolve the language coverage merge conflict.
Read repository rules and inspect the retained review findings against current files.
Repair only task-scoped implementation, generated artifacts, documentation, and binding checks.
Run focused tests and lint checks; the factory will run the full gate after this session.
Reproduced duplicate Perl POD targets; resolved the coverage conflict by retaining both sets of rows. Added a uniqueness regression before regenerating the Perl documentation.
POD regeneration now removes existing stable entries first and podchecker reports no warnings. The merge added obsolete Python exception rows because Python forms already exist; removed those two rows. mw-test requires --full to avoid its Python collection option for Rust.
The Perl uniqueness test passes and lint standard v1 reports no findings. Added an idempotence test that runs the generator twice in a temporary repository copy; C examples, boundary cases and fixture replay are running through mw-test.
C focused tests passed: 173 generated form examples plus input edges, coverage, measured checks and fixture replay (4,057 f64 and 3,139 f32 rows). Workspace clippy passed. Corrected the new test to use synthetic page text, avoiding a joined-page lookup unsupported by this checkout.
All eight C/header generator checks pass. Perl POD tests pass (256 assertions), with syntax and warning checks clean; MATLAB coverage-test style and Excel test formatting pass. Workspace rustdoc with warnings denied also passed. Final formatting, clippy and lint regression checks are running; the full gate is reserved for the factory.
Final clippy found format_collect in the newly added idempotence test. Replaced iterator formatting with direct String appends; rerunning clippy and the Perl regression. Fixture manifest, all Python lint checks and joined-parts checks pass.
