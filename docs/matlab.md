# MATLAB and Octave (`ricemath.special`)

## Status

The bindings are not published; no File Exchange upload or public Octave package is available.
All 44 numerical functions use the Rust C library through one MEX gateway, without a second
numerical implementation. The checked local package contains a prebuilt gateway for the Octave
version, operating system and architecture used to build it. Rebuild for another host.

## Build with Octave

From the repository root, with Rust, Python 3, Octave >= 8.0.0 and `mkoctfile` installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-special-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_special_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_special_mex.mex
```

These are the Linux build commands used by the gate. Start Octave in the repository root and run:

```octave
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'));
run('matlab/examples/example.m');
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd(), 'target/matlab/ricemath_special_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-special');
ricemath.special.gamma(4.5)
```

`build_pkg(out_dir, mex_file)` stages everything under `out_dir`, which must be outside the
repository, and returns `ricemath-special-0.1.0.tar.gz` there. It removes its staging directory
on exit. The archive contains the source helpers, generated namespace, MEX gateway, DESCRIPTION,
an INDEX enumerated with `python3 -I tools/matlab/gen_mex.py --list`, and both licence files.
Python 3 and a POSIX shell with `tar` are needed at package build time. Installation uses only the local archive.
Use `pkg unload ricemath-special` and `pkg uninstall -local ricemath-special` to remove it.
The tests use temporary prefixes and package registries in a separate Octave process.

## Build with MATLAB

Build the C static library as above. On Linux, from MATLAB in the repository root:

```octave
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_special_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_special_mex');
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'));
```

MATLAB is not run by the gate because no MATLAB licence is available. Running `checkcode` is
an owner step (D54). Other platforms need their native Rust library and linker arguments.
Octave's binary package is for Octave; MATLAB uses the namespace directories directly.

## API

All arguments and results are dimensionless. Calls operate element by element on real numeric
or logical arrays. Scalars broadcast; all other sizes must agree. Sparse inputs become full.
The result `y` has the input shape. It is double by default; if any argument is single, real
arguments are rounded to single, computation uses the C `_f32` export, and `y` is single.
Integer orders `n` for `polygamma` and `expint_en` remain unsigned 32-bit integers.
Their inputs must be whole values in `[0, 4294967295]`, with the smaller core limits still applying.
Finite inputs, domains and endpoints follow the [C API](c-api.md#functions).

Every numerical function supports `y = ricemath.special.f(...)` and
`[y, err] = ricemath.special.f(...)`. On success `err` is empty. A C error throws in the
one-output form; in the two-output form `y` is empty and `err` has these fields:

| Field | Meaning |
|---|---|
| `status` | Full C return code, including argument position when present. |
| `kind_name` | C kind name, such as `invalid_input`, `no_value`, or `no_convergence`. |
| `field` | Core argument name, empty if unnamed. |
| `reason` | Core explanation. |
| `message` | Formatted text also used by the thrown error. |

Thrown identifiers are `ricemath:special:invalid_input`, `ricemath:special:no_value`,
`ricemath:special:no_convergence`, `ricemath:special:null_pointer`, `ricemath:special:panic`,
and `ricemath:special:unknown_error`. Shape/type/arity errors use `ricemath:special:usage`.
Wrapper usage errors and invalid unsigned integer conversions throw even with two outputs.
For arrays, the first C error discards the entire result; no partial result is returned.

| C exports (double / single) | MATLAB / Octave call | Arguments in signature order | Result fields |
|---|---|---|---|
| `rm_special_beta` / `rm_special_beta_f32` | `ricemath.special.beta(a, b)` | `a, b` | `y`, `err` |
| `rm_special_beta_inc` / `rm_special_beta_inc_f32` | `ricemath.special.beta_inc(a, b, x)` | `a, b, x` | `y`, `err` |
| `rm_special_beta_inc_c` / `rm_special_beta_inc_c_f32` | `ricemath.special.beta_inc_c(a, b, x)` | `a, b, x` | `y`, `err` |
| `rm_special_beta_inc_inv` / `rm_special_beta_inc_inv_f32` | `ricemath.special.beta_inc_inv(a, b, p)` | `a, b, p` | `y`, `err` |
| `rm_special_binomial` / `rm_special_binomial_f32` | `ricemath.special.binomial(n, k)` | `n, k` | `y`, `err` |
| `rm_special_binomial_cdf` / `rm_special_binomial_cdf_f32` | `ricemath.special.binomial_cdf(k, n, p)` | `k, n, p` | `y`, `err` |
| `rm_special_dawson` / `rm_special_dawson_f32` | `ricemath.special.dawson(x)` | `x` | `y`, `err` |
| `rm_special_digamma` / `rm_special_digamma_f32` | `ricemath.special.digamma(x)` | `x` | `y`, `err` |
| `rm_special_dilog` / `rm_special_dilog_f32` | `ricemath.special.dilog(x)` | `x` | `y`, `err` |
| `rm_special_dirichlet_eta` / `rm_special_dirichlet_eta_f32` | `ricemath.special.dirichlet_eta(s)` | `s` | `y`, `err` |
| `rm_special_erf` / `rm_special_erf_f32` | `ricemath.special.erf(x)` | `x` | `y`, `err` |
| `rm_special_erf_inv` / `rm_special_erf_inv_f32` | `ricemath.special.erf_inv(p)` | `p` | `y`, `err` |
| `rm_special_erfc` / `rm_special_erfc_f32` | `ricemath.special.erfc(x)` | `x` | `y`, `err` |
| `rm_special_erfc_inv` / `rm_special_erfc_inv_f32` | `ricemath.special.erfc_inv(q)` | `q` | `y`, `err` |
| `rm_special_erfcx` / `rm_special_erfcx_f32` | `ricemath.special.erfcx(x)` | `x` | `y`, `err` |
| `rm_special_erfi` / `rm_special_erfi_f32` | `ricemath.special.erfi(x)` | `x` | `y`, `err` |
| `rm_special_expint_e1` / `rm_special_expint_e1_f32` | `ricemath.special.expint_e1(x)` | `x` | `y`, `err` |
| `rm_special_expint_en` / `rm_special_expint_en_f32` | `ricemath.special.expint_en(n, x)` | `n, x` | `y`, `err` |
| `rm_special_f_cdf` / `rm_special_f_cdf_f32` | `ricemath.special.f_cdf(d1, d2, x)` | `d1, d2, x` | `y`, `err` |
| `rm_special_f_sf` / `rm_special_f_sf_f32` | `ricemath.special.f_sf(d1, d2, x)` | `d1, d2, x` | `y`, `err` |
| `rm_special_gamma` / `rm_special_gamma_f32` | `ricemath.special.gamma(x)` | `x` | `y`, `err` |
| `rm_special_gamma_p` / `rm_special_gamma_p_f32` | `ricemath.special.gamma_p(a, x)` | `a, x` | `y`, `err` |
| `rm_special_gamma_p_inv` / `rm_special_gamma_p_inv_f32` | `ricemath.special.gamma_p_inv(a, p)` | `a, p` | `y`, `err` |
| `rm_special_gamma_q` / `rm_special_gamma_q_f32` | `ricemath.special.gamma_q(a, x)` | `a, x` | `y`, `err` |
| `rm_special_gamma_q_inv` / `rm_special_gamma_q_inv_f32` | `ricemath.special.gamma_q_inv(a, q)` | `a, q` | `y`, `err` |
| `rm_special_gamma_ratio` / `rm_special_gamma_ratio_f32` | `ricemath.special.gamma_ratio(a, b)` | `a, b` | `y`, `err` |
| `rm_special_gamma_sign` / `rm_special_gamma_sign_f32` | `ricemath.special.gamma_sign(x)` | `x` | `y`, `err` |
| `rm_special_hurwitz_zeta` / `rm_special_hurwitz_zeta_f32` | `ricemath.special.hurwitz_zeta(s, q)` | `s, q` | `y`, `err` |
| `rm_special_ln_beta` / `rm_special_ln_beta_f32` | `ricemath.special.ln_beta(a, b)` | `a, b` | `y`, `err` |
| `rm_special_ln_binomial` / `rm_special_ln_binomial_f32` | `ricemath.special.ln_binomial(n, k)` | `n, k` | `y`, `err` |
| `rm_special_ln_erfc` / `rm_special_ln_erfc_f32` | `ricemath.special.ln_erfc(x)` | `x` | `y`, `err` |
| `rm_special_ln_gamma` / `rm_special_ln_gamma_f32` | `ricemath.special.ln_gamma(x)` | `x` | `y`, `err` |
| `rm_special_ln_normal_cdf` / `rm_special_ln_normal_cdf_f32` | `ricemath.special.ln_normal_cdf(x)` | `x` | `y`, `err` |
| `rm_special_ln_normal_quantile` / `rm_special_ln_normal_quantile_f32` | `ricemath.special.ln_normal_quantile(ln_p)` | `ln_p` | `y`, `err` |
| `rm_special_ln_pochhammer` / `rm_special_ln_pochhammer_f32` | `ricemath.special.ln_pochhammer(x, n)` | `x, n` | `y`, `err` |
| `rm_special_normal_cdf` / `rm_special_normal_cdf_f32` | `ricemath.special.normal_cdf(x)` | `x` | `y`, `err` |
| `rm_special_normal_quantile` / `rm_special_normal_quantile_f32` | `ricemath.special.normal_quantile(p)` | `p` | `y`, `err` |
| `rm_special_normal_quantile_upper` / `rm_special_normal_quantile_upper_f32` | `ricemath.special.normal_quantile_upper(q)` | `q` | `y`, `err` |
| `rm_special_pochhammer` / `rm_special_pochhammer_f32` | `ricemath.special.pochhammer(x, n)` | `x, n` | `y`, `err` |
| `rm_special_polygamma` / `rm_special_polygamma_f32` | `ricemath.special.polygamma(n, x)` | `n, x` | `y`, `err` |
| `rm_special_student_t_cdf` / `rm_special_student_t_cdf_f32` | `ricemath.special.student_t_cdf(df, t)` | `df, t` | `y`, `err` |
| `rm_special_trigamma` / `rm_special_trigamma_f32` | `ricemath.special.trigamma(x)` | `x` | `y`, `err` |
| `rm_special_zeta` / `rm_special_zeta_f32` | `ricemath.special.zeta(s)` | `s` | `y`, `err` |
| `rm_special_zetac` / `rm_special_zetac_f32` | `ricemath.special.zetac(s)` | `s` | `y`, `err` |
| `rm_special_version` | `ricemath.special.version()` | none | version character vector |

`rm_special_error_kind` and `rm_special_error_kind_name` are C utilities used internally;
the public MATLAB error form exposes the status and kind name directly.

## Bits

The gateway calls the same C exports as the other bindings. Double results retain Rust f64
bits; single results retain Rust f32 bits, including signed zero. Tests replay all fixture
records supplied by the Rust producer, in both precisions, and compare successful result bits,
error codes, fields and thrown messages. This proves equality at those inputs, rather than
an accuracy guarantee over the full domain. See the [validation report](validation-report.json)
and [accuracy discussion](../README.md#accuracy-and-validation).

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. Its MATLAB steps check generated files
with `python3 -I tools/matlab/gen_mex.py --check`, run `mh_style matlab`, `mh_lint matlab` and
`mh_metric --ci matlab` when installed, and lint the gateway C with strict GCC warnings,
clang-tidy and cppcheck when available. The gate builds the MEX gateway, produces Rust fixture
results and runs every `matlab/tests/test_*.m` through `matlab/tests/run_tests.m`:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-special-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_SPECIAL_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` checks the example source and output against this document and checks every
function name from `--list`. A changed output line reports its document line number.
`test_pkg.m` builds, installs, loads, calls and uninstalls the package with temporary registries;
`onCleanup` removes all temporary directories. The Octave tests must finish in under one minute.
MATLAB lint exceptions require a reason and use only
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

