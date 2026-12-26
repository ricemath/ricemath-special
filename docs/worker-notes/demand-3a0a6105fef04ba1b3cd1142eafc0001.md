# demand-3a0a6105fef04ba1b3cd1142eafc0001 notes
- Plan: replace on: [push, pull_request] in .github/workflows/ci.yml with branch-filtered trigger + concurrency.
- Then update any test/tool that reads old line; add one CHANGELOG line under Unreleased.
- Run only focused checks (no full gate).
- Edited ci.yml, gate-prerequisites.mjs test regex (line 255), CHANGELOG. Next: run node --test on that file.
- node test 82/82 pass. Committing.
