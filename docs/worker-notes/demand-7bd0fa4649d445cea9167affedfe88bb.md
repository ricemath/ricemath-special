Implement the incomplete gamma inverses within the assigned module, test, and spec paths.
Read the module method and shared numerical helpers before implementation.
Start with failing replay tests, then verify route P properties and the project gate.
Keep fixtures and shared implementation files unchanged.
Replay and route P tests written; checking the required missing-function failure before implementation.
All fixture replays pass. Round-trip grid contains roots below f64 range; test those with forward bounds at the smallest subnormal, and retain the stated bound for representable roots.
Focused tests exposed final logarithmic-step rounding at a=300; refining the returned root while preserving fixtures and forward code.
