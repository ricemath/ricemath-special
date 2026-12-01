Implement the incomplete gamma inverses within the assigned module, test, and spec paths.
Read the module method and shared numerical helpers before implementation.
Start with failing replay tests, then verify route P properties and the project gate.
Keep fixtures and shared implementation files unchanged.
Replay and route P tests written; checking the required missing-function failure before implementation.
All fixture replays pass. Round-trip grid contains roots below f64 range; test those with forward bounds at the smallest subnormal, and retain the stated bound for representable roots.
Focused tests exposed final logarithmic-step rounding at a=300; refining the returned root while preserving fixtures and forward code.
Gate passed fixture integrity, specs, formatting and clippy; stopped at the a=300,p=1e-50 round trip (329.5 eps, bound 256). All 483 inverse fixture rows including 92 error rows pass.
Diagnostic enumeration of 2049 neighboring floats found best forward residual 326.5 eps; fixing the protected forward module requires owner direction. Removed temporary diagnostic; NEEDS_OWNER.json records two authorized resolution options.
Stopped for owner scope/criterion decision. no_std replay, endpoint and identity tests pass (6 tests); all 20 doctests pass. Full gate remains blocked only by the recorded round-trip criterion; protected paths and fixtures were not edited.
