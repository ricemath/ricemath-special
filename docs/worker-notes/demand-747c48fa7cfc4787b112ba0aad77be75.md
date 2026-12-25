Start: read AGENTS.md, src/bulk.rs, capi/, python/; add C bulk call + python call_batch/call_array + Rust tests.
wrote capi/src/bulk.rs + header; next build, python, tests
pyo3 bulk.rs written; next build it, then python/_bulk.py
python _bulk.py works w/ ctypes; next python/tests/test_bulk.py, pyo3 form check, rust test wrapper, docs
done: C, pyo3, python, docs, header gen; capi tests + python/tests/test_bulk.py pass (both forms)
