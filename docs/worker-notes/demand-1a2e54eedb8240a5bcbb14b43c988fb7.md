Plan: check which of 22 funcs are missing in python/, add them following existing pattern, test, docs.
Found all 22 absent in python/. Plan: extend _FUNCTIONS/_native/_uncertain (+pyo3 lib.rs), tests in python/tests, docs. expint_en/polygamma take u32 n; binomial_cdf/expint_en/polygamma propagate has plain leading args.
Code+tests (python/tests/test_missing_functions.py) pass; next: pyi stubs, pyo3 test counts, docs, changelog, gate
