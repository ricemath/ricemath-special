# Excel XLL

## Status

The XLL supports **64-bit Excel for Windows only**. It is not signed and is not
published. Owner decision D55: the add-in is never code-signed.

## Which route

Use the Office.js add-in where it exists for Excel on the web, Mac and Windows.
Use the XLL for Windows desktop Excel when you want a native add-in without a web
server. Native calls avoid the Office.js boundary and can be faster on large
sheets; this repository has no performance benchmark. Both routes use the same
names, `SPECIAL.<ID>`, so load only one route at a time.

## Functions

All arguments and results are dimensionless. Convert physical quantities before
calling. Numeric inputs must be finite. Each row lists arguments in call order,
then the f64 C function. Excel uses double precision; there are no separate f32
worksheet functions. See [the C API](c-api.md) and the Rust function documentation
for domains and endpoint behavior. The Function Wizard uses generic argument
labels `x`, `a,b`, `a,b,c`, or `n,x`; the table gives their mathematical meanings.

| Excel name | Arguments (dimensionless) | C function |
|---|---|---|
| `SPECIAL.ERF` | `x` | `rm_special_erf` |
| `SPECIAL.ERFC` | `x` | `rm_special_erfc` |
| `SPECIAL.ERFCX` | `x` | `rm_special_erfcx` |
| `SPECIAL.DAWSON` | `x` | `rm_special_dawson` |
| `SPECIAL.ERFI` | `x` | `rm_special_erfi` |
| `SPECIAL.LN_ERFC` | `x` | `rm_special_ln_erfc` |
| `SPECIAL.NORMAL_CDF` | `x` | `rm_special_normal_cdf` |
| `SPECIAL.LN_NORMAL_CDF` | `x` | `rm_special_ln_normal_cdf` |
| `SPECIAL.ERF_INV` | `p` | `rm_special_erf_inv` |
| `SPECIAL.ERFC_INV` | `q` | `rm_special_erfc_inv` |
| `SPECIAL.NORMAL_QUANTILE` | `p` | `rm_special_normal_quantile` |
| `SPECIAL.NORMAL_QUANTILE_UPPER` | `q` | `rm_special_normal_quantile_upper` |
| `SPECIAL.LN_NORMAL_QUANTILE` | `ln_p` | `rm_special_ln_normal_quantile` |
| `SPECIAL.GAMMA` | `x` | `rm_special_gamma` |
| `SPECIAL.LN_GAMMA` | `x` | `rm_special_ln_gamma` |
| `SPECIAL.GAMMA_SIGN` | `x` | `rm_special_gamma_sign` |
| `SPECIAL.BETA` | `a, b` | `rm_special_beta` |
| `SPECIAL.LN_BETA` | `a, b` | `rm_special_ln_beta` |
| `SPECIAL.GAMMA_RATIO` | `a, b` | `rm_special_gamma_ratio` |
| `SPECIAL.POCHHAMMER` | `x, n` | `rm_special_pochhammer` |
| `SPECIAL.BINOMIAL` | `n, k` | `rm_special_binomial` |
| `SPECIAL.LN_BINOMIAL` | `n, k` | `rm_special_ln_binomial` |
| `SPECIAL.LN_POCHHAMMER` | `x, n` | `rm_special_ln_pochhammer` |
| `SPECIAL.BETA_INC` | `a, b, x` | `rm_special_beta_inc` |
| `SPECIAL.BETA_INC_C` | `a, b, x` | `rm_special_beta_inc_c` |
| `SPECIAL.STUDENT_T_CDF` | `df, t` | `rm_special_student_t_cdf` |
| `SPECIAL.F_CDF` | `d1, d2, x` | `rm_special_f_cdf` |
| `SPECIAL.F_SF` | `d1, d2, x` | `rm_special_f_sf` |
| `SPECIAL.BINOMIAL_CDF` | `k, n, p` | `rm_special_binomial_cdf` |
| `SPECIAL.BETA_INC_INV` | `a, b, p` | `rm_special_beta_inc_inv` |
| `SPECIAL.EXPINT_EN` | `n, x` | `rm_special_expint_en` |
| `SPECIAL.EXPINT_E1` | `x` | `rm_special_expint_e1` |
| `SPECIAL.GAMMA_P` | `a, x` | `rm_special_gamma_p` |
| `SPECIAL.GAMMA_Q` | `a, x` | `rm_special_gamma_q` |
| `SPECIAL.GAMMA_P_INV` | `a, p` | `rm_special_gamma_p_inv` |
| `SPECIAL.GAMMA_Q_INV` | `a, q` | `rm_special_gamma_q_inv` |
| `SPECIAL.DIGAMMA` | `x` | `rm_special_digamma` |
| `SPECIAL.TRIGAMMA` | `x` | `rm_special_trigamma` |
| `SPECIAL.POLYGAMMA` | `n, x` | `rm_special_polygamma` |
| `SPECIAL.HURWITZ_ZETA` | `s, q` | `rm_special_hurwitz_zeta` |
| `SPECIAL.ZETA` | `s` | `rm_special_zeta` |
| `SPECIAL.ZETAC` | `s` | `rm_special_zetac` |
| `SPECIAL.DILOG` | `x` | `rm_special_dilog` |
| `SPECIAL.DIRICHLET_ETA` | `s` | `rm_special_dirichlet_eta` |

`p` and `q` are probabilities, except `ERF_INV` accepts `p` in [-1, 1] and
`ERFC_INV` accepts `q` in [0, 2]. `ln_p` is a natural log probability. `df`, `d1`
and `d2` are degrees of freedom. For `EXPINT_EN` and `POLYGAMMA`, `n` must be an
integer in [0, 4294967295]; the core further limits the orders to 1000 and 64,
respectively. For `BINOMIAL_CDF`, `k` and `n` are whole numbers and `n >= 0`.
Other binomial functions allow real `n` and `k` in the C API domain.

