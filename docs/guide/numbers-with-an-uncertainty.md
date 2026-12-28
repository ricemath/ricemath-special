# Numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

This page is for a reader who has measured inputs and wants the standard deviation of the result. A reader who has plain numbers needs no part of it.

## When to use it

Use an uncertain call when an input comes from a measurement and you know how far it can be wrong. You give each input as one measured number: a value and a standard deviation, in the order of the plain function. You get the result and its standard deviation. If you do not need a standard deviation, use the plain call.

`std_dev` is one standard deviation of the input, in the unit of the input. For a temperature it is a difference. A `std_dev` of 0 means the input is exact. If all inputs are exact, the result has `std_dev` 0. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

The value of an uncertain result has the same bits as the plain result.

## Without uncertainty nothing changes

The plain call keeps its signature, its type hints, its error messages, its return type and the bits of its result. It is no slower. It has no new argument. You install nothing more. You can use the whole library and never read the rest of this page.

## The plain call and the uncertain call

In Rust, `Measured` is the type shared by the ricemath libraries (`ricemath_core::measured`). A value of it goes into a `_u` function of this library with no conversion. `ricemath_special::uncertain` exports it again.

The example uses `erf` at 0.5 with a standard deviation of 0.01. In each language the plain call is on the left or first, and the uncertain call is next to it.

| Language | Plain call | Uncertain call |
|---|---|---|
| Rust | `erf(0.5_f64)?` | `erf_u(Measured::new(0.5_f64, 0.01)?)?` |
| Python | `special.erf(0.5)` | `special.erf(Measurement(0.5, 0.01))` |
| JavaScript | `special.f64.erf(0.5)` | `special.f64.erf({ value: 0.5, stdDev: 0.01 })` |
| Perl | `erf(0.5)` | `erf({ value => 0.5, std_dev => 0.01 })` |
| Go | `special.Erf(0.5)` | `special.ErfU(special.Measured{Value: 0.5, StdDev: 0.01})` |
| Java | `Special.erf(0.5)` | `Special.erf(new Measured(0.5, 0.01))` |
| C# | `SpecialFunctions.Erf(0.5)` | `SpecialFunctions.Erf(new Measured(0.5, 0.01))` |
| R | `rm_erf(0.5)` | `rm_erf(x)`, with `x` an uncertain number of your session |

In JavaScript, Perl and MATLAB the library counts the inputs as independent. For correlated inputs, use the gradient of the result with your own covariance matrix: the variance is `g' C g`, with `g` the gradient and `C` the covariance of the inputs.

The Rust example, with its output:

```rust
use ricemath_special::erf::erf_u;
use ricemath_special::uncertain::Measured;
use ricemath_special::erf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Plain call.
    let plain = erf(0.5_f64)?;
    println!("{plain}");
    // Uncertain call: one measured number (value, std_dev) for each input.
    let result = erf_u(Measured::new(0.5_f64, 0.01)?)?;
    println!("{} +/- {}", result.value, result.std_dev);
    Ok(())
}
```

<!-- expected output of example -->
```text
0.5204998778130465
0.5204998778130465 +/- 0.008787825789354447
```

The first line is the plain result. The second line has the same value and its standard deviation.

## How the standard deviation is found

The result has the first order of the method. The variance of the result is the sum over all pairs of inputs i and j of `g[i] * g[j] * u[i] * u[j] * r[i][j]`. Here `g` holds the partial derivatives, `u` the standard deviations and `r` the correlation matrix. When you give no correlation matrix, `r` is the identity: the inputs are independent. The method is first order: it is exact for a straight line, and it is an estimate when the function bends strongly over the range of the input.

## Correlated inputs

When two inputs depend on each other, give the correlation matrix. It must be symmetric, have 1 on its diagonal and be positive semidefinite. A matrix that is not valid is refused. The `_propagate` functions take arrays of values and standard deviations, the matrix, and give the gradient too. A positive correlation can make the result larger or smaller, because the partial derivatives can have different signs.

## A warning near a limit

An input that has a range gives a warning when the value plus or minus 2 standard deviations leaves the range. The result is complete. The warning is never silent and it names the input. It is not an error. A value that is outside the range is an error, as in the plain call.

```rust
use ricemath_special::erf_inv::erf_inv_u;
use ricemath_special::uncertain::Measured;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let result = erf_inv_u(Measured::new(0.995_f64, 0.01)?)?;
    println!("{result}");
    Ok(())
}
```

<!-- expected output of warning -->
```text
1.984872612615532 +/- 0.455557591125292 (warning: near_limit: p)
```

In Python the warning is `special.NearLimitWarning`. In JavaScript it is `{ kind: "near_limit", input }` in `warnings`. In R it is a condition of class `ricemath_near_limit`. In Java it is in `measured.warnings()`. In C# it is in `measured.Warnings`. Each names the input.

Some functions change their formula at a place inside their range. When your value is within 2 standard deviations of such a place, the library compares the two sides. If the step of the result across the place is at most 1 per cent of the standard deviation, it is a corner. A corner gives the result with the near_limit warning, and the larger standard deviation. If the step is larger, it is a jump, and the next section applies.

## An output that is unavailable

At a jump the output has no valid standard deviation. The output is marked unavailable and the reason is given. The other outputs of the same call are normal. A function with one output, or a call with no output left, gives an error. The library never gives a wrong `+/-`.

What to do: move the input away from the place, use a smaller `std_dev`, or use the plain call and treat the uncertainty by your own method.

## Which functions have an uncertain form

[Functions](../pages/functions.md) gives for each function its uncertain form, the limits and corners that give a warning, and the jumps where an output is unavailable. A function that is not there takes plain numbers only.

The C header `ricemath_special_uncertain.h` has `_u` and `_propagate` calls for the cosine, sine, hyperbolic cosine and hyperbolic sine integrals, `expint_ei`, `expint_ei_scaled`, `expint_ein`, `log_integral`, `log_integral_offset`, `fresnel_c`, `fresnel_s`, `expit`, `logit`, `exprel`, `log1pexp`, `sinc`, `xlogy`, `bose_einstein`, `fermi_dirac` and `polylog`. It has `_u` calls only (no `_propagate`) for `bessel_i_nu`, `bessel_i_nu_scaled`, `bessel_j_nu`, `bessel_k_nu`, `bessel_k_nu_scaled`, `bessel_y_nu`, `hyp1f1`, `hyperu`, `lambert_w0`, `lambert_wm1`, `voigt_profile` and `wright_omega`. A language has the uncertain form of a function only when its own user page says so; the page lists the functions it does not have.

## Release notes

- **Unreleased:** new page about numbers with an uncertainty.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
