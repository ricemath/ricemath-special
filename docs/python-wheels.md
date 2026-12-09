# pyrmathspecial wheels

## Platforms

The workflow [`wheels.yml`](../.github/workflows/wheels.yml) builds these wheels.

| Operating system | CPU | Wheel platform tag | ABI | Tested in the workflow |
|---|---|---|---|---|
| Linux (glibc) | x86_64 | `manylinux`, `x86_64` | `cp311-abi3` | yes |
| Linux (musl) | x86_64 | `musllinux_1_2_x86_64` | `cp311-abi3` | no |
| Linux (glibc) | aarch64 | `manylinux`, `aarch64` | `cp311-abi3` | yes |
| Linux (musl) | aarch64 | `musllinux_1_2_aarch64` | `cp311-abi3` | no |
| macOS | x86_64 | `macosx_11_0_x86_64` | `cp311-abi3` | yes |
| macOS | arm64 | `macosx_11_0_arm64` | `cp311-abi3` | yes |
| Windows | amd64 | `win_amd64` | `cp311-abi3` | yes |

An abi3 wheel serves CPython 3.11 and later versions.

## Minimum system versions

- macOS: 11.0. The workflow sets `MACOSX_DEPLOYMENT_TARGET`.
- musl Linux: musl 1.2. The workflow sets `musllinux_1_2`.
- glibc Linux: the workflow sets `manylinux: auto` and states no glibc version. The tag in the wheel file name shows it.

## Content of a wheel

- The compiled pyo3 module `pyrmathspecial._native_pyo3`.
- The C library of the Rust crate, in `pyrmathspecial/_lib/`.
- The Python files of the package, which include the ctypes layer.
- The type stub `pyrmathspecial/__init__.pyi`.
- The marker file `pyrmathspecial/py.typed`.

## Runtime dependencies

The package has no runtime dependency (`dependencies = []`).

## Source distribution

The workflow does not build a source distribution.
To build from source, see [Install pyrmathspecial](python-install.md#build-from-source).

## How a release is made

1. A maintainer sets `version` in `python/pyproject.toml`.
2. The maintainer pushes the tag `py-v<version>`.
3. The workflow `wheels.yml` builds the wheels and tests them.
4. The publish job checks that the tag agrees with the version.
5. The publish job uploads the wheels to PyPI with trusted publishing. The repository stores no token.

See [Releasing the Python package](python-release.md) for the full procedure.
