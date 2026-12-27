# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The files in `.github/workflows/` use the template from ricemath-roots commit `15fc77b485c4`.
The source copies are in `docs/sources/ci-template/`.

## Values to change

Each file has one `env` block at the top. Change only these values for another library.

| Name | Value | Files |
| --- | --- | --- |
| `LIB_CRATE` | `ricemath-special` | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | `ricemath-special-capi` | all three |
| `LIB_CAPI_FILE` | `ricemath_special_capi` | `release-ci.yml`, `c-release.yml` |
| `LIB_HEADER` | `ricemath_special.h` | `c-release.yml` |
| `LIB_HEADER_UNCERTAIN` | `ricemath_special_uncertain.h` | `c-release.yml` |
| `LIB_HEADER_BESSEL` | `ricemath_special_bessel.h` | `c-release.yml` |
| `LIB_WASM_PACKAGE` | `ricemath-special-wasm` | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | `pyrmathspecial` | `release-ci.yml`, `wheels.yml` |
| `LIB_REPLAY_EXAMPLE` | `fixture_results` | `release-ci.yml`, `wheels.yml` |
| `LIB_CORE_PATCH` | `patch.crates-io.ricemath-core.path="vendor/generated/num-core"` | `release-ci.yml` |

This library adds the uncertainty and Bessel extension headers to the shared C archive template.
The archive job copies both headers and checks that each is present in the archive.
The prerequisite test checks their environment names and the Bessel copy and archive checks.

`release-ci.yml` tests the main crate from its unpacked package (`cargo package`, then `cargo test` or
`cross test` in the unpacked folder), so a user who downloads the crate sees green tests. Cargo does not
use `[patch.crates-io]` of a packaged manifest, so each call gets `LIB_CORE_PATCH` with `--config`, and
the copy of `vendor/generated/num-core` in the unpacked folder is only for this test. Drop both when the
shared core crate is on crates.io. The job `emulated` needs `.github/cross.toml` (one table for each target).

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
Change its package name and URL by hand.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## Wheel replay

The wheel jobs build the C library before maturin runs. The wheel includes that library.
The tests run outside the checkout. They replay `target/python/fixture_results.tsv` with
`python/tests/test_replay.py` and `python/tests/test_pyo3_wheel.py`.

## crates.io

This task keeps `release.yml` as it is. Its check job runs the gate and a package check.
Its publish job uses the organization token for a new `v*` tag.
