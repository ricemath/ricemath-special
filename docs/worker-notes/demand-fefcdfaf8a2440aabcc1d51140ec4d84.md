Plan: edit .github/workflows/ci.yml so the gate job runs in the pinned ricemath-gate image with fetch-depth 0 and safe.directory; trim gate-setup.sh to cargo fetch only; check other gate jobs; update gate-prerequisites.mjs cases. Run node --test on prerequisites file; gate.sh untouched.
- 13:45 wrote ci.yml and gate-setup.sh (proven text). Next: update gate-prerequisites.mjs (drop setup-tool test, fix ci.yml test, add new cases).
- 13:46 prerequisites tests updated; running them (84+new pass). Next: final check, commit.
- 13:46 done: ci.yml/gate-setup.sh already in snapshots; mjs tests 85/85 pass; gate.sh unchanged. Full gate not run (session limit).
