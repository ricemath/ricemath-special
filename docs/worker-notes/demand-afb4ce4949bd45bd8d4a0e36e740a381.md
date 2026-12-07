# Worker notes: SPECIAL-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB

Plan: make wasm/js an installable npm package. Edit package.json (no private, files, publishConfig,
repository, engines), add load() with no argument in special.js/.d.ts, add wasm/build-npm.sh,
wasm/js/README.md, .github/workflows/npm.yml (OIDC only, pinned actions), and the node test
wasm/tests/package.mjs that packs, installs offline and calls load(). Nothing is published.

- read special.js, special.d.ts, replay.mjs, ci.yml, wasm/Cargo.toml; next: check gate.sh wasm steps.
