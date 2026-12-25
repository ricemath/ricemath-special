start: fix test_no_unsafe_and_no_numpy_crate failing on python/pyo3/src/bulk.rs
replaced unsafe call in pyo3 bulk.rs with safe copy+bulk::call_batch; clippy clean
