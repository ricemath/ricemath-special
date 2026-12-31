Continue the existing C number-forms implementation and resolve retained review failures.
Read repository scope and generator rules before changing code.
Reproduce the measured-form coverage failure, correct its cause, and run focused tests.
Run applicable formatting, lint and generator checks; leave full-gate execution to the factory as instructed.
Located the retained failure: measured coverage mistakes generated ratio/i64 input wrappers for plain functions; plain_bad.c diagnostics are intentional negative compilation coverage. Initial mw-test file/command forms failed; retrying cargo-test options directly.
Changed measured coverage to identify generated forms by rm_ratio/int64_t input types, preserving coverage of the existing gamma_ratio quotient. mw-test incorrectly appends pytest --collect-only to cargo; running equivalent focused cargo tests directly. Formatting, lint and generator checks are running.
Confirmed red/green: original coverage fails missing beta_ratio_u, corrected coverage passes. Workspace clippy -D warnings, rustfmt, lint standard/self-test and number-form generators pass. C replay and number-form suites running; R generator exposed an unsupported signature to diagnose before any unrelated change.
