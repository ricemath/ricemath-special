Implement the WASM gate proof using the existing fixture tables and native core calls.
Read the plan and wrapper contracts before adding the three scoped verification files.
Exercise missing-type and WASM-only result failures, restore correct sources, and run the project gate.
Record timings and any environment limitations here; the launcher handles commits.
Read the plan, provenance, ABI, wrapper and gate; Node and wasm32 target are installed. Added Node checks first; replay fails before the module artifact exists, as expected. Next add independent native fixture output and the gate step.
Added the native example with an independent module-path dispatcher, exact success/error comparisons and named-column fixture parsing. Added only the requested gate step; checking Rust lint before the first full replay.
Initial WASM step: 9.896 seconds, exit 0; next exercise deliberate type and WASM result mutations.
Rust formatting and clippy pass with no lint exceptions. The first complete WASM step is building; the documentation now describes the stream, counts and proof boundaries.
Deliberate failure: removing gamma from Functions makes check-types exit 1 and identify missing gamma in Functions members (f64); restored the declaration.
Deliberate failure: mapping erfc to erf only on wasm32 makes replay exit 1 with 119 differences and erfc fixture ids (first 20 printed); restored the dispatcher.
Exercised both missing-tool branches with shell function shims: each emitted its exact SKIPPED line and ended GATE GREEN. Restored WASM step passed in 3.108 seconds; next run the full project gate.
Both requested mutation checks passed and protected sources are restored. Full gate is running; restored step took 3.108 seconds including its rebuild (initial build 9.896 seconds). No fixture or dependency change and no lint expectation was needed.
Full gate passed fixture integrity, specs, formatting, workspace clippy, lint checks and workspace tests; now running no_std tests and remaining builds. Scope comparison shows only the requested files plus this mandated worker note (under 400 added lines).
Final: tools/gate.sh exited 0 with last line GATE GREEN; types check reported 3 exports, 5 declarations and 27 members, replay reported 7196 equal-bit rows and 15 wrapper checks. Both deliberate failures and both skip branches were verified. Work is complete; launcher owns the commit, including the mutation results and timings recorded above.
