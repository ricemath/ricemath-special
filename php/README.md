# ricemath-special for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-special/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-special/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-special/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-special/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

This package gives special functions to PHP programs. It calls the C library of this project through the FFI extension of PHP.
It has one static method for each C function, in double and in `float` forms. It also has forms that take a value with a standard deviation and give a result with a standard deviation, and a call for a whole column.

## Install

The package is not on a package index. Use the source of this repository.

1. Copy the `php/` folder to your project.
2. Build the C library with cargo: `cargo build --release -p ricemath-special-capi`. The library is `target/release/libricemath_special_capi.so` (`.dylib` on macOS, `ricemath_special_capi.dll` on Windows).
3. Add the folder as a Composer path repository in `composer.json`, then require the package by its name `ricemath/special` with the version `*`:

```json
{
    "repositories": [{"type": "path", "url": "php"}],
    "require": {"ricemath/special": "*"}
}
```

The package needs PHP 8.2 or later and the extension `ffi`. It has no other package.

The package looks for the C library in this order:

1. The file that the environment variable `RICEMATH_SPECIAL_LIB` names.
2. The folder `php/lib/` of the package.
3. The system search of the operating system (for example `LD_LIBRARY_PATH` on Linux).

When no place has the library, `SpecialException` has the kind `Library`. Its message names each place that was tried.

### Turn on the FFI extension

The setting `ffi.enable` must be `1` (or `true`). On the command line run `php -d ffi.enable=1 program.php`.
The default value is `preload`. With this value FFI works only in a script that `opcache.preload` runs, so a web server (PHP-FPM or Apache) gives an error for a normal page.
For a web server, set `ffi.enable=1` in `php.ini`. To keep FFI off for other code, keep `ffi.enable=preload`, load the package in a preload script (`opcache.preload` in `php.ini`), and keep the calls in that script.
Do not turn on `ffi.enable` for a server that runs code of other people.

## Complete example

Save this as `Example.php` in a folder that has `vendor/autoload.php` from Composer:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Special\Measured;
use RiceMath\Special\Special;
use RiceMath\Special\SpecialException;

