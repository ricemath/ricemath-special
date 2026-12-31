I will inspect the current documentation example checker and repository plan.
I will add worked examples with runnable Rust and Python blocks.
I will add a focused check for expected printed results and verify only relevant checks.
The index has no files, so I inspected the existing Rust example test directly.
That test executes Rust blocks and compares their printed text. I will extend its pattern.
The page and README link are in place. Rust tests now bind each page block to executed code and expected output.
Next I will format and run the focused documentation test and page checks.
The first focused run caught a one-digit mismatch in the gamma tail. I corrected the page from executed Rust output.
Python blocks now run through the package during the documentation test; I will build its local C library first.
The C library build, all 11 documentation tests, clippy, and both page checks pass.
I corrected the normal score description to match the erf input. Final review confirms three Rust and Python outputs are checked.
Final: examples and README link are complete; focused verification passes. The full gate remains for the factory.
