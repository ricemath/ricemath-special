# Platforms

## Release CI: how to run

The `release-ci` workflow runs only when a version tag matching `v*` is pushed,
or when started by hand. Start it from the Actions page or with:

```sh
gh workflow run release-ci.yml --ref <branch>
```

The workflow runs these jobs:

| Job | Runner | Checks |
| --- | --- | --- |
| `gate` | `ubuntu-latest` | `tools/gate.sh`, including its final `GATE GREEN` line |
| `native` | `macos-latest` (Apple arm64) | Release workspace tests and conditional C smoke test |
| `native` | `windows-latest` (x86_64 MSVC) | Release workspace tests and conditional C smoke test |
| `native` | `ubuntu-24.04-arm` (Linux aarch64) | Release workspace tests and conditional C smoke test |
| `emulated` | `ubuntu-latest` | Root crate release tests, including fixture replay, for `s390x-unknown-linux-gnu` and `riscv64gc-unknown-linux-gnu` using cross-rs with QEMU |

The s390x target checks big-endian behavior. Cross-rs runs both emulated targets
under QEMU user emulation in its Docker images. Native C smoke steps skip until
`capi/tests/smoke.c` exists; then they build `ricemath-special-capi` and compile
and run that smoke test with the platform C compiler.

The local gate remains the check for every change. Release CI does not run on
branch pushes or pull requests. Gate checks retain their own `SKIPPED` paths
when an optional tool is absent; the workflow installs no extra lint tools.

Runner minutes for macOS, Windows and arm runners count against the account
in a private repository. The result table of each run is added to this page
by hand after the run. No platform results have been measured for this page yet.
