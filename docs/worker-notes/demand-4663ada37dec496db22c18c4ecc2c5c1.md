Will clear the listed Python and C lint findings while preserving behavior and arithmetic order.
Will inspect the repository plan, provenance, lint configuration, and focused replay checks.
Will shrink only the relevant lint baselines and run focused checks followed by tools/gate.sh.
Reproduced 31 Ruff diagnostics and standalone C compile errors; split checker validation and removed its baseline pairs.
Checker now has no Ruff findings; standalone C parser passes v1 gcc with -fanalyzer and edge-case checks. Running checker mutation coverage next.
