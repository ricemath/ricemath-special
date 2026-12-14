Review the existing C release changes and the repository rules.
Reduce the workflow and its regression tests to meet the 400-line budget.
Preserve release safety checks and the documented archive contract.
Run focused Rust tests and the declared project gate without network access.
Replaced the embedded archive simulator with Rust contract checks; all three focused tests pass, including unsafe-condition and missing-pin mutations.
The gate caught expect_used in the smaller test; compile-time repository text now avoids that I/O helper, and focused tests plus Clippy pass.
The final Rust check is 111 lines, reducing the task from 553 to 385 lines before notes; the full gate has passed workflow checks, formatting, and Clippy.
The gate passed workspace and no_std Rust tests, WebAssembly checks, and Python package tests; remaining binding checks continue without network access.
The gate stopped at a read-only staticcheck cache; rerun with XDG_CACHE_HOME and TMPDIR under target/ to keep runtime writes inside the checkout.
The rerun passed Rust, WebAssembly, and Python checks again; cache and temporary paths now point inside the checkout.
Finished: 386 task lines plus 11 note lines meet the 400-line budget; focused tests and Clippy pass, but the full gate stops at the standalone-Go git-archive extraction check.
