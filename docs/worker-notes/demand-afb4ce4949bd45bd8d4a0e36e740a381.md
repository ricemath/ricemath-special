# Worker notes: SPECIAL-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB

Plan: make wasm/js an installable npm package. Edit package.json (no private, files, publishConfig,
repository, engines), add load() with no argument in special.js/.d.ts, add wasm/build-npm.sh,
wasm/js/README.md, .github/workflows/npm.yml (OIDC only, pinned actions), and the node test
wasm/tests/package.mjs that packs, installs offline and calls load(). Nothing is published.

- read special.js, special.d.ts, replay.mjs, ci.yml, wasm/Cargo.toml; next: check gate.sh wasm steps.
- wrote package.json, load() with no argument (node:fs via variable specifiers so tsc with types:[] passes), d.ts, build-npm.sh, README, npm.yml, package.mjs.
- first test run failed: cargo not on PATH in this shell; added the $HOME/.cargo/bin fallback as tools/gate.sh does.
- node --test wasm/tests/package.mjs: 3 pass in 7.6 s (cold release build included). Copied files show as ignored.
- gate run 1 failed at wasm/tests/check-types.mjs: it asserted "private": true. Changed it to assert no "private" key (the task requires that); types check passes. Rerunning the gate.
- gate run 2: GATE GREEN. Done; nothing published. Last line.
- note: .gitignore and special.d.ts edited although not in the scope list: the task text requires both.
- 2026-12-07T23:29:41Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-afb4ce4949bd45bd8d4a0e36e740a381.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/special.d.ts, wasm/js/special.js, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:30:42Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-afb4ce4949bd45bd8d4a0e36e740a381.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/special.d.ts, wasm/js/special.js, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:31:42Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-afb4ce4949bd45bd8d4a0e36e740a381.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/special.d.ts, wasm/js/special.js, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
