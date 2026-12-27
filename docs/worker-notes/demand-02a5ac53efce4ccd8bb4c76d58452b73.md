Inspect the reported XLL coverage failures and the branch merge conflict.
Keep the Bessel C binding behavior and both changelog intents.
Change only the coverage integration required by this repair.
Run focused tests and applicable gate steps; the full gate is reserved for the factory.
Reproduced both XLL coverage failures: twelve new Bessel declarations lack worksheet registrations. Resolved CHANGELOG.md by keeping both release notes; next extend existing scalar and array wrappers.
Both Rust XLL coverage suites now pass (six tests). Added scalar zeros, paired arrays and measured real-order wrappers; extending the C harness to verify values, shapes and invalid counts before cross-build and lint.
