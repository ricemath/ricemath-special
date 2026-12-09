# Install pyrmathspecial

## Install a wheel

```sh
pip install pyrmathspecial
```

The package needs CPython 3.11 or a later version (`requires-python = ">=3.11"`).
Each wheel is an abi3 wheel with the tag `cp311-abi3`.
One wheel for your platform serves all these Python versions.
A wheel needs no Rust toolchain and no compiler.
The [wheel notes](python-wheels.md) list the platforms.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathspecial
```

On Windows (PowerShell):

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathspecial
```

On Windows (Command Prompt), activate with `.venv\Scripts\activate.bat`.

## Check the installation

```sh
python -c "import pyrmathspecial as special; print(special.gamma(4.5))"
```

The command prints `11.63172839656745`.
The same check in a script:

```python
import pyrmathspecial as special

print(f"{special.gamma(4.5):.17g}")
```

## Build from source

Build from source when no wheel matches your platform.
The release workflow publishes wheels only. It does not publish a source distribution.
Thus you need a copy of the [repository](https://github.com/ricemath/ricemath-special).

You need these tools:

- CPython 3.11 or a later version.
- The `stable` Rust toolchain, as `rust-toolchain.toml` states. The minimum Rust version is 1.85.
- maturin 1.9 or a later 1.x version.

Run these commands in the repository root on Linux:

```sh
python -m pip install "maturin>=1.9,<2"
cargo build --release --locked -p ricemath-special-capi
mkdir -p python/pyrmathspecial/_lib
cp target/release/libricemath_special_capi.so python/pyrmathspecial/_lib/
cd python
maturin build --release --locked --out ../wheelhouse
cd ..
python -m pip install --no-deps --no-index --find-links wheelhouse pyrmathspecial
```

The project gate uses the same `maturin build` command. It adds `--offline` and its own build options.

The name of the C library file depends on the operating system:

| Operating system | File in `target/release/` |
|---|---|
| Linux | `libricemath_special_capi.so` |
| macOS | `libricemath_special_capi.dylib` |
| Windows | `ricemath_special_capi.dll` |

Copy the file for your system into `python/pyrmathspecial/_lib/`.

## Use a C library that you built

Set the environment variable `RICEMATH_SPECIAL_LIB` to the full path of the C library file.
Run this command in the repository root on Linux:

```sh
export RICEMATH_SPECIAL_LIB="$PWD/target/release/libricemath_special_capi.so"
```

The package looks for the C library in this order:

1. The path in `RICEMATH_SPECIAL_LIB`.
2. The folder `_lib/` in the installed package.
3. The folder `target/release/` of a repository checkout.

When the variable is set, the package uses only that path.
The package loads the C library at each import, also when it uses the compiled pyo3 module.

## When the library is not found

The import raises `LibraryNotFoundError`, which is an `OSError`.
The message has this form:

```text
C library missing: RICEMATH_SPECIAL_LIB=None; installed=<package folder>/_lib/<file>; default=<folder>/target/release/<file>
```

Correct the value of `RICEMATH_SPECIAL_LIB`, or remove the variable.
If you built the package yourself, copy the C library into `_lib/` and build again.

## Uninstall

```sh
python -m pip uninstall pyrmathspecial
```
