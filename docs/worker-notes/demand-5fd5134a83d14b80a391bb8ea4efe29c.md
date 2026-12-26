start: study BULK-4 stats in capi/python, then add to r/ matlab/ csharp/
- 2026-12-26T20:12:04Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-5fd5134a83d14b80a391bb8ea4efe29c.md.
R patched (generated files patched by script; gen_r.py is stale vs generated so cannot rerun). next: run R build+test
R done+tested (44 pass). next MATLAB
matlab: mex_core.c + gen_mex.py edited, regenerated; next build mex + tests
matlab done 7/7. next: mh lint, then csharp
csharp done+passing. next dotnet format, rust tests in tests/, run them
rust tests in tests/bulk_statistics_languages.rs pass; final