The C error-kind enum numbers are: 0 success, 1 invalid input, 2 no value,
3 no convergence, 4 null pointer, 5 panic and 6 unknown error.
The Excel error enum numbers used here are `xlerrValue = 15` and `xlerrNum = 36`.
There are no enum-valued worksheet arguments.

## Errors

The XLL maps invalid inputs (including NaN, infinity and invalid orders), poles,
infinite endpoint values and overflow to `#NUM!`. It maps other failures,
including no convergence and caught panics, to `#VALUE!`. Underflow can round to
zero and is not an error. These are worksheet error values, not text strings.

## Build

Run from the repository root on a host with mingw-w64
(`x86_64-w64-mingw32-gcc`), the Rust `x86_64-pc-windows-gnu` target, and wine.
Install those prerequisites separately before running the offline gate.

```sh
nice -n 10 tools/gate.sh
```

The XLL gate steps build the C static library, cross-build the XLL and harness,
lint the C files, and run the harness under wine. Missing optional tools produce
`SKIPPED` lines; check that all four XLL steps actually run for XLL validation.
A successful full gate ends with `GATE GREEN`. The output add-in is
`target/xll/ricemath_special.xll`; the harness is `target/xll/harness.exe`.

The static-library commands used by the gate are:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release \
  --target x86_64-pc-windows-gnu -p ricemath-special-capi
nice -n 10 cargo rustc --offline --locked -j 2 --release \
  --target x86_64-pc-windows-gnu -p ricemath-special-capi \
  --lib --crate-type staticlib -- --print native-static-libs
```

The gate links the printed native libraries, rather than assuming a fixed list.
It links `excel-xll/src/xll.c` with
`target/x86_64-pc-windows-gnu/release/libricemath_special_capi.a` using
`-static-libgcc -shared`. The harness links the same static library.
There is no signing step or certificate placeholder in the build.

## Install and unblock

**Owner steps** (on Windows):

1. Copy `ricemath_special.xll` to a trusted folder you control. Keep the file there
   while Excel uses it. Confirm it came from your intended build.
2. For a downloaded file, right-click the XLL, select **Properties**, tick
   **Unblock** on the General tab, then select **Apply** and **OK**. Do this before
   adding it to Excel. Unblock appears only when Windows marks the file as
   downloaded; if the option is absent, there is no mark to remove there.
3. Open 64-bit Excel. Select **File > Options > Add-ins**. At **Manage**, select
   **Excel Add-ins**, then **Go > Browse**. Select the XLL and enable its checkbox.
4. Enter a formula such as `=SPECIAL.GAMMA(4.5)`.

The add-in is never signed (D55). Windows SmartScreen or Excel may warn about an
unsigned add-in. Unblock removes the download mark; it does not sign the file.
Follow your organization's policy if Excel still blocks it. Do not disable
security checks globally. To unload it, clear its checkbox in Excel Add-ins.

## The declarations

`excel-xll/src/xll_abi.h` contains this project's own interface declarations from
the public reference, written as its own text. No Microsoft Excel SDK file is in
the tree or fetched by the build. The declarations follow the repository's
**MIT OR Apache-2.0** licence; no Microsoft SDK code is redistributed. Windows
platform headers come from the compiler toolchain, not an Excel SDK.

Compile-time size checks pin the layout: `XCHAR` is 2 bytes (UTF-16), `XLOPER12`
is 32 bytes, and its 4-byte `xltype` is at offset 24 after a 24-byte union.
These declarations support only the scalar operations needed by this add-in.
The harness checks registration strings, callbacks and returned values; it does
not replace an owner check in actual Excel.

## Lint and tests

The gate compiles both the XLL and harness as C11 with these gcc flags:

```text
-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion
-Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes
-Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference
-Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src
```

It runs clang-tidy with `excel-xll/.clang-tidy`, the Windows target and mingw
system headers. It runs cppcheck with `--platform=win64`,
`--enable=warning,style,performance,portability`, `--error-exitcode=1`,
`--inline-suppr` and `--std=c11`. Lint exceptions require a reason, using exactly
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

The gate makes reference results through the Rust fixture-results example and
runs this command from the repository root:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all \
  WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_special.xll \
  target/xll/fixture_results.tsv tests/fixtures
```

The private wine prefix is `target/xll/wine`; the DLL overrides disable mscoree
and mshtml. The harness loads the exported UDFs, checks all 44 registrations,
compares f64 fixture results bit for bit, and checks errors and integer orders.
`excel-xll/tests/docs.c` is included in `harness.c` so the existing gate also
checks every registered Excel name against exactly one function-table row and
compares the example below line by line, reporting the first differing line.
No fixture is changed or generated by the document check.

For a focused document check after building, replace the reference-results
argument with `--docs-only`. This still checks registration and UDF behavior,
but skips fixture replay. The document path is `docs/excel-xll.md`, relative to
the repository root. The full gate remains the hand-in check.

## Example

The harness calls three exported UDFs from different modules and one pole case.
It prints numeric results with 12 significant digits (`%.12g`). These lines are
checked against the loaded XLL, not separate hand-entered reference fixtures.

<!-- expected output of the XLL harness example -->
```text
SPECIAL.GAMMA(4.5) = 11.6317283966
SPECIAL.ERF(0.5) = 0.520499877813
SPECIAL.BETA_INC(2.5, 3.5, 0.4) = 0.486904191526
SPECIAL.GAMMA(0) = #NUM!
```
