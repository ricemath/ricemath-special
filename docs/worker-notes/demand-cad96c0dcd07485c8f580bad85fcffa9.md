Plan: fix Go lint sites (errcheck in tests, gocritic unnamedResult, govet shadow) by reading listed lines, then wrap long Python lines in generators without changing output.
Baselines in tools/lint do not list these files at base (tsc clean, ruff-baseline empty), so no baseline edits expected.
- Start: reading go sites.