echo 'gamma(5) = ', Special::gamma(5.0), "\n";
$r = Special::erfU(new Measured(0.5, 0.01));
echo 'erf(0.5) = ', round($r->value, 4), ' +/- ', round($r->stdDev, 6), ' note ', $r->note, "\n";
try {
    Special::beta(2.0, -1.0);
} catch (SpecialException $error) {
    echo $error->kind->name, ': ', $error->field, "\n";
}
```

Run it with `php -d ffi.enable=1 Example.php`.

Output:

```text
gamma(5) = 24
erf(0.5) = 0.5205 +/- 0.008788 note 0
InvalidInput: b
```

## Read an error

A failed calculation throws `RiceMath\Special\SpecialException`. This is the one exception of the package.
Its property `kind` is a case of the enum `ErrorKind`: `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic`, `UnknownError`, `InvalidCorrelation`, `Unavailable` or `Library`.
Read `field` for the name of the argument and `reason` for its explanation.
`argumentPosition` is the position of the argument in the C call (the first is 0), or `null` when no argument is named.
The exception also has `status` (the code of the C call), `detailCode`, `set`, `expected`, `found`, `index`, `expectedValue` and `foundValue`. These copy the fields of the C error detail. The library leaves `set` and the numbers at 0.
A good call returns only the result.

## Read a result with a standard deviation

A function with the ending `U` (for example `Special::erfU`) takes one `Measured` for each real input: `new Measured($value, $stdDev)`.
Use `Measured::exact($value)` for an input with no deviation. A deviation has the unit of its value. A negative, infinite or NaN deviation is an invalid input.
The call gives a `MeasuredResult` with `value`, `stdDev`, `note` and `noteText`.
A call can succeed and still have a note. Always read `note`. `0` means nothing to report. A note of the kind 1 (`near_limit`) tells that an input is near a limit of the function: the value and the deviation are still valid. A note of the kind 2 (`unavailable`) tells that the value and the deviation are NaN.
A function with the ending `Propagate` (for example `Special::erfPropagate`) takes a list of `Measured` and an optional correlation matrix (a list of n times n numbers in row order, or `null` for inputs that do not depend on each other).
It gives a `PropagateResult` with `result` (a `MeasuredResult`) and `gradient` (the partial derivatives of the value, in input order).
The ending `F32` (for example `gammaF32`, `erfUF32`) is the same call in `float`.

## Bulk call

`Batch::call('ln_gamma', [[1.0, 2.5, 4.0]])` calculates a whole column with one call into the C library. It takes one list of numbers for each input. A list of one number is used for every row.
It gives a `BatchResult` with `values` and `status` for each row: 0 is good, 1 invalid input, 2 no value, 3 no convergence. A bad row has NaN and a status that is not 0.
`Batch::functionId`, `Batch::count`, `Batch::arity` and `Batch::name` tell which functions the call knows.
`Meta::version`, `Meta::errorKind`, `Meta::errorKindName` and `Meta::noteText` give the version and the texts of the C library.

<!-- functions:begin -->
## Functions

| PHP call | C function | Inputs (with unit) | Result (with unit) |
| --- | --- | --- | --- |
| `Meta::errorKind` | `error_kind` | `code`: a status code, no unit | the kind number, 0 for success |
| `Meta::errorKindName` | `error_kind_name` | `code`: a status code, no unit | the name of the kind, text |
| `Meta::version` | `version` | none | the version of the C library, text |
| `Special::gamma`<br>`Special::gammaF32`<br>`Special::gammaPropagate`<br>`Special::gammaPropagateF32`<br>`Special::gammaU`<br>`Special::gammaUF32` | `gamma` | `x` a real number, no unit | The value of gamma at `x` |
| `Special::lnGamma`<br>`Special::lnGammaF32`<br>`Special::lnGammaPropagate`<br>`Special::lnGammaPropagateF32`<br>`Special::lnGammaU`<br>`Special::lnGammaUF32` | `ln_gamma` | `x` a real number, no unit | The value of ln(|gamma(x)|) |
| `Special::gammaSign`<br>`Special::gammaSignF32` | `gamma_sign` | `x` a real number, no unit | `1` if gamma(x) is positive, `-1` if it is negative |
| `Special::digamma`<br>`Special::digammaF32`<br>`Special::digammaPropagate`<br>`Special::digammaPropagateF32`<br>`Special::digammaU`<br>`Special::digammaUF32` | `digamma` | `x` a real number, no unit | The value of digamma at `x` |
| `Special::trigamma`<br>`Special::trigammaF32`<br>`Special::trigammaPropagate`<br>`Special::trigammaPropagateF32`<br>`Special::trigammaU`<br>`Special::trigammaUF32` | `trigamma` | `x` a real number, no unit | The value of trigamma at `x` |
| `Special::erf`<br>`Special::erfF32`<br>`Special::erfPropagate`<br>`Special::erfPropagateF32`<br>`Special::erfU`<br>`Special::erfUF32` | `erf` | `x` a real number, no unit | A value from -1 to 1 |
| `Special::erfc`<br>`Special::erfcF32`<br>`Special::erfcPropagate`<br>`Special::erfcPropagateF32`<br>`Special::erfcU`<br>`Special::erfcUF32` | `erfc` | `x` a real number, no unit | A value from 0 to 2 |
| `Special::erfcx`<br>`Special::erfcxF32`<br>`Special::erfcxPropagate`<br>`Special::erfcxPropagateF32`<br>`Special::erfcxU`<br>`Special::erfcxUF32` | `erfcx` | `x` a real number, no unit | A positive value |
| `Special::dawson`<br>`Special::dawsonF32`<br>`Special::dawsonPropagate`<br>`Special::dawsonPropagateF32`<br>`Special::dawsonU`<br>`Special::dawsonUF32` | `dawson` | `x` a real number, no unit | The value of Dawson's integral |
| `Special::erfInv`<br>`Special::erfInvF32`<br>`Special::erfInvPropagate`<br>`Special::erfInvPropagateF32`<br>`Special::erfInvU`<br>`Special::erfInvUF32` | `erf_inv` | `p` a value of the error function, no unit | The `x` with `erf(x) = p` |
| `Special::erfcInv`<br>`Special::erfcInvF32`<br>`Special::erfcInvPropagate`<br>`Special::erfcInvPropagateF32`<br>`Special::erfcInvU`<br>`Special::erfcInvUF32` | `erfc_inv` | `q` a value of the complementary error function, no unit | The `x` with `erfc(x) = q` |
| `Special::beta`<br>`Special::betaF32`<br>`Special::betaPropagate`<br>`Special::betaPropagateF32`<br>`Special::betaU`<br>`Special::betaUF32` | `beta` | `a` shape, no unit; `b` shape, no unit | The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b) |
| `Special::lnBeta`<br>`Special::lnBetaF32`<br>`Special::lnBetaPropagate`<br>`Special::lnBetaPropagateF32`<br>`Special::lnBetaU`<br>`Special::lnBetaUF32` | `ln_beta` | `a` shape, no unit; `b` shape, no unit | The value of ln(beta(a, b)) |
| `Special::gammaRatio`<br>`Special::gammaRatioF32`<br>`Special::gammaRatioPropagate`<br>`Special::gammaRatioPropagateF32`<br>`Special::gammaRatioU`<br>`Special::gammaRatioUF32` | `gamma_ratio` | `a` no unit; `b` no unit | The value of gamma(a) / gamma(b) |
| `Special::pochhammer`<br>`Special::pochhammerF32`<br>`Special::pochhammerPropagate`<br>`Special::pochhammerPropagateF32`<br>`Special::pochhammerU`<br>`Special::pochhammerUF32` | `pochhammer` | `x` start of the product, no unit; `n` count of factors, no unit | The value of gamma(x + n) / gamma(x) |
| `Special::gammaP`<br>`Special::gammaPF32`<br>`Special::gammaPPropagate`<br>`Special::gammaPPropagateF32`<br>`Special::gammaPU`<br>`Special::gammaPUF32` | `gamma_p` | `a` shape, no unit; `x` upper limit, no unit | A value from 0 to 1 (the regularized lower incomplete gamma function) |
| `Special::gammaQ`<br>`Special::gammaQF32`<br>`Special::gammaQPropagate`<br>`Special::gammaQPropagateF32`<br>`Special::gammaQU`<br>`Special::gammaQUF32` | `gamma_q` | `a` shape, no unit; `x` lower limit, no unit | A value from 0 to 1 |
| `Special::gammaPInv`<br>`Special::gammaPInvF32`<br>`Special::gammaPInvPropagate`<br>`Special::gammaPInvPropagateF32`<br>`Special::gammaPInvU`<br>`Special::gammaPInvUF32` | `gamma_p_inv` | `a` shape, no unit; `p` a chance, no unit | The `x` with `gamma_p(a, x) = p` |
| `Special::gammaQInv`<br>`Special::gammaQInvF32`<br>`Special::gammaQInvPropagate`<br>`Special::gammaQInvPropagateF32`<br>`Special::gammaQInvU`<br>`Special::gammaQInvUF32` | `gamma_q_inv` | `a` shape, no unit; `q` a chance, no unit | The `x` with `gamma_q(a, x) = q` |
| `Special::betaInc`<br>`Special::betaIncF32`<br>`Special::betaIncPropagate`<br>`Special::betaIncPropagateF32`<br>`Special::betaIncU`<br>`Special::betaIncUF32` | `beta_inc` | `a` shape, no unit; `b` shape, no unit; `x` upper limit, no unit | A value from 0 to 1 (the regularized incomplete beta function) |
| `Special::betaIncInv`<br>`Special::betaIncInvF32`<br>`Special::betaIncInvPropagate`<br>`Special::betaIncInvPropagateF32`<br>`Special::betaIncInvU`<br>`Special::betaIncInvUF32` | `beta_inc_inv` | `a` shape, no unit; `b` shape, no unit; `p` a chance, no unit | The `x` from 0 to 1 with `beta_inc(a, b, x) = p` |
| `Special::chi2Cdf`<br>`Special::chi2CdfF32` | `chi2_cdf` | none | A real number; for a chance, from 0 to 1 |
| `Special::chi2Sf`<br>`Special::chi2SfF32` | `chi2_sf` | none | A real number; for a chance, from 0 to 1 |
| `Special::chiSquareQuantile`<br>`Special::chiSquareQuantileF32` | `chi_square_quantile` | none | A real number; for a chance, from 0 to 1 |
| `Special::chiSquareQuantileUpper`<br>`Special::chiSquareQuantileUpperF32` | `chi_square_quantile_upper` | none | A real number; for a chance, from 0 to 1 |
| `Special::poissonCdf`<br>`Special::poissonCdfF32` | `poisson_cdf` | none | A real number; for a chance, from 0 to 1 |
| `Special::poissonSf`<br>`Special::poissonSfF32` | `poisson_sf` | none | A real number; for a chance, from 0 to 1 |
| `Special::studentTSf`<br>`Special::studentTSfF32` | `student_t_sf` | none | A real number; for a chance, from 0 to 1 |
| `Special::studentTPpf`<br>`Special::studentTPpfF32` | `student_t_ppf` | none | A real number; for a chance, from 0 to 1 |
| `Special::studentTTwoSidedQuantile`<br>`Special::studentTTwoSidedQuantileF32` | `student_t_two_sided_quantile` | none | A real number; for a chance, from 0 to 1 |
| `Special::gammaDistCdf`<br>`Special::gammaDistCdfF32` | `gamma_dist_cdf` | none | A real number; for a chance, from 0 to 1 |
| `Special::gammaDistSf`<br>`Special::gammaDistSfF32` | `gamma_dist_sf` | none | A real number; for a chance, from 0 to 1 |
| `Special::gammaDistQuantile`<br>`Special::gammaDistQuantileF32` | `gamma_dist_quantile` | none | A real number; for a chance, from 0 to 1 |
| `Special::fQuantile`<br>`Special::fQuantileF32` | `f_quantile` | none | A real number; for a chance, from 0 to 1 |
| `Special::fQuantileUpper`<br>`Special::fQuantileUpperF32` | `f_quantile_upper` | none | A real number; for a chance, from 0 to 1 |
| `Special::binomialSf`<br>`Special::binomialSfF32` | `binomial_sf` | none | A real number; for a chance, from 0 to 1 |
| `Special::negBinomialCdf`<br>`Special::negBinomialCdfF32` | `neg_binomial_cdf` | none | A real number; for a chance, from 0 to 1 |
| `Special::log1pexp`<br>`Special::log1pexpF32`<br>`Special::log1pexpPropagate`<br>`Special::log1pexpPropagateF32`<br>`Special::log1pexpU`<br>`Special::log1pexpUF32` | `log1pexp` | none | a number |
| `Special::log1mexp`<br>`Special::log1mexpF32` | `log1mexp` | none | a number |
| `Special::logaddexp`<br>`Special::logaddexpF32` | `logaddexp` | none | a number |
| `Special::logsubexp`<br>`Special::logsubexpF32` | `logsubexp` | none | a number |
| `Special::logit`<br>`Special::logitF32`<br>`Special::logitPropagate`<br>`Special::logitPropagateF32`<br>`Special::logitU`<br>`Special::logitUF32` | `logit` | none | a number |
| `Special::expit`<br>`Special::expitF32`<br>`Special::expitPropagate`<br>`Special::expitPropagateF32`<br>`Special::expitU`<br>`Special::expitUF32` | `expit` | none | a number |
| `Special::logExpit`<br>`Special::logExpitF32` | `log_expit` | none | a number |
| `Special::xlogy`<br>`Special::xlogyF32`<br>`Special::xlogyPropagate`<br>`Special::xlogyPropagateF32`<br>`Special::xlogyU`<br>`Special::xlogyUF32` | `xlogy` | none | a number |
| `Special::xlog1py`<br>`Special::xlog1pyF32` | `xlog1py` | none | a number |
| `Special::entr`<br>`Special::entrF32` | `entr` | none | a number |
| `Special::relEntr`<br>`Special::relEntrF32` | `rel_entr` | none | a number |
| `Special::sinc`<br>`Special::sincF32`<br>`Special::sincPropagate`<br>`Special::sincPropagateF32`<br>`Special::sincU`<br>`Special::sincUF32` | `sinc` | none | a number |
| `Special::sincPi`<br>`Special::sincPiF32` | `sinc_pi` | none | a number |
| `Special::cosm1`<br>`Special::cosm1F32` | `cosm1` | none | a number |
| `Special::exprel`<br>`Special::exprelF32`<br>`Special::exprelPropagate`<br>`Special::exprelPropagateF32`<br>`Special::exprelU`<br>`Special::exprelUF32` | `exprel` | none | a number |
| `Special::powm1`<br>`Special::powm1F32` | `powm1` | none | a number |
| `Special::sqrt1pm1`<br>`Special::sqrt1pm1F32` | `sqrt1pm1` | none | a number |
| `Special::log1pmx`<br>`Special::log1pmxF32` | `log1pmx` | none | a number |
| `Special::hypot3`<br>`Special::hypot3F32` | `hypot3` | none | a number |
| `Special::logsumexp`<br>`Special::logsumexpF32` | `logsumexp` | none | a number |
| `Special::logsumexpWeighted`<br>`Special::logsumexpWeightedF32` | `logsumexp_weighted` | none | a number |
| `Special::erfi`<br>`Special::erfiF32`<br>`Special::erfiPropagate`<br>`Special::erfiPropagateF32`<br>`Special::erfiU`<br>`Special::erfiUF32` | `erfi` | none | a number |
| `Special::lnErfc`<br>`Special::lnErfcF32`<br>`Special::lnErfcPropagate`<br>`Special::lnErfcPropagateF32`<br>`Special::lnErfcU`<br>`Special::lnErfcUF32` | `ln_erfc` | none | a number |
| `Special::normalCdf`<br>`Special::normalCdfF32`<br>`Special::normalCdfPropagate`<br>`Special::normalCdfPropagateF32`<br>`Special::normalCdfU`<br>`Special::normalCdfUF32` | `normal_cdf` | none | a number |
| `Special::lnNormalCdf`<br>`Special::lnNormalCdfF32`<br>`Special::lnNormalCdfPropagate`<br>`Special::lnNormalCdfPropagateF32`<br>`Special::lnNormalCdfU`<br>`Special::lnNormalCdfUF32` | `ln_normal_cdf` | none | a number |
| `Special::normalQuantile`<br>`Special::normalQuantileF32`<br>`Special::normalQuantilePropagate`<br>`Special::normalQuantilePropagateF32`<br>`Special::normalQuantileU`<br>`Special::normalQuantileUF32` | `normal_quantile` | none | a number |
| `Special::normalQuantileUpper`<br>`Special::normalQuantileUpperF32`<br>`Special::normalQuantileUpperPropagate`<br>`Special::normalQuantileUpperPropagateF32`<br>`Special::normalQuantileUpperU`<br>`Special::normalQuantileUpperUF32` | `normal_quantile_upper` | none | a number |
| `Special::lnNormalQuantile`<br>`Special::lnNormalQuantileF32`<br>`Special::lnNormalQuantilePropagate`<br>`Special::lnNormalQuantilePropagateF32`<br>`Special::lnNormalQuantileU`<br>`Special::lnNormalQuantileUF32` | `ln_normal_quantile` | none | a number |
| `Special::binomial`<br>`Special::binomialF32`<br>`Special::binomialPropagate`<br>`Special::binomialPropagateF32`<br>`Special::binomialU`<br>`Special::binomialUF32` | `binomial` | none | a number |
| `Special::lnBinomial`<br>`Special::lnBinomialF32`<br>`Special::lnBinomialPropagate`<br>`Special::lnBinomialPropagateF32`<br>`Special::lnBinomialU`<br>`Special::lnBinomialUF32` | `ln_binomial` | none | a number |
| `Special::lnPochhammer`<br>`Special::lnPochhammerF32`<br>`Special::lnPochhammerPropagate`<br>`Special::lnPochhammerPropagateF32`<br>`Special::lnPochhammerU`<br>`Special::lnPochhammerUF32` | `ln_pochhammer` | none | a number |
| `Special::betaIncC`<br>`Special::betaIncCF32`<br>`Special::betaIncCPropagate`<br>`Special::betaIncCPropagateF32`<br>`Special::betaIncCU`<br>`Special::betaIncCUF32` | `beta_inc_c` | none | a number |
| `Special::studentTCdf`<br>`Special::studentTCdfF32`<br>`Special::studentTCdfPropagate`<br>`Special::studentTCdfPropagateF32`<br>`Special::studentTCdfU`<br>`Special::studentTCdfUF32` | `student_t_cdf` | none | a number |
| `Special::fCdf`<br>`Special::fCdfF32`<br>`Special::fCdfPropagate`<br>`Special::fCdfPropagateF32`<br>`Special::fCdfU`<br>`Special::fCdfUF32` | `f_cdf` | none | a number |
| `Special::fSf`<br>`Special::fSfF32`<br>`Special::fSfPropagate`<br>`Special::fSfPropagateF32`<br>`Special::fSfU`<br>`Special::fSfUF32` | `f_sf` | none | a number |
| `Special::binomialCdf`<br>`Special::binomialCdfF32`<br>`Special::binomialCdfPropagate`<br>`Special::binomialCdfPropagateF32`<br>`Special::binomialCdfU`<br>`Special::binomialCdfUF32` | `binomial_cdf` | none | a number |
| `Special::expintEn`<br>`Special::expintEnF32`<br>`Special::expintEnPropagate`<br>`Special::expintEnPropagateF32`<br>`Special::expintEnU`<br>`Special::expintEnUF32` | `expint_en` | none | a number |
| `Special::expintE1`<br>`Special::expintE1F32`<br>`Special::expintE1Propagate`<br>`Special::expintE1PropagateF32`<br>`Special::expintE1U`<br>`Special::expintE1UF32` | `expint_e1` | none | a number |
| `Special::polygamma`<br>`Special::polygammaF32`<br>`Special::polygammaPropagate`<br>`Special::polygammaPropagateF32`<br>`Special::polygammaU`<br>`Special::polygammaUF32` | `polygamma` | none | a number |
| `Special::hurwitzZeta`<br>`Special::hurwitzZetaF32`<br>`Special::hurwitzZetaPropagate`<br>`Special::hurwitzZetaPropagateF32`<br>`Special::hurwitzZetaU`<br>`Special::hurwitzZetaUF32` | `hurwitz_zeta` | none | a number |
| `Special::zeta`<br>`Special::zetaF32`<br>`Special::zetaPropagate`<br>`Special::zetaPropagateF32`<br>`Special::zetaU`<br>`Special::zetaUF32` | `zeta` | none | a number |
| `Special::zetac`<br>`Special::zetacF32`<br>`Special::zetacPropagate`<br>`Special::zetacPropagateF32`<br>`Special::zetacU`<br>`Special::zetacUF32` | `zetac` | none | a number |
| `Special::dilog`<br>`Special::dilogF32`<br>`Special::dilogPropagate`<br>`Special::dilogPropagateF32`<br>`Special::dilogU`<br>`Special::dilogUF32` | `dilog` | none | a number |
| `Special::dirichletEta`<br>`Special::dirichletEtaF32`<br>`Special::dirichletEtaPropagate`<br>`Special::dirichletEtaPropagateF32`<br>`Special::dirichletEtaU`<br>`Special::dirichletEtaUF32` | `dirichlet_eta` | none | a number |
| `Special::struveH0`<br>`Special::struveH0F32`<br>`Special::struveH0Propagate`<br>`Special::struveH0PropagateF32`<br>`Special::struveH0U`<br>`Special::struveH0UF32` | `struve_h0` | none | a number |
| `Special::struveH1`<br>`Special::struveH1F32`<br>`Special::struveH1Propagate`<br>`Special::struveH1PropagateF32`<br>`Special::struveH1U`<br>`Special::struveH1UF32` | `struve_h1` | none | a number |
| `Special::struveL0`<br>`Special::struveL0F32`<br>`Special::struveL0Propagate`<br>`Special::struveL0PropagateF32`<br>`Special::struveL0U`<br>`Special::struveL0UF32` | `struve_l0` | none | a number |
| `Special::struveL1`<br>`Special::struveL1F32`<br>`Special::struveL1Propagate`<br>`Special::struveL1PropagateF32`<br>`Special::struveL1U`<br>`Special::struveL1UF32` | `struve_l1` | none | a number |
| `Special::besselJ0`<br>`Special::besselJ0F32` | `bessel_j0` | `x` a real number, no unit | The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)` |
| `Special::besselJ1`<br>`Special::besselJ1F32` | `bessel_j1` | `x` a real number, no unit | The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)` |
| `Special::besselY0`<br>`Special::besselY0F32` | `bessel_y0` | `x` a real number, no unit | The value of Y |
| `Special::besselY1`<br>`Special::besselY1F32` | `bessel_y1` | `x` a real number, no unit | The value of Y |
| `Special::besselI0`<br>`Special::besselI0F32` | `bessel_i0` | `x` a real number, no unit | The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)` |
| `Special::besselI1`<br>`Special::besselI1F32` | `bessel_i1` | `x` a real number, no unit | The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)` |
| `Special::besselI0e`<br>`Special::besselI0eF32` | `bessel_i0e` | `x` a real number, no unit | The scaled value of I |
| `Special::besselI1e`<br>`Special::besselI1eF32` | `bessel_i1e` | `x` a real number, no unit | The scaled value of I |
| `Special::besselK0`<br>`Special::besselK0F32` | `bessel_k0` | `x` a real number, no unit | The value of K. `K(-n, x) = K(n, x)` |
| `Special::besselK1`<br>`Special::besselK1F32` | `bessel_k1` | `x` a real number, no unit | The value of K. `K(-n, x) = K(n, x)` |
| `Special::besselK0e`<br>`Special::besselK0eF32` | `bessel_k0e` | `x` a real number, no unit | The scaled value of K |
| `Special::besselK1e`<br>`Special::besselK1eF32` | `bessel_k1e` | `x` a real number, no unit | The scaled value of K |
| `Special::airyAi`<br>`Special::airyAiF32` | `airy_ai` | `x` a real number, no unit, finite | The value `Ai(x)` |
| `Special::airyAip`<br>`Special::airyAipF32` | `airy_aip` | `x` a real number, no unit, finite | The value `Ai'(x)` |
| `Special::airyBi`<br>`Special::airyBiF32` | `airy_bi` | `x` a real number, no unit, finite | The value `Bi(x)` |
| `Special::airyBip`<br>`Special::airyBipF32` | `airy_bip` | `x` a real number, no unit, finite | The value `Bi'(x)` |
| `Special::airyAie`<br>`Special::airyAieF32` | `airy_aie` | `x` a real number, no unit, 0 or greater, finite | The scaled value; it is near `1 / (2 sqrt(pi) x^(1/4))` for large `x` |
| `Special::airyAipe`<br>`Special::airyAipeF32` | `airy_aipe` | `x` a real number, no unit, 0 or greater, finite | The scaled value |
| `Special::airyBie`<br>`Special::airyBieF32` | `airy_bie` | `x` a real number, no unit, 0 or greater, finite | The scaled value; it is near `1 / (sqrt(pi) x^(1/4))` for large `x` |
| `Special::airyBipe`<br>`Special::airyBipeF32` | `airy_bipe` | `x` a real number, no unit, 0 or greater, finite | The scaled value |
| `Special::besselJn`<br>`Special::besselJnF32` | `bessel_jn` | `n` the order, a whole number with `-100000 <= n <= 100000`; `x` a real number, no unit, finite | The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)` |
| `Special::besselYn`<br>`Special::besselYnF32` | `bessel_yn` | `n` the order, a whole number; `x` a real number, no unit, greater than 0 | The value of Y |
| `Special::besselIn`<br>`Special::besselInF32` | `bessel_in` | `n` the order, a whole number; `x` a real number, no unit, finite | The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)` |
| `Special::besselIne`<br>`Special::besselIneF32` | `bessel_ine` | `n` the order, a whole number; `x` a real number, no unit, finite | The scaled value of I |
| `Special::besselKn`<br>`Special::besselKnF32` | `bessel_kn` | `n` the order, a whole number; `x` a real number, no unit, greater than 0 | The value of K. `K(-n, x) = K(n, x)` |
| `Special::besselKne`<br>`Special::besselKneF32` | `bessel_kne` | `n` the order, a whole number; `x` a real number, no unit, greater than 0 | The scaled value of K |
| `Special::sphericalBesselJ`<br>`Special::sphericalBesselJF32` | `spherical_bessel_j` | `n` the order, a whole number from 0 to 100000; `x` a real number, no unit, finite | The value of j |
| `Special::sphericalBesselY`<br>`Special::sphericalBesselYF32` | `spherical_bessel_y` | `n` the order, a whole number from 0 to 100000; `x` a real number, no unit, greater than 0 | The value of y |
| `Special::besselJFill`<br>`Special::besselJFillF32` | `bessel_j_fill` | `x` a real number, no unit (for the K forms it must be greater than 0); `out` a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_jn](#bessel_jn) with `n = k` |
| `Special::besselYFill`<br>`Special::besselYFillF32` | `bessel_y_fill` | `x` a real number, no unit (for the K forms it must be greater than 0); `out` a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_yn](#bessel_yn) with `n = k` |
| `Special::besselIFill`<br>`Special::besselIFillF32` | `bessel_i_fill` | `x` a real number, no unit (for the K forms it must be greater than 0); `out` a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_in](#bessel_in) with `n = k` |
| `Special::besselIeFill`<br>`Special::besselIeFillF32` | `bessel_ie_fill` | `x` a real number, no unit (for the K forms it must be greater than 0); `out` a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_ine](#bessel_ine) with `n = k` |
| `Special::besselKFill`<br>`Special::besselKFillF32` | `bessel_k_fill` | `x` a real number, no unit (for the K forms it must be greater than 0); `out` a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_kn](#bessel_kn) with `n = k` |
| `Special::besselKeFill`<br>`Special::besselKeFillF32` | `bessel_ke_fill` | `x` a real number, no unit (for the K forms it must be greater than 0); `out` a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_kne](#bessel_kne) with `n = k` |
| `Special::airy`<br>`Special::airyF32` | `airy` | `x` a real number, no unit, finite | A tuple `(Ai, Ai', Bi, Bi')` |
| `Special::airyScaled`<br>`Special::airyScaledF32` | `airy_scaled` | `x` a real number, no unit, 0 or greater, finite | A tuple of the four scaled values |
| `Special::airyAiZeros`<br>`Special::airyAiZerosF32` | `airy_ai_zeros` | `out` a slice that you give; its length is the number of zeros, at most 100000 | The slice holds the zeros in order |
| `Special::airyAipZeros`<br>`Special::airyAipZerosF32` | `airy_aip_zeros` | `out` a slice that you give; its length is the number of zeros, at most 100000 | The slice holds the zeros in order |
| `Special::airyBiZeros`<br>`Special::airyBiZerosF32` | `airy_bi_zeros` | `out` a slice that you give; its length is the number of zeros, at most 100000 | The slice holds the zeros in order |
| `Special::airyBipZeros`<br>`Special::airyBipZerosF32` | `airy_bip_zeros` | `out` a slice that you give; its length is the number of zeros, at most 100000 | The slice holds the zeros in order |
| `Special::hyp1f1`<br>`Special::hyp1f1F32`<br>`Special::hyp1f1U`<br>`Special::hyp1f1UF32` | `hyp1f1` | `a` a real number, no unit, with absolute value at most 50; `b` a real number, no unit, with absolute value from 0.001 to 100, and not within 1e-9 of 0, -1, -2, ; `x` a real number, no unit, with absolute value at most 700 | M(a, b, x), no unit |
| `Special::hyp1f1Regularized`<br>`Special::hyp1f1RegularizedF32` | `hyp1f1_regularized` | `a` a real number, no unit, with absolute value at most 50; `b` a real number, no unit, with absolute value at most 100; `x` a real number, no unit, with absolute value at most 700 | M(a, b, x) / gamma(b), no unit |
| `Special::hyperu`<br>`Special::hyperuF32`<br>`Special::hyperuU`<br>`Special::hyperuUF32` | `hyperu` | `a` a real number, no unit, with absolute value at most 30; `b` a real number, no unit, with absolute value at most 30; `x` a real number, no unit, with 0 < x <= 700 | U(a, b, x), no unit |
| `Special::lnHyp1f1`<br>`Special::lnHyp1f1F32` | `ln_hyp1f1` | none | A pair: ln|M| and the sign (1.0, -1.0, or 0.0 when M is 0 and ln|M| is minus infinity) |
| `Special::hyp2f1`<br>`Special::hyp2f1F32` | `hyp2f1` | none | The value `F(a, b; c; x)`, no unit |
| `Special::hyp2f1Regularized`<br>`Special::hyp2f1RegularizedF32` | `hyp2f1_regularized` | none | The value `F(a, b; c; x) / Gamma(c)`, no unit |
| `Special::polylog`<br>`Special::polylogF32`<br>`Special::polylogPropagate`<br>`Special::polylogPropagateF32`<br>`Special::polylogU`<br>`Special::polylogUF32` | `polylog` | `s` the order, a real number, no unit, finite (guaranteed from -10 to 30); `x` a real number, no unit, finite, at most 1 (at 1 the order must be above 1) | The value `Li_s(x)`, no unit |
| `Special::fermiDirac`<br>`Special::fermiDiracF32`<br>`Special::fermiDiracPropagate`<br>`Special::fermiDiracPropagateF32`<br>`Special::fermiDiracU`<br>`Special::fermiDiracUF32` | `fermi_dirac` | `s` the order, a real number, no unit, above -1 (guaranteed up to 30); `x` a real number, no unit, finite: the chemical potential in units of `kT` (guaranteed from -700 to 100000) | The value `F_s(x)`, no unit |
| `Special::fermiDiracMinusHalf`<br>`Special::fermiDiracMinusHalfF32` | `fermi_dirac_minus_half` | `x` a real number, no unit, finite (guaranteed from -700 to 100000) | The value `F_(-1/2)(x)`, no unit |
| `Special::fermiDiracHalf`<br>`Special::fermiDiracHalfF32` | `fermi_dirac_half` | `x` a real number, no unit, finite (guaranteed from -700 to 100000) | The value `F_(1/2)(x)`, no unit |
| `Special::fermiDiracThreeHalves`<br>`Special::fermiDiracThreeHalvesF32` | `fermi_dirac_three_halves` | `x` a real number, no unit, finite (guaranteed from -700 to 100000) | The value `F_(3/2)(x)`, no unit |
| `Special::boseEinstein`<br>`Special::boseEinsteinF32`<br>`Special::boseEinsteinPropagate`<br>`Special::boseEinsteinPropagateF32`<br>`Special::boseEinsteinU`<br>`Special::boseEinsteinUF32` | `bose_einstein` | `s` the order, a real number, no unit, above -1 (above 0 when `x = 0`); `x` a real number, no unit, at most 0 | The value `G_s(x)`, no unit |
| `Special::lambertW0`<br>`Special::lambertW0F32`<br>`Special::lambertW0U`<br>`Special::lambertW0UF32` | `lambert_w0` | `x` a real number, no unit, finite, at least `-1/e` (about -0.3679) | The value `W0(x)`, no unit |
| `Special::lambertWm1`<br>`Special::lambertWm1F32`<br>`Special::lambertWm1U`<br>`Special::lambertWm1UF32` | `lambert_wm1` | `x` a real number, no unit, finite, from `-1/e` up to but not including 0 | The value `W-1(x)`, no unit |
| `Special::wrightOmega`<br>`Special::wrightOmegaF32`<br>`Special::wrightOmegaU`<br>`Special::wrightOmegaUF32` | `wright_omega` | `x` a real number, no unit, finite | The positive value `omega(x)` |
| `Special::lambertW0Prime`<br>`Special::lambertW0PrimeF32` | `lambert_w0_prime` | `x` a real number, no unit, finite, at least `-1/e` | The slope, no unit |
| `Special::lambertWm1Prime`<br>`Special::lambertWm1PrimeF32` | `lambert_wm1_prime` | `x` a real number, no unit, finite, from `-1/e` up to but not including 0 | The slope, no unit |
| `Special::wrightOmegaPrime`<br>`Special::wrightOmegaPrimeF32` | `wright_omega_prime` | `x` a real number, no unit, finite | The slope, between 0 and 1 |
| `Special::lambertW0Branch`<br>`Special::lambertW0BranchF32` | `lambert_w0_branch` | `p` a real number, no unit, finite, at least 0 | The value `W0(p - 1/e)` |
| `Special::lambertWm1Branch`<br>`Special::lambertWm1BranchF32` | `lambert_wm1_branch` | `p` a real number, no unit, finite, from 0 up to `1/e` (that is `x <= 0`) | The value `W-1(p - 1/e)` |
| `Special::lambertW0PrimeBranch`<br>`Special::lambertW0PrimeBranchF32` | `lambert_w0_prime_branch` | `p` a real number, no unit, finite, at least 0 | The slope, no unit |
| `Special::lambertWm1PrimeBranch`<br>`Special::lambertWm1PrimeBranchF32` | `lambert_wm1_prime_branch` | `p` a real number, no unit, finite, from 0 up to `1/e` | The slope, no unit |
| `Special::faddeevaW`<br>`Special::faddeevaWF32` | `faddeeva_w` | none | The pair `(Re w, Im w)`, no unit |
| `Special::erfComplex`<br>`Special::erfComplexF32` | `erf_complex` | none | The pair `(Re, Im)`, no unit |
| `Special::erfcComplex`<br>`Special::erfcComplexF32` | `erfc_complex` | none | The pair `(Re, Im)`, no unit |
| `Special::erfiComplex`<br>`Special::erfiComplexF32` | `erfi_complex` | none | The pair `(Re, Im)`, no unit |
| `Special::voigtProfile`<br>`Special::voigtProfileF32`<br>`Special::voigtProfileU`<br>`Special::voigtProfileUF32` | `voigt_profile` | `x` the distance from the line centre, finite; `sigma` the Gaussian standard deviation, at least 0, finite; `gamma` the Lorentz half width at half maximum, at least 0, finite | The value `V` in the inverse of the unit of `x` |
| `Special::voigtProfileDx`<br>`Special::voigtProfileDxF32` | `voigt_profile_dx` | `x` the distance from the line centre, finite; `sigma` the Gaussian standard deviation, at least 0, finite; `gamma` the Lorentz half width at half maximum, at least 0, finite | The derivative, in the unit of `V` divided by the unit of `x` |
| `Special::voigtProfileDsigma`<br>`Special::voigtProfileDsigmaF32` | `voigt_profile_dsigma` | `x` the distance from the line centre, finite; `sigma` the Gaussian standard deviation, at least 0, finite; `gamma` the Lorentz half width at half maximum, at least 0, finite | The derivative, in the unit of `V` divided by the unit of `sigma` |
| `Special::voigtProfileDgamma`<br>`Special::voigtProfileDgammaF32` | `voigt_profile_dgamma` | `x` the distance from the line centre, finite; `sigma` the Gaussian standard deviation, at least 0, finite; `gamma` the Lorentz half width at half maximum, at least 0, finite | The derivative, in the unit of `V` divided by the unit of `gamma` |
| `Special::fresnelC`<br>`Special::fresnelCF32`<br>`Special::fresnelCPropagate`<br>`Special::fresnelCPropagateF32`<br>`Special::fresnelCU`<br>`Special::fresnelCUF32` | `fresnel_c` | `x` a real number, no unit | It is odd, and it goes to 1/2 for large `x` |
| `Special::fresnelS`<br>`Special::fresnelSF32`<br>`Special::fresnelSPropagate`<br>`Special::fresnelSPropagateF32`<br>`Special::fresnelSU`<br>`Special::fresnelSUF32` | `fresnel_s` | `x` a real number, no unit | It is odd, and it goes to 1/2 for large `x` |
| `Special::fresnelF`<br>`Special::fresnelFF32` | `fresnel_f` | `x` a real number, no unit | f(x) for `x` of 0 or more |
| `Special::fresnelG`<br>`Special::fresnelGF32` | `fresnel_g` | `x` a real number, no unit | g(x) for `x` of 0 or more |
| `Special::sinIntegral`<br>`Special::sinIntegralF32`<br>`Special::sinIntegralPropagate`<br>`Special::sinIntegralPropagateF32`<br>`Special::sinIntegralU`<br>`Special::sinIntegralUF32` | `sin_integral` | `x` a real number, no unit | Si(x) |
| `Special::sinIntegralSi`<br>`Special::sinIntegralSiF32` | `sin_integral_si` | `x` a real number, no unit | si(x) = Si(x) - pi/2 |
| `Special::cosIntegral`<br>`Special::cosIntegralF32`<br>`Special::cosIntegralPropagate`<br>`Special::cosIntegralPropagateF32`<br>`Special::cosIntegralU`<br>`Special::cosIntegralUF32` | `cos_integral` | `x` a real number, no unit | Ci(x), which goes to 0 for large `x` and is 0 near 0.6165 |
| `Special::cosIntegralCin`<br>`Special::cosIntegralCinF32` | `cos_integral_cin` | `x` a real number, no unit | Cin(x) |
| `Special::sinhIntegral`<br>`Special::sinhIntegralF32`<br>`Special::sinhIntegralPropagate`<br>`Special::sinhIntegralPropagateF32`<br>`Special::sinhIntegralU`<br>`Special::sinhIntegralUF32` | `sinh_integral` | `x` a real number, no unit | Shi(x) |
| `Special::coshIntegral`<br>`Special::coshIntegralF32`<br>`Special::coshIntegralPropagate`<br>`Special::coshIntegralPropagateF32`<br>`Special::coshIntegralU`<br>`Special::coshIntegralUF32` | `cosh_integral` | `x` a real number, no unit | Chi(x) = gamma + ln x + the integral of (cosh t - 1)/t from 0 to x |
| `Special::trigIntegralF`<br>`Special::trigIntegralFF32` | `trig_integral_f` | `x` a real number, no unit | f(x), which goes to 1/x for large `x` |
| `Special::trigIntegralG`<br>`Special::trigIntegralGF32` | `trig_integral_g` | `x` a real number, no unit | g(x), which goes to 1/x squared for large `x` |
| `Special::expintEin`<br>`Special::expintEinF32`<br>`Special::expintEinPropagate`<br>`Special::expintEinPropagateF32`<br>`Special::expintEinU`<br>`Special::expintEinUF32` | `expint_ein` | `x` a real number, no unit, finite | The value `Ein(x)`, no unit |
| `Special::expintEi`<br>`Special::expintEiF32`<br>`Special::expintEiPropagate`<br>`Special::expintEiPropagateF32`<br>`Special::expintEiU`<br>`Special::expintEiUF32` | `expint_ei` | `x` a real number, no unit, finite | The value `Ei(x)`, no unit |
| `Special::expintEiScaled`<br>`Special::expintEiScaledF32`<br>`Special::expintEiScaledPropagate`<br>`Special::expintEiScaledPropagateF32`<br>`Special::expintEiScaledU`<br>`Special::expintEiScaledUF32` | `expint_ei_scaled` | `x` a real number, no unit, finite | The value `e^-x Ei(x)`, no unit |
| `Special::logIntegral`<br>`Special::logIntegralF32`<br>`Special::logIntegralPropagate`<br>`Special::logIntegralPropagateF32`<br>`Special::logIntegralU`<br>`Special::logIntegralUF32` | `log_integral` | `x` a real number, no unit, finite, at least 0 | The value `li(x) = Ei(ln x)`, no unit |
| `Special::logIntegralOffset`<br>`Special::logIntegralOffsetF32`<br>`Special::logIntegralOffsetPropagate`<br>`Special::logIntegralOffsetPropagateF32`<br>`Special::logIntegralOffsetU`<br>`Special::logIntegralOffsetUF32` | `log_integral_offset` | `x` a real number, no unit, finite, at least 2 | The value of the integral of `1 / ln t` from 2 to `x`, no unit |
| `Special::fresnel`<br>`Special::fresnelF32` | `fresnel` | `x` a real number, no unit | The pair `(S, C)`, both odd in `x` |
| `Special::sinCosIntegral`<br>`Special::sinCosIntegralF32` | `sin_cos_integral` | `x` a real number, no unit | The pair `(Si, Ci)` |
| `Special::zetaComplex`<br>`Special::zetaComplexF32` | `zeta_complex` | none | The pair `(Re zeta, Im zeta)`, no unit |
| `Special::hurwitzZetaComplex`<br>`Special::hurwitzZetaComplexF32` | `hurwitz_zeta_complex` | `a` the shift, no unit, `0 < a <= 1000` | The pair `(Re, Im)`, no unit |
| `Special::riemannSiegelTheta`<br>`Special::riemannSiegelThetaF32` | `riemann_siegel_theta` | `t` height on the critical line, no unit, `|t| <= 1000000` | `theta(t)` in radians |
| `Special::hardyZ`<br>`Special::hardyZF32` | `hardy_z` | `t` height on the critical line, no unit, `|t| <= 1000000` | `Z(t)`, no unit |
| `Special::gramPoint`<br>`Special::gramPointF32` | `gram_point` | `n` the index, no unit, `-1 <= n <= 10001` | The height `g_n`, no unit |
| `Special::zetaZero`<br>`Special::zetaZeroF32` | `zeta_zero` | `n` the number of the zero, no unit, `1 <= n <= 10000` | The height `t` of the zero `1/2 + i t` |
| `Special::stieltjesGamma`<br>`Special::stieltjesGammaF32` | `stieltjes_gamma` | `k` the index, no unit, `0 <= k <= 20` | `gamma_k`, no unit |
| `Special::dirichletL`<br>`Special::dirichletLF32` | `dirichlet_l` | `chi` a `DirichletCharacter::new(q, n)` with the label of Conrey, `1 <= q <= 1000`, `gcd(n, q) = 1` | The pair `(Re L, Im L)`, no unit |
| `Special::dirichletCharacterValue`<br>`Special::dirichletCharacterValueF32` | `dirichlet_character_value` | none | a number |
| `Special::dirichletCharacterInfo` | `dirichlet_character_info` | none | a number |
| `Special::besselJNu`<br>`Special::besselJNuF32`<br>`Special::besselJNuU`<br>`Special::besselJNuUF32` | `bessel_j_nu` | `nu` the order, a real number, no unit, `|nu| <= 200`; `x` a real number, no unit, from 0 to 100000 | J_nu(x) |
| `Special::besselYNu`<br>`Special::besselYNuF32`<br>`Special::besselYNuU`<br>`Special::besselYNuUF32` | `bessel_y_nu` | `nu` the order, a real number, no unit, `|nu| <= 200`; `x` a real number, no unit, from 0 to 100000 | Y_nu(x) |
| `Special::besselINu`<br>`Special::besselINuF32`<br>`Special::besselINuU`<br>`Special::besselINuUF32` | `bessel_i_nu` | `nu` the order, a real number, no unit, `|nu| <= 200`; `x` a real number, no unit, from 0 to 100000 | I_nu(x); for the pair, a tuple of two numbers |
| `Special::besselKNu`<br>`Special::besselKNuF32`<br>`Special::besselKNuU`<br>`Special::besselKNuUF32` | `bessel_k_nu` | `nu` the order, a real number, no unit, `|nu| <= 200`; `x` a real number, no unit, from 0 to 100000 | K_nu(x); for the pair, a tuple of two numbers |
| `Special::besselINuScaled`<br>`Special::besselINuScaledF32`<br>`Special::besselINuScaledU`<br>`Special::besselINuScaledUF32` | `bessel_i_nu_scaled` | `nu` the order, a real number, no unit, `|nu| <= 200`; `x` a real number, no unit, from 0 to 100000 | exp(-x) I_nu(x); for the pair, a tuple of two numbers |
| `Special::besselKNuScaled`<br>`Special::besselKNuScaledF32`<br>`Special::besselKNuScaledU`<br>`Special::besselKNuScaledUF32` | `bessel_k_nu_scaled` | `nu` the order, a real number, no unit, `|nu| <= 200`; `x` a real number, no unit, from 0 to 100000 | exp(x) K_nu(x); for the pair, a tuple of two numbers |
| `Special::besselJyNu`<br>`Special::besselJyNuF32` | `bessel_jy_nu` | `nu` the order, a real number, no unit, `|nu| <= 200`; `x` a real number, no unit, from 0 to 100000 | The pair `(J_nu(x), Y_nu(x))` |
| `Special::besselIkNu`<br>`Special::besselIkNuF32` | `bessel_ik_nu` | `nu` the order, a real number, no unit, `|nu| <= 200`; `x` a real number, no unit, from 0 to 100000 | (I_nu(x), K_nu(x)); for the pair, a tuple of two numbers |
| `Special::besselJZero`<br>`Special::besselJZeroF32` | `bessel_j_zero` | `n` the order, a whole number from 0 to 100; `k` the index of the zero, from 1 to 1000 | A real number, no unit (the zero, as the argument `x` of the Bessel function) |
| `Special::besselYZero`<br>`Special::besselYZeroF32` | `bessel_y_zero` | `n` the order, a whole number from 0 to 100; `k` the index of the zero, from 1 to 1000 | A real number, no unit (the zero, as the argument `x` of the Bessel function) |
| `Special::besselJPrimeZero`<br>`Special::besselJPrimeZeroF32` | `bessel_j_prime_zero` | `n` the order, a whole number from 0 to 100; `k` the index of the zero, from 1 to 1000 | A real number, no unit (the zero, as the argument `x` of the Bessel function) |
| `Special::besselJZeros`<br>`Special::besselJZerosF32` | `bessel_j_zeros` | `n` the order, a whole number from 0 to 100; `out` the slice to fill; its length (at most 1000) is the number of zeros | Nothing; the slice `out` holds the first zeros in rising order |
| `Batch::functionId` | `function_id` | `name`: the name of a table function | the number of the function |
| `Batch::count` | `function_count` | none | the number of table functions |
| `Batch::arity` | `function_arity` | `function`: the number of a table function | the number of inputs |
| `Batch::name` | `function_name` | `function`: the number of a table function | the name, text |
| `Batch::call` | `call_batch` | `function`: a name or a number; `columns`: one list of numbers for each input, no unit | a value and a status for each row, no unit |
| not in this package: It needs a C structure with pointers. Use Batch::call and make the statistics in PHP. | `call_batch_stats` | none | a number |
| not in this package: It works on a C structure that PHP does not hold. Make the summary in PHP. | `summary_init` | none | a number |
| not in this package: It works on a C structure that PHP does not hold. Make the summary in PHP. | `summary_values_get` | none | a number |
| not in this package: It works on a C structure that PHP does not hold. Make the summary in PHP. | `summary_merge` | none | a number |
| not in this package: It works on C structures with pointers. Make the statistics in PHP. | `bulk_stats_merge` | none | a number |
| `Meta::noteText` | `note_text` | `note`: a note number, no unit | the text of the note |

### Details of each function

### beta

**In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

### lnBeta

**In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

### betaIncInv

**In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

### erf

**In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

### erfc

**In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

### erfInv

**In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

### erfcInv

**In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

### dawson

**In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

### erfcx

**In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

### gamma

**In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

### gammaSign

**In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

### lnGamma

**In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

### gammaPInv

**In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

### gammaQInv

**In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

### gammaRatio

**In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

### pochhammer

**In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

### betaInc

**In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

### gammaP

**In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

### gammaQ

**In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

### digamma

**In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

### trigamma

**In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
<!-- functions:begin -->
## Functions

| PHP call | C function | Inputs (with unit) | Result (with unit) |
| --- | --- | --- | --- |
| `Meta::errorKind` | `error_kind` | none | a number |
| `Meta::errorKindName` | `error_kind_name` | none | a number |
| `Meta::version` | `version` | none | a number |
| `Special::gamma`<br>`Special::gammaF32`<br>`Special::gammaPropagate`<br>`Special::gammaPropagateF32`<br>`Special::gammaU`<br>`Special::gammaUF32` | `gamma` | `x` a real number, no unit | The value of gamma at `x` |
| `Special::lnGamma`<br>`Special::lnGammaF32`<br>`Special::lnGammaPropagate`<br>`Special::lnGammaPropagateF32`<br>`Special::lnGammaU`<br>`Special::lnGammaUF32` | `ln_gamma` | `x` a real number, no unit | The value of ln(|gamma(x)|) |
| `Special::gammaSign`<br>`Special::gammaSignF32` | `gamma_sign` | `x` a real number, no unit | `1` if gamma(x) is positive, `-1` if it is negative |
| `Special::digamma`<br>`Special::digammaF32`<br>`Special::digammaPropagate`<br>`Special::digammaPropagateF32`<br>`Special::digammaU`<br>`Special::digammaUF32` | `digamma` | `x` a real number, no unit | The value of digamma at `x` |
| `Special::trigamma`<br>`Special::trigammaF32`<br>`Special::trigammaPropagate`<br>`Special::trigammaPropagateF32`<br>`Special::trigammaU`<br>`Special::trigammaUF32` | `trigamma` | `x` a real number, no unit | The value of trigamma at `x` |
| `Special::erf`<br>`Special::erfF32`<br>`Special::erfPropagate`<br>`Special::erfPropagateF32`<br>`Special::erfU`<br>`Special::erfUF32` | `erf` | `x` a real number, no unit | A value from -1 to 1 |
| `Special::erfc`<br>`Special::erfcF32`<br>`Special::erfcPropagate`<br>`Special::erfcPropagateF32`<br>`Special::erfcU`<br>`Special::erfcUF32` | `erfc` | `x` a real number, no unit | A value from 0 to 2 |
| `Special::erfcx`<br>`Special::erfcxF32`<br>`Special::erfcxPropagate`<br>`Special::erfcxPropagateF32`<br>`Special::erfcxU`<br>`Special::erfcxUF32` | `erfcx` | `x` a real number, no unit | A positive value |
| `Special::dawson`<br>`Special::dawsonF32`<br>`Special::dawsonPropagate`<br>`Special::dawsonPropagateF32`<br>`Special::dawsonU`<br>`Special::dawsonUF32` | `dawson` | `x` a real number, no unit | The value of Dawson's integral |
| `Special::erfInv`<br>`Special::erfInvF32`<br>`Special::erfInvPropagate`<br>`Special::erfInvPropagateF32`<br>`Special::erfInvU`<br>`Special::erfInvUF32` | `erf_inv` | `p` a value of the error function, no unit | The `x` with `erf(x) = p` |
| `Special::erfcInv`<br>`Special::erfcInvF32`<br>`Special::erfcInvPropagate`<br>`Special::erfcInvPropagateF32`<br>`Special::erfcInvU`<br>`Special::erfcInvUF32` | `erfc_inv` | `q` a value of the complementary error function, no unit | The `x` with `erfc(x) = q` |
| `Special::beta`<br>`Special::betaF32`<br>`Special::betaPropagate`<br>`Special::betaPropagateF32`<br>`Special::betaU`<br>`Special::betaUF32` | `beta` | `a` shape, no unit; `b` shape, no unit | The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b) |
| `Special::lnBeta`<br>`Special::lnBetaF32`<br>`Special::lnBetaPropagate`<br>`Special::lnBetaPropagateF32`<br>`Special::lnBetaU`<br>`Special::lnBetaUF32` | `ln_beta` | `a` shape, no unit; `b` shape, no unit | The value of ln(beta(a, b)) |
| `Special::gammaRatio`<br>`Special::gammaRatioF32`<br>`Special::gammaRatioPropagate`<br>`Special::gammaRatioPropagateF32`<br>`Special::gammaRatioU`<br>`Special::gammaRatioUF32` | `gamma_ratio` | `a` no unit; `b` no unit | The value of gamma(a) / gamma(b) |
| `Special::pochhammer`<br>`Special::pochhammerF32`<br>`Special::pochhammerPropagate`<br>`Special::pochhammerPropagateF32`<br>`Special::pochhammerU`<br>`Special::pochhammerUF32` | `pochhammer` | `x` start of the product, no unit; `n` count of factors, no unit | The value of gamma(x + n) / gamma(x) |
| `Special::gammaP`<br>`Special::gammaPF32`<br>`Special::gammaPPropagate`<br>`Special::gammaPPropagateF32`<br>`Special::gammaPU`<br>`Special::gammaPUF32` | `gamma_p` | `a` shape, no unit; `x` upper limit, no unit | A value from 0 to 1 (the regularized lower incomplete gamma function) |
| `Special::gammaQ`<br>`Special::gammaQF32`<br>`Special::gammaQPropagate`<br>`Special::gammaQPropagateF32`<br>`Special::gammaQU`<br>`Special::gammaQUF32` | `gamma_q` | `a` shape, no unit; `x` lower limit, no unit | A value from 0 to 1 |
| `Special::gammaPInv`<br>`Special::gammaPInvF32`<br>`Special::gammaPInvPropagate`<br>`Special::gammaPInvPropagateF32`<br>`Special::gammaPInvU`<br>`Special::gammaPInvUF32` | `gamma_p_inv` | `a` shape, no unit; `p` a chance, no unit | The `x` with `gamma_p(a, x) = p` |
| `Special::gammaQInv`<br>`Special::gammaQInvF32`<br>`Special::gammaQInvPropagate`<br>`Special::gammaQInvPropagateF32`<br>`Special::gammaQInvU`<br>`Special::gammaQInvUF32` | `gamma_q_inv` | `a` shape, no unit; `q` a chance, no unit | The `x` with `gamma_q(a, x) = q` |
| `Special::betaInc`<br>`Special::betaIncF32`<br>`Special::betaIncPropagate`<br>`Special::betaIncPropagateF32`<br>`Special::betaIncU`<br>`Special::betaIncUF32` | `beta_inc` | `a` shape, no unit; `b` shape, no unit; `x` upper limit, no unit | A value from 0 to 1 (the regularized incomplete beta function) |
| `Special::betaIncInv`<br>`Special::betaIncInvF32`<br>`Special::betaIncInvPropagate`<br>`Special::betaIncInvPropagateF32`<br>`Special::betaIncInvU`<br>`Special::betaIncInvUF32` | `beta_inc_inv` | `a` shape, no unit; `b` shape, no unit; `p` a chance, no unit | The `x` from 0 to 1 with `beta_inc(a, b, x) = p` |
| `Special::chi2Cdf`<br>`Special::chi2CdfF32` | `chi2_cdf` | none | A real number; for a chance, from 0 to 1 |
| `Special::chi2Sf`<br>`Special::chi2SfF32` | `chi2_sf` | none | A real number; for a chance, from 0 to 1 |
| `Special::chiSquareQuantile`<br>`Special::chiSquareQuantileF32` | `chi_square_quantile` | none | A real number; for a chance, from 0 to 1 |
| `Special::chiSquareQuantileUpper`<br>`Special::chiSquareQuantileUpperF32` | `chi_square_quantile_upper` | none | A real number; for a chance, from 0 to 1 |
| `Special::poissonCdf`<br>`Special::poissonCdfF32` | `poisson_cdf` | none | A real number; for a chance, from 0 to 1 |
| `Special::poissonSf`<br>`Special::poissonSfF32` | `poisson_sf` | none | A real number; for a chance, from 0 to 1 |
| `Special::studentTSf`<br>`Special::studentTSfF32` | `student_t_sf` | none | A real number; for a chance, from 0 to 1 |
| `Special::studentTPpf`<br>`Special::studentTPpfF32` | `student_t_ppf` | none | A real number; for a chance, from 0 to 1 |
| `Special::studentTTwoSidedQuantile`<br>`Special::studentTTwoSidedQuantileF32` | `student_t_two_sided_quantile` | none | A real number; for a chance, from 0 to 1 |
| `Special::gammaDistCdf`<br>`Special::gammaDistCdfF32` | `gamma_dist_cdf` | none | A real number; for a chance, from 0 to 1 |
| `Special::gammaDistSf`<br>`Special::gammaDistSfF32` | `gamma_dist_sf` | none | A real number; for a chance, from 0 to 1 |
| `Special::gammaDistQuantile`<br>`Special::gammaDistQuantileF32` | `gamma_dist_quantile` | none | A real number; for a chance, from 0 to 1 |
| `Special::fQuantile`<br>`Special::fQuantileF32` | `f_quantile` | none | A real number; for a chance, from 0 to 1 |
| `Special::fQuantileUpper`<br>`Special::fQuantileUpperF32` | `f_quantile_upper` | none | A real number; for a chance, from 0 to 1 |
| `Special::binomialSf`<br>`Special::binomialSfF32` | `binomial_sf` | none | A real number; for a chance, from 0 to 1 |
| `Special::negBinomialCdf`<br>`Special::negBinomialCdfF32` | `neg_binomial_cdf` | none | A real number; for a chance, from 0 to 1 |
| `Special::log1pexp`<br>`Special::log1pexpF32`<br>`Special::log1pexpPropagate`<br>`Special::log1pexpPropagateF32`<br>`Special::log1pexpU`<br>`Special::log1pexpUF32` | `log1pexp` | none | a number |
| `Special::log1mexp`<br>`Special::log1mexpF32` | `log1mexp` | none | a number |
| `Special::logaddexp`<br>`Special::logaddexpF32` | `logaddexp` | none | a number |
| `Special::logsubexp`<br>`Special::logsubexpF32` | `logsubexp` | none | a number |
| `Special::logit`<br>`Special::logitF32`<br>`Special::logitPropagate`<br>`Special::logitPropagateF32`<br>`Special::logitU`<br>`Special::logitUF32` | `logit` | none | a number |
| `Special::expit`<br>`Special::expitF32`<br>`Special::expitPropagate`<br>`Special::expitPropagateF32`<br>`Special::expitU`<br>`Special::expitUF32` | `expit` | none | a number |
| `Special::logExpit`<br>`Special::logExpitF32` | `log_expit` | none | a number |
| `Special::xlogy`<br>`Special::xlogyF32`<br>`Special::xlogyPropagate`<br>`Special::xlogyPropagateF32`<br>`Special::xlogyU`<br>`Special::xlogyUF32` | `xlogy` | none | a number |
| `Special::xlog1py`<br>`Special::xlog1pyF32` | `xlog1py` | none | a number |
| `Special::entr`<br>`Special::entrF32` | `entr` | none | a number |
| `Special::relEntr`<br>`Special::relEntrF32` | `rel_entr` | none | a number |
| `Special::sinc`<br>`Special::sincF32`<br>`Special::sincPropagate`<br>`Special::sincPropagateF32`<br>`Special::sincU`<br>`Special::sincUF32` | `sinc` | none | a number |
| `Special::sincPi`<br>`Special::sincPiF32` | `sinc_pi` | none | a number |
| `Special::cosm1`<br>`Special::cosm1F32` | `cosm1` | none | a number |
| `Special::exprel`<br>`Special::exprelF32`<br>`Special::exprelPropagate`<br>`Special::exprelPropagateF32`<br>`Special::exprelU`<br>`Special::exprelUF32` | `exprel` | none | a number |
| `Special::powm1`<br>`Special::powm1F32` | `powm1` | none | a number |
| `Special::sqrt1pm1`<br>`Special::sqrt1pm1F32` | `sqrt1pm1` | none | a number |
| `Special::log1pmx`<br>`Special::log1pmxF32` | `log1pmx` | none | a number |
| `Special::hypot3`<br>`Special::hypot3F32` | `hypot3` | none | a number |
| `Special::logsumexp`<br>`Special::logsumexpF32` | `logsumexp` | none | a number |
| `Special::logsumexpWeighted`<br>`Special::logsumexpWeightedF32` | `logsumexp_weighted` | none | a number |
| `Special::erfi`<br>`Special::erfiF32`<br>`Special::erfiPropagate`<br>`Special::erfiPropagateF32`<br>`Special::erfiU`<br>`Special::erfiUF32` | `erfi` | none | a number |
| `Special::lnErfc`<br>`Special::lnErfcF32`<br>`Special::lnErfcPropagate`<br>`Special::lnErfcPropagateF32`<br>`Special::lnErfcU`<br>`Special::lnErfcUF32` | `ln_erfc` | none | a number |
| `Special::normalCdf`<br>`Special::normalCdfF32`<br>`Special::normalCdfPropagate`<br>`Special::normalCdfPropagateF32`<br>`Special::normalCdfU`<br>`Special::normalCdfUF32` | `normal_cdf` | none | a number |
| `Special::lnNormalCdf`<br>`Special::lnNormalCdfF32`<br>`Special::lnNormalCdfPropagate`<br>`Special::lnNormalCdfPropagateF32`<br>`Special::lnNormalCdfU`<br>`Special::lnNormalCdfUF32` | `ln_normal_cdf` | none | a number |
| `Special::normalQuantile`<br>`Special::normalQuantileF32`<br>`Special::normalQuantilePropagate`<br>`Special::normalQuantilePropagateF32`<br>`Special::normalQuantileU`<br>`Special::normalQuantileUF32` | `normal_quantile` | none | a number |
| `Special::normalQuantileUpper`<br>`Special::normalQuantileUpperF32`<br>`Special::normalQuantileUpperPropagate`<br>`Special::normalQuantileUpperPropagateF32`<br>`Special::normalQuantileUpperU`<br>`Special::normalQuantileUpperUF32` | `normal_quantile_upper` | none | a number |
| `Special::lnNormalQuantile`<br>`Special::lnNormalQuantileF32`<br>`Special::lnNormalQuantilePropagate`<br>`Special::lnNormalQuantilePropagateF32`<br>`Special::lnNormalQuantileU`<br>`Special::lnNormalQuantileUF32` | `ln_normal_quantile` | none | a number |
| `Special::binomial`<br>`Special::binomialF32`<br>`Special::binomialPropagate`<br>`Special::binomialPropagateF32`<br>`Special::binomialU`<br>`Special::binomialUF32` | `binomial` | none | a number |
| `Special::lnBinomial`<br>`Special::lnBinomialF32`<br>`Special::lnBinomialPropagate`<br>`Special::lnBinomialPropagateF32`<br>`Special::lnBinomialU`<br>`Special::lnBinomialUF32` | `ln_binomial` | none | a number |
| `Special::lnPochhammer`<br>`Special::lnPochhammerF32`<br>`Special::lnPochhammerPropagate`<br>`Special::lnPochhammerPropagateF32`<br>`Special::lnPochhammerU`<br>`Special::lnPochhammerUF32` | `ln_pochhammer` | none | a number |
| `Special::betaIncC`<br>`Special::betaIncCF32`<br>`Special::betaIncCPropagate`<br>`Special::betaIncCPropagateF32`<br>`Special::betaIncCU`<br>`Special::betaIncCUF32` | `beta_inc_c` | none | a number |
| `Special::studentTCdf`<br>`Special::studentTCdfF32`<br>`Special::studentTCdfPropagate`<br>`Special::studentTCdfPropagateF32`<br>`Special::studentTCdfU`<br>`Special::studentTCdfUF32` | `student_t_cdf` | none | a number |
| `Special::fCdf`<br>`Special::fCdfF32`<br>`Special::fCdfPropagate`<br>`Special::fCdfPropagateF32`<br>`Special::fCdfU`<br>`Special::fCdfUF32` | `f_cdf` | none | a number |
| `Special::fSf`<br>`Special::fSfF32`<br>`Special::fSfPropagate`<br>`Special::fSfPropagateF32`<br>`Special::fSfU`<br>`Special::fSfUF32` | `f_sf` | none | a number |
| `Special::binomialCdf`<br>`Special::binomialCdfF32`<br>`Special::binomialCdfPropagate`<br>`Special::binomialCdfPropagateF32`<br>`Special::binomialCdfU`<br>`Special::binomialCdfUF32` | `binomial_cdf` | none | a number |
| `Special::expintEn`<br>`Special::expintEnF32`<br>`Special::expintEnPropagate`<br>`Special::expintEnPropagateF32`<br>`Special::expintEnU`<br>`Special::expintEnUF32` | `expint_en` | none | a number |
| `Special::expintE1`<br>`Special::expintE1F32`<br>`Special::expintE1Propagate`<br>`Special::expintE1PropagateF32`<br>`Special::expintE1U`<br>`Special::expintE1UF32` | `expint_e1` | none | a number |
| `Special::polygamma`<br>`Special::polygammaF32`<br>`Special::polygammaPropagate`<br>`Special::polygammaPropagateF32`<br>`Special::polygammaU`<br>`Special::polygammaUF32` | `polygamma` | none | a number |
| `Special::hurwitzZeta`<br>`Special::hurwitzZetaF32`<br>`Special::hurwitzZetaPropagate`<br>`Special::hurwitzZetaPropagateF32`<br>`Special::hurwitzZetaU`<br>`Special::hurwitzZetaUF32` | `hurwitz_zeta` | none | a number |
| `Special::zeta`<br>`Special::zetaF32`<br>`Special::zetaPropagate`<br>`Special::zetaPropagateF32`<br>`Special::zetaU`<br>`Special::zetaUF32` | `zeta` | none | a number |
| `Special::zetac`<br>`Special::zetacF32`<br>`Special::zetacPropagate`<br>`Special::zetacPropagateF32`<br>`Special::zetacU`<br>`Special::zetacUF32` | `zetac` | none | a number |
| `Special::dilog`<br>`Special::dilogF32`<br>`Special::dilogPropagate`<br>`Special::dilogPropagateF32`<br>`Special::dilogU`<br>`Special::dilogUF32` | `dilog` | none | a number |
| `Special::dirichletEta`<br>`Special::dirichletEtaF32`<br>`Special::dirichletEtaPropagate`<br>`Special::dirichletEtaPropagateF32`<br>`Special::dirichletEtaU`<br>`Special::dirichletEtaUF32` | `dirichlet_eta` | none | a number |
| `Special::struveH0`<br>`Special::struveH0F32`<br>`Special::struveH0Propagate`<br>`Special::struveH0PropagateF32`<br>`Special::struveH0U`<br>`Special::struveH0UF32` | `struve_h0` | none | a number |
| `Special::struveH1`<br>`Special::struveH1F32`<br>`Special::struveH1Propagate`<br>`Special::struveH1PropagateF32`<br>`Special::struveH1U`<br>`Special::struveH1UF32` | `struve_h1` | none | a number |
| `Special::struveL0`<br>`Special::struveL0F32`<br>`Special::struveL0Propagate`<br>`Special::struveL0PropagateF32`<br>`Special::struveL0U`<br>`Special::struveL0UF32` | `struve_l0` | none | a number |
| `Special::struveL1`<br>`Special::struveL1F32`<br>`Special::struveL1Propagate`<br>`Special::struveL1PropagateF32`<br>`Special::struveL1U`<br>`Special::struveL1UF32` | `struve_l1` | none | a number |
| `Special::besselJ0`<br>`Special::besselJ0F32` | `bessel_j0` | `x` a real number, no unit | The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)` |
| `Special::besselJ1`<br>`Special::besselJ1F32` | `bessel_j1` | `x` a real number, no unit | The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)` |
| `Special::besselY0`<br>`Special::besselY0F32` | `bessel_y0` | `x` a real number, no unit | The value of Y |
| `Special::besselY1`<br>`Special::besselY1F32` | `bessel_y1` | `x` a real number, no unit | The value of Y |
| `Special::besselI0`<br>`Special::besselI0F32` | `bessel_i0` | `x` a real number, no unit | The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)` |
| `Special::besselI1`<br>`Special::besselI1F32` | `bessel_i1` | `x` a real number, no unit | The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)` |
| `Special::besselI0e`<br>`Special::besselI0eF32` | `bessel_i0e` | `x` a real number, no unit | The scaled value of I |
| `Special::besselI1e`<br>`Special::besselI1eF32` | `bessel_i1e` | `x` a real number, no unit | The scaled value of I |
| `Special::besselK0`<br>`Special::besselK0F32` | `bessel_k0` | `x` a real number, no unit | The value of K. `K(-n, x) = K(n, x)` |
| `Special::besselK1`<br>`Special::besselK1F32` | `bessel_k1` | `x` a real number, no unit | The value of K. `K(-n, x) = K(n, x)` |
| `Special::besselK0e`<br>`Special::besselK0eF32` | `bessel_k0e` | `x` a real number, no unit | The scaled value of K |
| `Special::besselK1e`<br>`Special::besselK1eF32` | `bessel_k1e` | `x` a real number, no unit | The scaled value of K |
| `Special::airyAi`<br>`Special::airyAiF32` | `airy_ai` | `x` a real number, no unit, finite | The value `Ai(x)` |
| `Special::airyAip`<br>`Special::airyAipF32` | `airy_aip` | `x` a real number, no unit, finite | The value `Ai'(x)` |
| `Special::airyBi`<br>`Special::airyBiF32` | `airy_bi` | `x` a real number, no unit, finite | The value `Bi(x)` |
| `Special::airyBip`<br>`Special::airyBipF32` | `airy_bip` | `x` a real number, no unit, finite | The value `Bi'(x)` |
| `Special::airyAie`<br>`Special::airyAieF32` | `airy_aie` | `x` a real number, no unit, 0 or greater, finite | The scaled value; it is near `1 / (2 sqrt(pi) x^(1/4))` for large `x` |
| `Special::airyAipe`<br>`Special::airyAipeF32` | `airy_aipe` | `x` a real number, no unit, 0 or greater, finite | The scaled value |
| `Special::airyBie`<br>`Special::airyBieF32` | `airy_bie` | `x` a real number, no unit, 0 or greater, finite | The scaled value; it is near `1 / (sqrt(pi) x^(1/4))` for large `x` |
| `Special::airyBipe`<br>`Special::airyBipeF32` | `airy_bipe` | `x` a real number, no unit, 0 or greater, finite | The scaled value |
| `Special::besselJn`<br>`Special::besselJnF32` | `bessel_jn` | `n` the order, a whole number with `-100000 <= n <= 100000`; `x` a real number, no unit, finite | The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)` |
| `Special::besselYn`<br>`Special::besselYnF32` | `bessel_yn` | `n` the order, a whole number; `x` a real number, no unit, greater than 0 | The value of Y |
| `Special::besselIn`<br>`Special::besselInF32` | `bessel_in` | `n` the order, a whole number; `x` a real number, no unit, finite | The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)` |
| `Special::besselIne`<br>`Special::besselIneF32` | `bessel_ine` | `n` the order, a whole number; `x` a real number, no unit, finite | The scaled value of I |
| `Special::besselKn`<br>`Special::besselKnF32` | `bessel_kn` | `n` the order, a whole number; `x` a real number, no unit, greater than 0 | The value of K. `K(-n, x) = K(n, x)` |
| `Special::besselKne`<br>`Special::besselKneF32` | `bessel_kne` | `n` the order, a whole number; `x` a real number, no unit, greater than 0 | The scaled value of K |
| `Special::sphericalBesselJ`<br>`Special::sphericalBesselJF32` | `spherical_bessel_j` | `n` the order, a whole number from 0 to 100000; `x` a real number, no unit, finite | The value of j |
| `Special::sphericalBesselY`<br>`Special::sphericalBesselYF32` | `spherical_bessel_y` | `n` the order, a whole number from 0 to 100000; `x` a real number, no unit, greater than 0 | The value of y |
| `Special::besselJFill`<br>`Special::besselJFillF32` | `bessel_j_fill` | `x` a real number, no unit (for the K forms it must be greater than 0); `out` a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_jn](#bessel_jn) with `n = k` |
| `Special::besselYFill`<br>`Special::besselYFillF32` | `bessel_y_fill` | `x` a real number, no unit (for the K forms it must be greater than 0); `out` a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_yn](#bessel_yn) with `n = k` |
| `Special::besselIFill`<br>`Special::besselIFillF32` | `bessel_i_fill` | `x` a real number, no unit (for the K forms it must be greater than 0); `out` a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_in](#bessel_in) with `n = k` |
| `Special::besselIeFill`<br>`Special::besselIeFillF32` | `bessel_ie_fill` | `x` a real number, no unit (for the K forms it must be greater than 0); `out` a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_ine](#bessel_ine) with `n = k` |
| `Special::besselKFill`<br>`Special::besselKFillF32` | `bessel_k_fill` | `x` a real number, no unit (for the K forms it must be greater than 0); `out` a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_kn](#bessel_kn) with `n = k` |
| `Special::besselKeFill`<br>`Special::besselKeFillF32` | `bessel_ke_fill` | `x` a real number, no unit (for the K forms it must be greater than 0); `out` a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_kne](#bessel_kne) with `n = k` |
| `Special::airy`<br>`Special::airyF32` | `airy` | `x` a real number, no unit, finite | A tuple `(Ai, Ai', Bi, Bi')` |
| `Special::airyScaled`<br>`Special::airyScaledF32` | `airy_scaled` | `x` a real number, no unit, 0 or greater, finite | A tuple of the four scaled values |
| `Special::airyAiZeros`<br>`Special::airyAiZerosF32` | `airy_ai_zeros` | `out` a slice that you give; its length is the number of zeros, at most 100000 | The slice holds the zeros in order |
| `Special::airyAipZeros`<br>`Special::airyAipZerosF32` | `airy_aip_zeros` | `out` a slice that you give; its length is the number of zeros, at most 100000 | The slice holds the zeros in order |
| `Special::airyBiZeros`<br>`Special::airyBiZerosF32` | `airy_bi_zeros` | `out` a slice that you give; its length is the number of zeros, at most 100000 | The slice holds the zeros in order |
| `Special::airyBipZeros`<br>`Special::airyBipZerosF32` | `airy_bip_zeros` | `out` a slice that you give; its length is the number of zeros, at most 100000 | The slice holds the zeros in order |
| `Special::hyp1f1`<br>`Special::hyp1f1F32`<br>`Special::hyp1f1U`<br>`Special::hyp1f1UF32` | `hyp1f1` | `a` a real number, no unit, with absolute value at most 50; `b` a real number, no unit, with absolute value from 0.001 to 100, and not within 1e-9 of 0, -1, -2, ; `x` a real number, no unit, with absolute value at most 700 | M(a, b, x), no unit |
| `Special::hyp1f1Regularized`<br>`Special::hyp1f1RegularizedF32` | `hyp1f1_regularized` | `a` a real number, no unit, with absolute value at most 50; `b` a real number, no unit, with absolute value at most 100; `x` a real number, no unit, with absolute value at most 700 | M(a, b, x) / gamma(b), no unit |
| `Special::hyperu`<br>`Special::hyperuF32`<br>`Special::hyperuU`<br>`Special::hyperuUF32` | `hyperu` | `a` a real number, no unit, with absolute value at most 30; `b` a real number, no unit, with absolute value at most 30; `x` a real number, no unit, with 0 < x <= 700 | U(a, b, x), no unit |
| `Special::lnHyp1f1`<br>`Special::lnHyp1f1F32` | `ln_hyp1f1` | none | A pair: ln|M| and the sign (1.0, -1.0, or 0.0 when M is 0 and ln|M| is minus infinity) |
| `Special::hyp2f1`<br>`Special::hyp2f1F32` | `hyp2f1` | none | The value `F(a, b; c; x)`, no unit |
| `Special::hyp2f1Regularized`<br>`Special::hyp2f1RegularizedF32` | `hyp2f1_regularized` | none | The value `F(a, b; c; x) / Gamma(c)`, no unit |
| `Special::polylog`<br>`Special::polylogF32`<br>`Special::polylogPropagate`<br>`Special::polylogPropagateF32`<br>`Special::polylogU`<br>`Special::polylogUF32` | `polylog` | `s` the order, a real number, no unit, finite (guaranteed from -10 to 30); `x` a real number, no unit, finite, at most 1 (at 1 the order must be above 1) | The value `Li_s(x)`, no unit |
| `Special::fermiDirac`<br>`Special::fermiDiracF32`<br>`Special::fermiDiracPropagate`<br>`Special::fermiDiracPropagateF32`<br>`Special::fermiDiracU`<br>`Special::fermiDiracUF32` | `fermi_dirac` | `s` the order, a real number, no unit, above -1 (guaranteed up to 30); `x` a real number, no unit, finite: the chemical potential in units of `kT` (guaranteed from -700 to 100000) | The value `F_s(x)`, no unit |
| `Special::fermiDiracMinusHalf`<br>`Special::fermiDiracMinusHalfF32` | `fermi_dirac_minus_half` | `x` a real number, no unit, finite (guaranteed from -700 to 100000) | The value `F_(-1/2)(x)`, no unit |
| `Special::fermiDiracHalf`<br>`Special::fermiDiracHalfF32` | `fermi_dirac_half` | `x` a real number, no unit, finite (guaranteed from -700 to 100000) | The value `F_(1/2)(x)`, no unit |
| `Special::fermiDiracThreeHalves`<br>`Special::fermiDiracThreeHalvesF32` | `fermi_dirac_three_halves` | `x` a real number, no unit, finite (guaranteed from -700 to 100000) | The value `F_(3/2)(x)`, no unit |
| `Special::boseEinstein`<br>`Special::boseEinsteinF32`<br>`Special::boseEinsteinPropagate`<br>`Special::boseEinsteinPropagateF32`<br>`Special::boseEinsteinU`<br>`Special::boseEinsteinUF32` | `bose_einstein` | `s` the order, a real number, no unit, above -1 (above 0 when `x = 0`); `x` a real number, no unit, at most 0 | The value `G_s(x)`, no unit |
| `Special::lambertW0`<br>`Special::lambertW0F32`<br>`Special::lambertW0U`<br>`Special::lambertW0UF32` | `lambert_w0` | `x` a real number, no unit, finite, at least `-1/e` (about -0.3679) | The value `W0(x)`, no unit |
| `Special::lambertWm1`<br>`Special::lambertWm1F32`<br>`Special::lambertWm1U`<br>`Special::lambertWm1UF32` | `lambert_wm1` | `x` a real number, no unit, finite, from `-1/e` up to but not including 0 | The value `W-1(x)`, no unit |
| `Special::wrightOmega`<br>`Special::wrightOmegaF32`<br>`Special::wrightOmegaU`<br>`Special::wrightOmegaUF32` | `wright_omega` | `x` a real number, no unit, finite | The positive value `omega(x)` |
| `Special::lambertW0Prime`<br>`Special::lambertW0PrimeF32` | `lambert_w0_prime` | `x` a real number, no unit, finite, at least `-1/e` | The slope, no unit |
| `Special::lambertWm1Prime`<br>`Special::lambertWm1PrimeF32` | `lambert_wm1_prime` | `x` a real number, no unit, finite, from `-1/e` up to but not including 0 | The slope, no unit |
| `Special::wrightOmegaPrime`<br>`Special::wrightOmegaPrimeF32` | `wright_omega_prime` | `x` a real number, no unit, finite | The slope, between 0 and 1 |
| `Special::lambertW0Branch`<br>`Special::lambertW0BranchF32` | `lambert_w0_branch` | `p` a real number, no unit, finite, at least 0 | The value `W0(p - 1/e)` |
| `Special::lambertWm1Branch`<br>`Special::lambertWm1BranchF32` | `lambert_wm1_branch` | `p` a real number, no unit, finite, from 0 up to `1/e` (that is `x <= 0`) | The value `W-1(p - 1/e)` |
| `Special::lambertW0PrimeBranch`<br>`Special::lambertW0PrimeBranchF32` | `lambert_w0_prime_branch` | `p` a real number, no unit, finite, at least 0 | The slope, no unit |
| `Special::lambertWm1PrimeBranch`<br>`Special::lambertWm1PrimeBranchF32` | `lambert_wm1_prime_branch` | `p` a real number, no unit, finite, from 0 up to `1/e` | The slope, no unit |
| `Special::faddeevaW`<br>`Special::faddeevaWF32` | `faddeeva_w` | none | The pair `(Re w, Im w)`, no unit |
| `Special::erfComplex`<br>`Special::erfComplexF32` | `erf_complex` | none | The pair `(Re, Im)`, no unit |
| `Special::erfcComplex`<br>`Special::erfcComplexF32` | `erfc_complex` | none | The pair `(Re, Im)`, no unit |
| `Special::erfiComplex`<br>`Special::erfiComplexF32` | `erfi_complex` | none | The pair `(Re, Im)`, no unit |
| `Special::voigtProfile`<br>`Special::voigtProfileF32`<br>`Special::voigtProfileU`<br>`Special::voigtProfileUF32` | `voigt_profile` | `x` the distance from the line centre, finite; `sigma` the Gaussian standard deviation, at least 0, finite; `gamma` the Lorentz half width at half maximum, at least 0, finite | The value `V` in the inverse of the unit of `x` |
| `Special::voigtProfileDx`<br>`Special::voigtProfileDxF32` | `voigt_profile_dx` | `x` the distance from the line centre, finite; `sigma` the Gaussian standard deviation, at least 0, finite; `gamma` the Lorentz half width at half maximum, at least 0, finite | The derivative, in the unit of `V` divided by the unit of `x` |
| `Special::voigtProfileDsigma`<br>`Special::voigtProfileDsigmaF32` | `voigt_profile_dsigma` | `x` the distance from the line centre, finite; `sigma` the Gaussian standard deviation, at least 0, finite; `gamma` the Lorentz half width at half maximum, at least 0, finite | The derivative, in the unit of `V` divided by the unit of `sigma` |
| `Special::voigtProfileDgamma`<br>`Special::voigtProfileDgammaF32` | `voigt_profile_dgamma` | `x` the distance from the line centre, finite; `sigma` the Gaussian standard deviation, at least 0, finite; `gamma` the Lorentz half width at half maximum, at least 0, finite | The derivative, in the unit of `V` divided by the unit of `gamma` |
| `Special::fresnelC`<br>`Special::fresnelCF32`<br>`Special::fresnelCPropagate`<br>`Special::fresnelCPropagateF32`<br>`Special::fresnelCU`<br>`Special::fresnelCUF32` | `fresnel_c` | `x` a real number, no unit | It is odd, and it goes to 1/2 for large `x` |
| `Special::fresnelS`<br>`Special::fresnelSF32`<br>`Special::fresnelSPropagate`<br>`Special::fresnelSPropagateF32`<br>`Special::fresnelSU`<br>`Special::fresnelSUF32` | `fresnel_s` | `x` a real number, no unit | It is odd, and it goes to 1/2 for large `x` |
| `Special::fresnelF`<br>`Special::fresnelFF32` | `fresnel_f` | `x` a real number, no unit | f(x) for `x` of 0 or more |
| `Special::fresnelG`<br>`Special::fresnelGF32` | `fresnel_g` | `x` a real number, no unit | g(x) for `x` of 0 or more |
| `Special::sinIntegral`<br>`Special::sinIntegralF32`<br>`Special::sinIntegralPropagate`<br>`Special::sinIntegralPropagateF32`<br>`Special::sinIntegralU`<br>`Special::sinIntegralUF32` | `sin_integral` | `x` a real number, no unit | Si(x) |
| `Special::sinIntegralSi`<br>`Special::sinIntegralSiF32` | `sin_integral_si` | `x` a real number, no unit | si(x) = Si(x) - pi/2 |
| `Special::cosIntegral`<br>`Special::cosIntegralF32`<br>`Special::cosIntegralPropagate`<br>`Special::cosIntegralPropagateF32`<br>`Special::cosIntegralU`<br>`Special::cosIntegralUF32` | `cos_integral` | `x` a real number, no unit | Ci(x), which goes to 0 for large `x` and is 0 near 0.6165 |
| `Special::cosIntegralCin`<br>`Special::cosIntegralCinF32` | `cos_integral_cin` | `x` a real number, no unit | Cin(x) |
| `Special::sinhIntegral`<br>`Special::sinhIntegralF32`<br>`Special::sinhIntegralPropagate`<br>`Special::sinhIntegralPropagateF32`<br>`Special::sinhIntegralU`<br>`Special::sinhIntegralUF32` | `sinh_integral` | `x` a real number, no unit | Shi(x) |
| `Special::coshIntegral`<br>`Special::coshIntegralF32`<br>`Special::coshIntegralPropagate`<br>`Special::coshIntegralPropagateF32`<br>`Special::coshIntegralU`<br>`Special::coshIntegralUF32` | `cosh_integral` | `x` a real number, no unit | Chi(x) = gamma + ln x + the integral of (cosh t - 1)/t from 0 to x |
| `Special::trigIntegralF`<br>`Special::trigIntegralFF32` | `trig_integral_f` | `x` a real number, no unit | f(x), which goes to 1/x for large `x` |
| `Special::trigIntegralG`<br>`Special::trigIntegralGF32` | `trig_integral_g` | `x` a real number, no unit | g(x), which goes to 1/x squared for large `x` |
| `Special::expintEin`<br>`Special::expintEinF32`<br>`Special::expintEinPropagate`<br>`Special::expintEinPropagateF32`<br>`Special::expintEinU`<br>`Special::expintEinUF32` | `expint_ein` | `x` a real number, no unit, finite | The value `Ein(x)`, no unit |
| `Special::expintEi`<br>`Special::expintEiF32`<br>`Special::expintEiPropagate`<br>`Special::expintEiPropagateF32`<br>`Special::expintEiU`<br>`Special::expintEiUF32` | `expint_ei` | `x` a real number, no unit, finite | The value `Ei(x)`, no unit |
| `Special::expintEiScaled`<br>`Special::expintEiScaledF32`<br>`Special::expintEiScaledPropagate`<br>`Special::expintEiScaledPropagateF32`<br>`Special::expintEiScaledU`<br>`Special::expintEiScaledUF32` | `expint_ei_scaled` | `x` a real number, no unit, finite | The value `e^-x Ei(x)`, no unit |
| `Special::logIntegral`<br>`Special::logIntegralF32`<br>`Special::logIntegralPropagate`<br>`Special::logIntegralPropagateF32`<br>`Special::logIntegralU`<br>`Special::logIntegralUF32` | `log_integral` | `x` a real number, no unit, finite, at least 0 | The value `li(x) = Ei(ln x)`, no unit |
| `Special::logIntegralOffset`<br>`Special::logIntegralOffsetF32`<br>`Special::logIntegralOffsetPropagate`<br>`Special::logIntegralOffsetPropagateF32`<br>`Special::logIntegralOffsetU`<br>`Special::logIntegralOffsetUF32` | `log_integral_offset` | `x` a real number, no unit, finite, at least 2 | The value of the integral of `1 / ln t` from 2 to `x`, no unit |
| `Special::fresnel`<br>`Special::fresnelF32` | `fresnel` | `x` a real number, no unit | The pair `(S, C)`, both odd in `x` |
| `Special::sinCosIntegral`<br>`Special::sinCosIntegralF32` | `sin_cos_integral` | `x` a real number, no unit | The pair `(Si, Ci)` |
| `Special::zetaComplex`<br>`Special::zetaComplexF32` | `zeta_complex` | none | The pair `(Re zeta, Im zeta)`, no unit |
| `Special::hurwitzZetaComplex`<br>`Special::hurwitzZetaComplexF32` | `hurwitz_zeta_complex` | `a` the shift, no unit, `0 < a <= 1000` | The pair `(Re, Im)`, no unit |
| `Special::riemannSiegelTheta`<br>`Special::riemannSiegelThetaF32` | `riemann_siegel_theta` | `t` height on the critical line, no unit, `|t| <= 1000000` | `theta(t)` in radians |
| `Special::hardyZ`<br>`Special::hardyZF32` | `hardy_z` | `t` height on the critical line, no unit, `|t| <= 1000000` | `Z(t)`, no unit |
| `Special::gramPoint`<br>`Special::gramPointF32` | `gram_point` | `n` the index, no unit, `-1 <= n <= 10001` | The height `g_n`, no unit |
| `Special::zetaZero`<br>`Special::zetaZeroF32` | `zeta_zero` | `n` the number of the zero, no unit, `1 <= n <= 10000` | The height `t` of the zero `1/2 + i t` |
| `Special::stieltjesGamma`<br>`Special::stieltjesGammaF32` | `stieltjes_gamma` | `k` the index, no unit, `0 <= k <= 20` | `gamma_k`, no unit |
| `Special::dirichletL`<br>`Special::dirichletLF32` | `dirichlet_l` | `chi` a `DirichletCharacter::new(q, n)` with the label of Conrey, `1 <= q <= 1000`, `gcd(n, q) = 1` | The pair `(Re L, Im L)`, no unit |
| `Special::dirichletCharacterValue`<br>`Special::dirichletCharacterValueF32` | `dirichlet_character_value` | none | a number |
| `Special::dirichletCharacterInfo` | `dirichlet_character_info` | none | a number |
| `Special::besselJNu`<br>`Special::besselJNuF32`<br>`Special::besselJNuU`<br>`Special::besselJNuUF32` | `bessel_j_nu` | `nu` the order, a real number, no unit, `|nu| <= 200`; `x` a real number, no unit, from 0 to 100000 | J_nu(x) |
| `Special::besselYNu`<br>`Special::besselYNuF32`<br>`Special::besselYNuU`<br>`Special::besselYNuUF32` | `bessel_y_nu` | `nu` the order, a real number, no unit, `|nu| <= 200`; `x` a real number, no unit, from 0 to 100000 | Y_nu(x) |
| `Special::besselINu`<br>`Special::besselINuF32`<br>`Special::besselINuU`<br>`Special::besselINuUF32` | `bessel_i_nu` | `nu` the order, a real number, no unit, `|nu| <= 200`; `x` a real number, no unit, from 0 to 100000 | I_nu(x); for the pair, a tuple of two numbers |
| `Special::besselKNu`<br>`Special::besselKNuF32`<br>`Special::besselKNuU`<br>`Special::besselKNuUF32` | `bessel_k_nu` | `nu` the order, a real number, no unit, `|nu| <= 200`; `x` a real number, no unit, from 0 to 100000 | K_nu(x); for the pair, a tuple of two numbers |
| `Special::besselINuScaled`<br>`Special::besselINuScaledF32`<br>`Special::besselINuScaledU`<br>`Special::besselINuScaledUF32` | `bessel_i_nu_scaled` | `nu` the order, a real number, no unit, `|nu| <= 200`; `x` a real number, no unit, from 0 to 100000 | exp(-x) I_nu(x); for the pair, a tuple of two numbers |
| `Special::besselKNuScaled`<br>`Special::besselKNuScaledF32`<br>`Special::besselKNuScaledU`<br>`Special::besselKNuScaledUF32` | `bessel_k_nu_scaled` | `nu` the order, a real number, no unit, `|nu| <= 200`; `x` a real number, no unit, from 0 to 100000 | exp(x) K_nu(x); for the pair, a tuple of two numbers |
| `Special::besselJyNu`<br>`Special::besselJyNuF32` | `bessel_jy_nu` | `nu` the order, a real number, no unit, `|nu| <= 200`; `x` a real number, no unit, from 0 to 100000 | The pair `(J_nu(x), Y_nu(x))` |
| `Special::besselIkNu`<br>`Special::besselIkNuF32` | `bessel_ik_nu` | `nu` the order, a real number, no unit, `|nu| <= 200`; `x` a real number, no unit, from 0 to 100000 | (I_nu(x), K_nu(x)); for the pair, a tuple of two numbers |
| `Special::besselJZero`<br>`Special::besselJZeroF32` | `bessel_j_zero` | `n` the order, a whole number from 0 to 100; `k` the index of the zero, from 1 to 1000 | A real number, no unit (the zero, as the argument `x` of the Bessel function) |
| `Special::besselYZero`<br>`Special::besselYZeroF32` | `bessel_y_zero` | `n` the order, a whole number from 0 to 100; `k` the index of the zero, from 1 to 1000 | A real number, no unit (the zero, as the argument `x` of the Bessel function) |
| `Special::besselJPrimeZero`<br>`Special::besselJPrimeZeroF32` | `bessel_j_prime_zero` | `n` the order, a whole number from 0 to 100; `k` the index of the zero, from 1 to 1000 | A real number, no unit (the zero, as the argument `x` of the Bessel function) |
| `Special::besselJZeros`<br>`Special::besselJZerosF32` | `bessel_j_zeros` | `n` the order, a whole number from 0 to 100; `out` the slice to fill; its length (at most 1000) is the number of zeros | Nothing; the slice `out` holds the first zeros in rising order |
| `Batch::functionId` | `function_id` | none | a number |
| `Batch::count` | `function_count` | none | a number |
| `Batch::arity` | `function_arity` | none | a number |
| `Batch::name` | `function_name` | none | a number |
| `Batch::call` | `call_batch` | none | a number |
| not in this package: It needs a C structure with pointers. Use Batch::call and make the statistics in PHP. | `call_batch_stats` | none | a number |
| not in this package: It works on a C structure that PHP does not hold. Make the summary in PHP. | `summary_init` | none | a number |
| not in this package: It works on a C structure that PHP does not hold. Make the summary in PHP. | `summary_values_get` | none | a number |
| not in this package: It works on a C structure that PHP does not hold. Make the summary in PHP. | `summary_merge` | none | a number |
| not in this package: It works on C structures with pointers. Make the statistics in PHP. | `bulk_stats_merge` | none | a number |
| `Meta::noteText` | `note_text` | none | a number |

### Details of each function

### beta

**In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

### lnBeta

**In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

### betaIncInv

**In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

### erf

**In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

### erfc

**In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

### erfInv

**In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

### erfcInv

**In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

### dawson

**In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

### erfcx

**In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

### gamma

**In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

### gammaSign

**In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

### lnGamma

**In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

### gammaPInv

**In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

### gammaQInv

**In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

### gammaRatio

**In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

### pochhammer

**In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

### betaInc

**In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

### gammaP

**In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

### gammaQ

**In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

### digamma

**In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

### trigamma

**In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

<!-- functions:end -->