Continue the existing C number-forms implementation and resolve retained review failures.
Read repository scope and generator rules before changing code.
Reproduce the measured-form coverage failure, correct its cause, and run focused tests.
Run applicable formatting, lint and generator checks; leave full-gate execution to the factory as instructed.
Located the retained failure: measured coverage mistakes generated ratio/i64 input wrappers for plain functions; plain_bad.c diagnostics are intentional negative compilation coverage. Initial mw-test file/command forms failed; retrying cargo-test options directly.
