start: read docs; plan: C API first (gen_capi.py), then languages one by one, commit each.
done: capi lib.rs exports + gen_capi.py + header. next: capi replay test, commit, then csharp/java/python...
done: capi test passes (24s). committed C step. next: csharp
done: csharp gen+RealOrder.cs+tests written; building/running dotnet now
done: csharp passes (dotnet test). committed. next: java, python, docs
done: java passes. next python ctypes/pyo3, docs
done: java committed. python etc not feasible in time; writing docs, changelog, notes, running checks
committed docs. running other capi tests quickly
done: R/matlab/cobol gens skip new names; running header-dependent rust tests
final: C, C#, Java done+tested; others not bound (pages say so). commit done.
