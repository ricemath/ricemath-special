Read the plan and repository rules before changing the existing complement implementation.
Fix the generator typing findings and reduce the submitted change to the 400-line budget.
Preserve generated data and beta_inc behavior; validate focused Rust tests and the project gate.
Focused complement, incomplete-beta and inverse tests passed before edits; fixed dynamic precision assignment and explicit finfo precision, and reduced duplicate test coverage.
Removed redundant fixture replay already covered by incomplete_beta tests and consolidated input cases; lint, regeneration and gate checks are running.
Pyright, Ruff and Vulture pass; regeneration is byte-identical. First gate exposed unused shared helpers after removing replay; retained both precision replays in route_p and reran the gate.
Final checks: Pyright/Ruff/Vulture clean, generated data unchanged, full gate GATE GREEN; reduced original 418-line submission by 26 lines, keeping it below 400 including these notes.
