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
- `src/*.rs` (15 files incl. `lib.rs`) and `src/generated/consts.rs`
- `tests/*.rs` (14 files), `tests/common/mod.rs`
- `tests/fixtures/MANIFEST`, `tests/fixtures/values.tsv`, `tests/fixtures/values_f32.tsv`
- `tools/check_fixtures.py`, `tools/check_specs.py`, `tools/gate.sh`, `tools/lint/*` (7 files),
  `tools/oracle/*` (README.md, formulas.py, gen_fixtures.py, mirror.py)

`tests/fixtures/` is in the package: `values.tsv` is 454060 bytes, `values_f32.tsv` is 358822 bytes,
`MANIFEST` is 782 bytes (about 0.8 MB in all). `tools/` is in the package (14 files). The owner decides if
the package holds them; to leave them out, add an `exclude` list to `Cargo.toml` (the tests that read the
fixtures then do not build from the package).

## crates.io package

`Cargo.toml` now has an `include` key, so the "Package file list" above is replaced by that key. The gate
step `crates.io package: file list and size` checks the output of `cargo package --list`. Its output line
on this repository:

    crates.io package: 79 files, archive 317924 bytes

Extra paths in `include` (the tuple `EXTRA` of the gate step): none.

Left out of the package (owner answer 2026-12-07: the package holds the crate and the tests of its
functions, not the tests of the repository), each by an entry `"!/<file>"` at the end of `include`:

- `tests/bessel_native_coverage.rs`: reads native binding sources and language pages under
  `go/`, `wasm/`, `excel/` and `docs/`. The repository gate still runs this coverage test.
- `examples/validation_report.rs`: `include_str!` of `docs/validation-report.json`.
- `tests/doc_examples.rs`: reads `docs/metadata.toml` and `docs/guide/`.
- `tests/sverif.rs`: reads `docs/sverif/`, `spec/`, `go/`, `capi/include/` and `wasm/js/` (`capi/` and
  `wasm/` hold their own `Cargo.toml`, so cargo never packs them).
- `tests/sverif/closure.rs`: a module of `tests/sverif.rs`; reads
  `docs/sverif/followups.md` and `tests/sverif/generated/fresh_points.tsv`, neither in the package.
  The existing `!/tests/sverif/**` exclusion covers this support module.
- `tests/fn_docs.rs`, `tests/gate_checkers.rs`, `tests/lint_standard.rs`, `tests/oracle_density.rs`: read
  or run files under `tools/`.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-special`, Settings, Trusted Publishing: add a GitHub publisher with
   repository `ricemath/ricemath-special-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository Settings, Environments: make the environment `crates-io` with required reviewers.
3. Later versions: set the version in `Cargo.toml`, merge, and push the tag `v<version>`. The workflow
   `.github/workflows/release.yml`: a tag `v*` starts a light check, and trusted publishing sends the crate,
   only for a version that is not on crates.io.

Result of the package proof, run once on 2026-12-07:

- `cargo package --allow-dirty --offline`, last line:
  `` Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.93s ``
- The packed folder `package/ricemath-special-0.1.0/` (unpacked from the `.crate` file of the cargo target
  folder into a new temporary folder outside the repository), `cargo test --offline` there (all 31 test
  binaries `ok`, 0 failed), last line:
  `all doctests ran in 0.55s; merged doctests compilation took 0.51s`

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
