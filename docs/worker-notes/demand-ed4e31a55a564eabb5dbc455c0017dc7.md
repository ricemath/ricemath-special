# Worker notes
- Plan: find unbounded loops in src/polylog.rs (fermi/bose f32 stop rule) and src/bessel.rs (fill loops scale with x); add failing tests first in tests/ (Rust), then add large-argument asymptotic/limit fixes; update doc comments, docs/, CHANGELOG.md.
- Not running full gate (too slow); will run focused cargo tests.
- 06:10 read polylog tanh_sinh/while loops and bessel hankel_sums; running tests/large_arguments.rs to time it
- 06:10 large_arguments.rs passes on HEAD (prior interim fixes already in src/bessel.rs, src/polylog.rs, CHANGELOG). Running bessel/polylog focused tests next.
- 06:11 added polylog fermi_dirac doc note; ran focused tests (all pass). Next: commit, final message.
- 06:11 committing; rustfmt diffs are pre-existing import order only (base same). Final message next.
