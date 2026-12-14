Review the existing C release changes and the repository rules.
Reduce the workflow and its regression tests to meet the 400-line budget.
Preserve release safety checks and the documented archive contract.
Run focused Rust tests and the declared project gate without network access.
Replaced the embedded archive simulator with Rust contract checks; all three focused tests pass, including unsafe-condition and missing-pin mutations.
