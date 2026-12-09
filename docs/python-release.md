# Releasing the Python package pyrmathspecial

The package is built and published by `.github/workflows/wheels.yml`. Nothing is uploaded by a
merge; the publish job runs only when a `py-v*` tag is pushed.

## Version

The Python version follows the crate version: `version` in `python/pyproject.toml` is always equal
to `version` in the root `Cargo.toml`. `tools/gate.sh` fails when the two differ. The first PyPI
release is 0.1.1, and its tag is `py-v0.1.1`.

## Release steps

1. Bump `version` in `python/pyproject.toml` to the crate version (the version is the tag without `py-v`).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `git tag py-v0.1.1` then `git push origin py-v0.1.1`.
4. The `wheels` jobs build and test the wheels; the `publish` job checks that the tag matches the
   version and uploads the wheels to PyPI.

The Rust tag `v*` does not start this workflow.

## Trusted publisher (set up once, before the first tag)

Create a trusted publisher on PyPI for the project with these fields:

| Field | Value |
|---|---|
| PyPI project name | `pyrmathspecial` |
| Owner | `ricemath` |
| Repository name | `ricemath-special` |
| Workflow name | `wheels.yml` |
| Environment name | `pypi` |

No API token or secret is stored in the repository. The publish job uses `id-token: write` and the
`pypi` environment.
