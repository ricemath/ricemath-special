Implement the WASM gate proof using the existing fixture tables and native core calls.
Read the plan and wrapper contracts before adding the three scoped verification files.
Exercise missing-type and WASM-only result failures, restore correct sources, and run the project gate.
Record timings and any environment limitations here; the launcher handles commits.
Read the plan, provenance, ABI, wrapper and gate; Node and wasm32 target are installed. Added Node checks first; replay fails before the module artifact exists, as expected. Next add independent native fixture output and the gate step.
Added the native example with an independent module-path dispatcher, exact success/error comparisons and named-column fixture parsing. Added only the requested gate step; checking Rust lint before the first full replay.
Initial WASM step: 9.896 seconds, exit 0; next exercise deliberate type and WASM result mutations.
Rust formatting and clippy pass with no lint exceptions. The first complete WASM step is building; the documentation now describes the stream, counts and proof boundaries.
