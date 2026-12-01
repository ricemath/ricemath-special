# Release checklist 0.1 (for the owner)

Version 0.1.0 is set in `Cargo.toml`, `Cargo.lock` and `CITATION.cff`. `publish = false` is still in
`Cargo.toml`. Nothing is published and no tag exists.

## Owner steps for the first publish

1. Remove the line `publish = false` (and its comment) from `Cargo.toml`.
2. Run `tools/gate.sh`. The last line must be `GATE GREEN`.
3. Run `cargo package --offline --locked --list` and compare it with the file list below.
4. Run `cargo publish --dry-run`.
5. Run `cargo publish`.
6. Make the tag `v0.1.0` and push it.

## Package file list

The list was made from `git ls-files` (the repository has no `include` or `exclude` key, so cargo packs
the tracked files plus `Cargo.toml.orig`, and `.cargo_vcs_info.json`). The command
`cargo package --offline --locked --list --allow-dirty` was NOT run in this session: the tool environment
refused it. Run it in step 3 and compare. Files:

- `.cargo/config.toml`, `.gitignore`
- `AGENTS.md`, `CHANGELOG.md`, `CITATION.cff`, `CLAUDE.md`, `Cargo.lock`, `Cargo.toml`
- `LICENSE-APACHE`, `LICENSE-MIT`, `NOTICE`, `PLAN.md`, `PROVENANCE.md`, `README.md`
- `deny.toml`, `rust-toolchain.toml`
- `docs/release-checklist-0.1.md`, `docs/validation-report.json`
- `examples/validation_report.rs`
- `spec/*.yaml` (12 files)
- `src/*.rs` (16 files incl. `lib.rs`) and `src/generated/consts.rs`
- `tests/*.rs` (13 files), `tests/common/mod.rs`
- `tests/fixtures/MANIFEST`, `tests/fixtures/values.tsv`, `tests/fixtures/values_f32.tsv`
- `tools/check_fixtures.py`, `tools/check_specs.py`, `tools/gate.sh`, `tools/lint/*` (7 files),
  `tools/oracle/*` (README.md, formulas.py, gen_fixtures.py, mirror.py)

`tests/fixtures/` is in the package: `values.tsv` is 454060 bytes, `values_f32.tsv` is 358822 bytes,
`MANIFEST` is 782 bytes (about 0.8 MB in all). `tools/` is in the package (14 files). The owner decides if
the package holds them; to leave them out, add an `exclude` list to `Cargo.toml` (the tests that read the
fixtures then do not build from the package).

## Open points of PLAN.md ("Not measured or not done in the seed") that are still open

- The tolerance factor of the inverse functions (`k = 256`) is not measured by a float mirror.
- The float mirror uses numpy's `exp`, `log`, `pow` and `sin`; the crate uses `libm`; the factor 4 covers
  the difference.
- No comparison with the Boost.Math test tables or with another special-function crate. The check of the
  crates `complex-bessel`, `special` and `puruspe` is open for the owner.
- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is not
  installed.
- The MSRV (1.85) is declared; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Left out of the fixtures (one mpmath oracle value takes more than 10 s): `digamma` and `trigamma` at
  non-integer `x` below -1000; `gamma_p_inv` and `gamma_q_inv` at `a >= 1e5`; `beta_inc_inv` at `a` or `b`
  = 1e4; `beta_inc` at `a` or `b` above 1e4.
- Speed is not measured.
