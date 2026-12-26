Resolve 9 merge conflicts keeping both sides, commit merge, then merge base 68cdf26; run focused checks.
merged parent e4e4222, resolved 9 conflicts (theirs for docs/generated, keep regenerated); next merge base
merges done; now verifying C header coverage test exists
- 2026-12-26T16:53:10Z launcher: no commit for 79 s; 180 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, AGENTS.md, CHANGELOG.md, Cargo.lock, Cargo.toml, README.md, ada/ricemath_special-distributions.adb, ada/ricemath_special-distributions.ads, ada/tests/distributions_tests.adb, ada/tests/distributions_tests.ads, ada/tests/test_runner.adb.
fixed duplicate case C2 in r/src/ricemath.c (merge artefact); rerunning R step
- 2026-12-26T16:55:15Z launcher: no commit for 61 s; 306 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, AGENTS.md, CHANGELOG.md, Cargo.lock, Cargo.toml, README.md, ada/ricemath_special-distributions.adb, ada/ricemath_special-distributions.ads, ada/tests/distributions_tests.adb, ada/tests/distributions_tests.ads, ada/tests/test_runner.adb.
R, Java, C# focused tests pass after merges; ada fmt ok; check_capi_uncertain ok. Done.