## Example

The script [matlab/examples/example.m](../matlab/examples/example.m) prints 12 significant digits.
Run it after adding the namespace and gateway paths above.

```matlab
% Typical calls through the ricemath.special C library bindings.
% Copyright (c) 2026 Kevin J. Rice
fprintf('gamma(4.5) = %.12g\n', ricemath.special.gamma(4.5));
fprintf('erf(0.5) = %.12g\n', ricemath.special.erf(0.5));
fprintf('gamma_p(2.5, 1.5) = %.12g\n', ricemath.special.gamma_p(2.5, 1.5));
fprintf('beta_inc(2.5, 3.5, 0.4) = %.12g\n', ricemath.special.beta_inc(2.5, 3.5, 0.4));
fprintf('gamma(single(4.5)) = %.12g\n', ricemath.special.gamma(single(4.5)));
[y, err] = ricemath.special.gamma(NaN);
fprintf('gamma(NaN): empty = %d, status = %d, field = %s\n', ...
        isempty(y), err.status, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
gamma(4.5) = 11.6317283966
erf(0.5) = 0.520499877813
gamma_p(2.5, 1.5) = 0.300014164121
beta_inc(2.5, 3.5, 0.4) = 0.486904191526
gamma(single(4.5)) = 11.6317281723
gamma(NaN): empty = 1, status = 257, field = x
```
