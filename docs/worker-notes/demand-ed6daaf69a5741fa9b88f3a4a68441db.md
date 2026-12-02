I will complete the WebAssembly user document and add the executable Node example.
I will add the gate comparison and the narrowly specified README, changelog, plan and heading updates.
I will run the example, prove a changed expected value fails, restore it, and run the project gate.
The launcher handles commits; validation results and added gate timing will be recorded here.
Read repository rules and the existing wrapper and gate; Node 22 and the wasm target are installed. Started with the README heading assertion before implementing the new section.
The README heading test failed as expected and the new example invocation failed before implementation. Added the example, gate comparison, requested sections and exact index/changelog/plan additions; building the module to capture its output.
All 11 doc_examples tests passed. Copied expected text from the real Node run. Added gate step measured 0.203 seconds. Changing the first expected result by 1 made the step exit 1 with a diff; restored the document and the step passed. Include timing and mismatch proof in the launcher commit message.
Exercised both skip branches of the actual added gate section with shell function substitutes: missing Node and missing target each print the required SKIPPED line and end GATE GREEN. Full gate is running.
Reviewed the full change against the original checkout: only the requested paths plus this required worker note changed; existing gate steps are untouched. The gate has passed fixture/spec/doc checks, formatting, clippy and language lint stages and is running cargo tests.
Workspace Rust tests and validation-report comparison passed. The full gate has reached the no_std host tests; no change is needed from validation so far.
The no_std host tests, doctests, warning-free documentation build and microcontroller core build passed. The gate is proceeding through the C library and WebAssembly checks.
Complete: nice -n 10 tools/gate.sh exited 0 with final line GATE GREEN; Node replay covered 7196 fixture rows with equal bits and the document example matched. Added step timing: 0.203 seconds; intentional expected-number mutation exited 1 with diff, then was restored and passed. Both skip branches and all 11 focused doc tests passed. The launcher owns the commit and should include the timing and mutation proof in its message.
