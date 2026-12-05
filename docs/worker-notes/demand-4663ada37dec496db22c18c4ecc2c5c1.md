Will clear the listed Python and C lint findings while preserving behavior and arithmetic order.
Will inspect the repository plan, provenance, lint configuration, and focused replay checks.
Will shrink only the relevant lint baselines and run focused checks followed by tools/gate.sh.
Reproduced 31 Ruff diagnostics and standalone C compile errors; split checker validation and removed its baseline pairs.
Checker now has no Ruff findings; standalone C parser passes v1 gcc with -fanalyzer and edge-case checks. Running checker mutation coverage next.
Removed all 12 checker Ruff baseline pairs. Focused parser and checker mutation tests pass; numeric baseline has no entries for either assigned file, so it stays unchanged.
Fixed Ruff CLI compatibility: include is a configuration override, not a check flag. Rechecking exact baseline pairs and Rust integration test.
Checker self-test now passes with 19 unchanged numeric exceptions; full project gate is running. Earlier focused Rust run caught the now-fixed unsupported Ruff flag.
Compared all embedded lint configuration constants with base: identical. Gate has passed fixture hashes, Clippy, lint checker/self-test, and reached language checks.
