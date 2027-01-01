# Ada package `ricemath_special`

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-special/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-special/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-special/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-special/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

## In plain words

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The Ada package works on real numbers, for `Float` and `Long_Float`.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `Gamma_Q`.
Each function checks its inputs. When an input is not valid, the function returns an error value and not a wrong number. No function raises an exception for a bad input.
The package needs no other package. It allocates no memory on the heap. It is written in Ada 2022.

## Install

Install the package with:

```sh
alr with ricemath_special
```

If the registry does not have this version, build it from the source. Make a copy of this repository first:

```sh
git clone https://github.com/ricemath/ricemath-special.git
```

Then add the crate from the copy to your Alire project. Use the full path of the copy:

```sh
alr with ricemath_special --use=<path of the copy>/ada
```

Or build with `gprbuild` and the project file `ada/ricemath_special.gpr`.

With a project file, add the project file to your own project file:

```ada
with "ricemath_special/ada/ricemath_special.gpr";
```

Use GNAT with Ada 2022 (`-gnat2022`). The package version is the constant `Ricemath_Special.Version`.

## How to call a function

Each function group is a generic package. Make an instance for the float type that you use. Some groups need the instance of another group, so instantiate them in this order:

```ada
package G  is new Ricemath_Special.Gamma (Long_Float);
package B  is new Ricemath_Special.Beta (G);
package GR is new Ricemath_Special.Gamma_Ratio (G, B);
package E  is new Ricemath_Special.Erf (Long_Float);
package X  is new Ricemath_Special.Erfcx (Long_Float);
package IG is new Ricemath_Special.Incomplete_Gamma (G);
package GI is new Ricemath_Special.Gamma_Inv (Long_Float);
package EI is new Ricemath_Special.Erf_Inv (Long_Float, X);
package IB is new Ricemath_Special.Incomplete_Beta (G);
package BI is new Ricemath_Special.Beta_Inc_Inv (G, IB);
package PG is new Ricemath_Special.Polygamma (G);
```

The sections below use these names. Every function returns the type `R.Result` of its instance. It has a Boolean `Ok`. When `Ok` is True, read `Value`. When `Ok` is False, read `Failure`, an `Error` with a `Kind` (`Invalid_Input`, `No_Value` or `No_Convergence`) and a `Reason`. `Ricemath_Special.Display (Failure)` gives the text of the error:

| Kind | Text |
|---|---|
| `Invalid_Input` | `invalid input {name}: {reason}` |
| `No_Value` | `no value: {reason}` |
| `No_Convergence` | `no convergence: {reason}` |

All inputs and results have no unit: convert physical quantities to plain numbers before the call. Logarithms are natural logarithms. Do not use `Value` when `Ok` is False.

## Example

This program uses two main functions and one error case. The code is the marked body of `ada/examples/example_output.adb`. The unit test `Docs_Tests` keeps the code and the output equal to this page.

```ada
package G is new Ricemath_Special.Gamma (Long_Float);
package E is new Ricemath_Special.Erf (Long_Float);

Erf_Half   : constant E.R.Result := E.Erf (0.5);
Gamma_Half : constant G.R.Result := G.Gamma (5.5);
Too_Big    : constant G.R.Result := G.Gamma (171.625);
Output     : String (1 .. 400);
Last       : Natural := 0;

procedure Line (Item : String) is
begin
   Output (Last + 1 .. Last + Item'Length + 1) := Item & LF;
   Last := Last + Item'Length + 1;
end Line;
   begin
if Erf_Half.Ok then
   Line ("erf(0.5) = " & Image (Erf_Half.Value));
end if;
if Gamma_Half.Ok then
   Line ("gamma(5.5) = " & Image (Gamma_Half.Value));
end if;
if not Too_Big.Ok then
   Line ("gamma(171.625): " & Ricemath_Special.Display (Too_Big.Failure));
end if;
```

<!-- expected output of ada/examples/example_output.adb -->
```text
erf(0.5) = 0.520499878
gamma(5.5) = 52.342777785
gamma(171.625): no value: the result is not a finite value of the type
```

## Functions

### Gamma

**In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

**Ada call:** `function Gamma (X : Real) return R.Result` in `Ricemath_Special.Gamma`, used as `G.Gamma (5.5)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `X` is not finite (Invalid_Input `x`). `X` is 0 or a negative whole number, or the result is too large (No_Value).

**Example:**

```ada
R1 : constant G.R.Result := G.Gamma (5.5);
```

### Ln_Gamma

**In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

**Ada call:** `function Ln_Gamma (X : Real) return R.Result` in `Ricemath_Special.Gamma`, used as `G.Ln_Gamma (100.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** As `Gamma`.

**Example:**

```ada
R1 : constant G.R.Result := G.Ln_Gamma (100.0);
```

### Gamma_Sign

**In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

**Ada call:** `function Gamma_Sign (X : Real) return R.Result` in `Ricemath_Special.Gamma`, used as `G.Gamma_Sign ((-1.5))`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `X` is not finite (Invalid_Input `x`). `X` is a pole (No_Value).

**Example:**

```ada
R1 : constant G.R.Result := G.Gamma_Sign ((-1.5));
```

### Beta

**In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

**Ada call:** `function Beta (A, B : Real) return R.Result` in `Ricemath_Special.Beta`, used as `B.Beta (2.0, 3.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `A` or `B` is not finite or not above 0 (Invalid_Input `a`, then `b`). The result is too large (No_Value).

**Example:**

```ada
R1 : constant B.R.Result := B.Beta (2.0, 3.0);
```

### Ln_Beta

**In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

**Ada call:** `function Ln_Beta (A, B : Real) return R.Result` in `Ricemath_Special.Beta`, used as `B.Ln_Beta (2.0, 3.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** As `Beta`.

**Example:**

```ada
R1 : constant B.R.Result := B.Ln_Beta (2.0, 3.0);
```

### Gamma_Ratio

**In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

**Ada call:** `function Gamma_Ratio (A, B : Real) return R.Result` in `Ricemath_Special.Gamma_Ratio`, used as `GR.Gamma_Ratio (7.0, 5.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `A` or `B` is not finite or not above 0 (Invalid_Input `a`, then `b`). The result is too large (No_Value).

**Example:**

```ada
R1 : constant GR.R.Result := GR.Gamma_Ratio (7.0, 5.0);
```

### Pochhammer

**In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

**Ada call:** `function Pochhammer (X, N : Real) return R.Result` in `Ricemath_Special.Gamma_Ratio`, used as `GR.Pochhammer (3.0, 4.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `X` is not finite or not above 0 (Invalid_Input `x`). `N` is not finite or below 0 (Invalid_Input `n`). The result is too large (No_Value).

**Example:**

```ada
R1 : constant GR.R.Result := GR.Pochhammer (3.0, 4.0);
```

### Ln_Pochhammer

**In plain words:** Gives the natural logarithm of the Pochhammer symbol. Use it when the symbol itself is too large for the type.

**Ada call:** `function Ln_Pochhammer (X, N : Real) return R.Result` in `Ricemath_Special.Gamma_Ratio`, used as `GR.Ln_Pochhammer (3.0, 4.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** As `Pochhammer`.

**Example:**

```ada
R1 : constant GR.R.Result := GR.Ln_Pochhammer (3.0, 4.0);
```

### Binomial

**In plain words:** Gives the binomial coefficient for real `n` and `k`. For whole numbers it is the number of ways to pick `k` items from `n`.

**Ada call:** `function Binomial (N, K : Real) return R.Result` in `Ricemath_Special.Gamma_Ratio`, used as `GR.Binomial (5.0, 2.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `N` or `K` is not finite, or `N`, `K` or `N - K` is not above -1 (Invalid_Input `n` or `k`). The result is too large (No_Value).

**Example:**

```ada
R1 : constant GR.R.Result := GR.Binomial (5.0, 2.0);
```

### Ln_Binomial

**In plain words:** Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too large for the type.

**Ada call:** `function Ln_Binomial (N, K : Real) return R.Result` in `Ricemath_Special.Gamma_Ratio`, used as `GR.Ln_Binomial (5.0, 2.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** As `Binomial`.

**Example:**

```ada
R1 : constant GR.R.Result := GR.Ln_Binomial (5.0, 2.0);
```

### Erf

**In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

**Ada call:** `function Erf (X : Real) return R.Result` in `Ricemath_Special.Erf`, used as `E.Erf (0.5)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `X` is not finite (Invalid_Input `x`). The continued fraction needs more than 5000 terms (No_Convergence). The result is not finite (No_Value).

**Example:**

```ada
R1 : constant E.R.Result := E.Erf (0.5);
```

### Erfc

**In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

**Ada call:** `function Erfc (X : Real) return R.Result` in `Ricemath_Special.Erf`, used as `E.Erfc (0.5)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** As `Erf`.

**Example:**

```ada
R1 : constant E.R.Result := E.Erfc (0.5);
```

### Erfcx

**In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

**Ada call:** `function Erfcx (X : Real) return R.Result` in `Ricemath_Special.Erfcx`, used as `X.Erfcx (3.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `X` is not finite (Invalid_Input `x`). The result is too large (No_Value). The continued fraction needs more than 5000 terms (No_Convergence).

**Example:**

```ada
R1 : constant X.R.Result := X.Erfcx (3.0);
```

### Dawson

**In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

**Ada call:** `function Dawson (X : Real) return R.Result` in `Ricemath_Special.Erfcx`, used as `X.Dawson (1.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `X` is not finite (Invalid_Input `x`).

**Example:**

```ada
R1 : constant X.R.Result := X.Dawson (1.0);
```

### Erfi

**In plain words:** Gives the imaginary error function, 2 exp(x*x) Dawson(x) / sqrt(pi). It grows fast for large `x`.

**Ada call:** `function Erfi (X : Real) return R.Result` in `Ricemath_Special.Erfcx`, used as `X.Erfi (1.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `X` is not finite (Invalid_Input `x`). The result is too large (No_Value).

**Example:**

```ada
R1 : constant X.R.Result := X.Erfi (1.0);
```

### Ln_Erfc

**In plain words:** Gives the natural logarithm of `erfc(x)`. It stays exact for large `x`, where `erfc(x)` is too small for the type.

**Ada call:** `function Ln_Erfc (X : Real) return R.Result` in `Ricemath_Special.Erfcx`, used as `X.Ln_Erfc (10.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `X` is NaN or minus infinity (Invalid_Input `x`). `X` is plus infinity, or the result is too large (No_Value). The continued fraction does not converge (No_Convergence).

**Example:**

```ada
R1 : constant X.R.Result := X.Ln_Erfc (10.0);
```

### Normal_Cdf

**In plain words:** Gives the standard normal cumulative probability, the chance that a normal variable is at most `x`.

**Ada call:** `function Normal_Cdf (X : Real) return R.Result` in `Ricemath_Special.Erfcx`, used as `X.Normal_Cdf (1.96)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `X` is not finite (Invalid_Input `x`). The continued fraction does not converge (No_Convergence).

**Example:**

```ada
R1 : constant X.R.Result := X.Normal_Cdf (1.96);
```

### Ln_Normal_Cdf

**In plain words:** Gives the natural logarithm of the standard normal cumulative probability. It stays exact far in the lower tail.

**Ada call:** `function Ln_Normal_Cdf (X : Real) return R.Result` in `Ricemath_Special.Erfcx`, used as `X.Ln_Normal_Cdf ((-10.0))`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `X` is not finite (Invalid_Input `x`). The result is too large (No_Value). The continued fraction does not converge (No_Convergence).

**Example:**

```ada
R1 : constant X.R.Result := X.Ln_Normal_Cdf ((-10.0));
```

### Gamma_P

**In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

**Ada call:** `function Gamma_P (A, X : Real) return R.Result` in `Ricemath_Special.Incomplete_Gamma`, used as `IG.Gamma_P (2.0, 1.5)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `A` is not finite or not above 0 (Invalid_Input `a`). `X` is not finite or below 0 (Invalid_Input `x`). The series needs more than 200000 terms (No_Convergence). A tail is not finite (No_Value).

**Example:**

```ada
R1 : constant IG.R.Result := IG.Gamma_P (2.0, 1.5);
```

### Gamma_Q

**In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

**Ada call:** `function Gamma_Q (A, X : Real) return R.Result` in `Ricemath_Special.Incomplete_Gamma`, used as `IG.Gamma_Q (2.0, 1.5)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** As `Gamma_P`.

**Example:**

```ada
R1 : constant IG.R.Result := IG.Gamma_Q (2.0, 1.5);
```

### Expint_En

**In plain words:** Gives the exponential integral E_n(x), the integral from 1 to infinity of exp(-x t) / t^n.

**Ada call:** `function Expint_En (N : Natural; X : Real) return R.Result` in `Ricemath_Special.Incomplete_Gamma`, used as `IG.Expint_En (2, 1.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`), and `N` is a `Natural`.

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `N` is above 1000 (Invalid_Input `n`). `X` is not finite or below 0 (Invalid_Input `x`). `X` is 0 with `N` at most 1, or the result is not finite (No_Value). The term limit is reached (No_Convergence).

**Example:**

```ada
R1 : constant IG.R.Result := IG.Expint_En (2, 1.0);
```

### Expint_E1

**In plain words:** Gives the exponential integral E_1(x), the integral from x to infinity of exp(-t) / t.

**Ada call:** `function Expint_E1 (X : Real) return R.Result` in `Ricemath_Special.Incomplete_Gamma`, used as `IG.Expint_E1 (1.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** As `Expint_En` with `N` = 1.

**Example:**

```ada
R1 : constant IG.R.Result := IG.Expint_E1 (1.0);
```

### Gamma_P_Inv

**In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

**Ada call:** `function Gamma_P_Inv (A, P : Real) return R.Result` in `Ricemath_Special.Gamma_Inv`, used as `GI.Gamma_P_Inv (2.0, 0.5)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `A` is not finite or not above 0 (Invalid_Input `a`). `P` is not finite or outside 0 to 1 (Invalid_Input `p`). `P` is 1, or the root is too large (No_Value). A step limit is reached (No_Convergence). `P` = 0 gives 0.

**Example:**

```ada
R1 : constant GI.R.Result := GI.Gamma_P_Inv (2.0, 0.5);
```

### Gamma_Q_Inv

**In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

**Ada call:** `function Gamma_Q_Inv (A, Q : Real) return R.Result` in `Ricemath_Special.Gamma_Inv`, used as `GI.Gamma_Q_Inv (2.0, 0.5)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** As `Gamma_P_Inv` with `Q`. `Q` = 0 gives No_Value. `Q` = 1 gives 0.

**Example:**

```ada
R1 : constant GI.R.Result := GI.Gamma_Q_Inv (2.0, 0.5);
```

### Erf_Inv

**In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

**Ada call:** `function Erf_Inv (P : Real) return R.Result` in `Ricemath_Special.Erf_Inv`, used as `EI.Erf_Inv (0.5)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. The input and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `P` is not finite or outside -1 to 1 (Invalid_Input `p`). `P` is -1 or 1 (No_Value). The solver needs over 100 steps (No_Convergence). `P` = 0 gives 0.

**Example:**

```ada
R1 : constant EI.R.Result := EI.Erf_Inv (0.5);
--  R1.Ok = True, R1.Value = 4.76936276204470E-01 (Long_Float)
```

### Erfc_Inv

**In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

**Ada call:** `function Erfc_Inv (Q : Real) return R.Result` in `Ricemath_Special.Erf_Inv`, used as `EI.Erfc_Inv (0.1)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. The input and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `Q` is not finite or outside 0 to 2 (Invalid_Input `q`). `Q` is 0 or 2 (No_Value). The solver needs over 100 steps (No_Convergence). `Q` = 1 gives 0.

**Example:**

```ada
R1 : constant EI.R.Result := EI.Erfc_Inv (0.1);
--  R1.Ok = True, R1.Value = 1.16308715367667E+00 (Long_Float)
```

### Normal_Quantile

**In plain words:** Answers this question: which `x` gives `Phi(x) = p` for the standard normal curve?

**Ada call:** `function Normal_Quantile (P : Real) return R.Result` in `Ricemath_Special.Erf_Inv`, used as `EI.Normal_Quantile (0.975)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. The input and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `P` is not finite or outside 0 to 1 (Invalid_Input `p`). `P` is 0 or 1 (No_Value). No_Convergence as `Erf_Inv`.

**Example:**

```ada
R1 : constant EI.R.Result := EI.Normal_Quantile (0.975);
--  R1.Ok = True, R1.Value = 1.95996398454005E+00 (Long_Float)
```

### Normal_Quantile_Upper

**In plain words:** Answers this question: which `x` gives `1 - Phi(x) = q`? Use it for a p-value.

**Ada call:** `function Normal_Quantile_Upper (Q : Real) return R.Result` in `Ricemath_Special.Erf_Inv`, used as `EI.Normal_Quantile_Upper (0.025)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. The input and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `Q` is not finite or outside 0 to 1 (Invalid_Input `q`). `Q` is 0 or 1 (No_Value). No_Convergence as `Erf_Inv`.

**Example:**

```ada
R1 : constant EI.R.Result := EI.Normal_Quantile_Upper (0.025);
--  R1.Ok = True, R1.Value = 1.95996398454005E+00 (Long_Float)
```

### Ln_Normal_Quantile

**In plain words:** Answers this question: which `x` gives `ln(Phi(x)) = ln_p`? Use it when `p` is too small for a plain number.

**Ada call:** `function Ln_Normal_Quantile (Ln_P : Real) return R.Result` in `Ricemath_Special.Erf_Inv`, used as `EI.Ln_Normal_Quantile (-1.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. The input and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `Ln_P` is not finite or above 0 (Invalid_Input `ln_p`). `Ln_P` is 0 (No_Value). No_Convergence as `Erf_Inv`.

**Example:**

```ada
R1 : constant EI.R.Result := EI.Ln_Normal_Quantile (-1.0);
--  R1.Ok = True, R1.Value = -3.37474963764202E-01 (Long_Float)
```

### Beta_Inc

**In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

**Ada call:** `function Beta_Inc (A, B, X : Real) return R.Result` in `Ricemath_Special.Incomplete_Beta`, used as `IB.Beta_Inc (2.0, 3.0, 0.4)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `A` or `B` is not finite or not above 0, or `X` is outside 0 to 1 (Invalid_Input `a`, `b`, `x`, in this order). The fraction needs too many terms (No_Convergence). The result is not finite (No_Value).

**Example:**

```ada
R1 : constant IB.R.Result := IB.Beta_Inc (2.0, 3.0, 0.4);
```

### Beta_Inc_C

**In plain words:** Gives one minus the regularized incomplete beta function, computed directly so that the upper tail stays exact.

**Ada call:** `function Beta_Inc_C (A, B, X : Real) return R.Result` in `Ricemath_Special.Incomplete_Beta`, used as `IB.Beta_Inc_C (2.0, 3.0, 0.4)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** As `Beta_Inc`.

**Example:**

```ada
R1 : constant IB.R.Result := IB.Beta_Inc_C (2.0, 3.0, 0.4);
```

### Student_T_Cdf

**In plain words:** Gives the cumulative probability of Student's t distribution with `df` degrees of freedom.

**Ada call:** `function Student_T_Cdf (Df, T : Real) return R.Result` in `Ricemath_Special.Incomplete_Beta`, used as `IB.Student_T_Cdf (5.0, 2.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `Df` is not finite or not above 0 (Invalid_Input `df`). `T` is not finite (Invalid_Input `t`). The errors of `Beta_Inc` pass through.

**Example:**

```ada
R1 : constant IB.R.Result := IB.Student_T_Cdf (5.0, 2.0);
```

### F_Cdf

**In plain words:** Gives the cumulative probability of the F distribution with `d1` and `d2` degrees of freedom.

**Ada call:** `function F_Cdf (D1, D2, X : Real) return R.Result` in `Ricemath_Special.Incomplete_Beta`, used as `IB.F_Cdf (4.0, 6.0, 2.5)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `D1` or `D2` is not finite or not above 0 (Invalid_Input `d1`, `d2`). `X` is not finite or below 0 (Invalid_Input `x`). The errors of `Beta_Inc` pass through.

**Example:**

```ada
R1 : constant IB.R.Result := IB.F_Cdf (4.0, 6.0, 2.5);
```

### F_Sf

**In plain words:** Gives the upper tail of the F distribution, kept exact for large `x`.

**Ada call:** `function F_Sf (D1, D2, X : Real) return R.Result` in `Ricemath_Special.Incomplete_Beta`, used as `IB.F_Sf (4.0, 6.0, 2.5)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** As `F_Cdf`.

**Example:**

```ada
R1 : constant IB.R.Result := IB.F_Sf (4.0, 6.0, 2.5);
```

### Binomial_Cdf

**In plain words:** Gives the chance of at most `k` successes in `n` trials with success chance `p`.

**Ada call:** `function Binomial_Cdf (K, N, P : Real) return R.Result` in `Ricemath_Special.Incomplete_Beta`, used as `IB.Binomial_Cdf (3.0, 10.0, 0.5)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `K` or `N` is not a whole number at least 0, or `P` is outside 0 to 1 (Invalid_Input `k`, `n`, `p`). The errors of `Beta_Inc` pass through.

**Example:**

```ada
R1 : constant IB.R.Result := IB.Binomial_Cdf (3.0, 10.0, 0.5);
```

### Beta_Inc_Inv

**In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

**Ada call:** `function Beta_Inc_Inv (A, B, P : Real) return R.Result` in `Ricemath_Special.Beta_Inc_Inv`, used as `BI.Beta_Inc_Inv (2.0, 3.0, 0.5)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `A` or `B` is not finite or not above 0, or `P` is outside 0 to 1 (Invalid_Input `a`, `b`, `p`). The solver needs more than 300 steps (No_Convergence). A value is not finite (No_Value). `P` = 0 and `P` = 1 give `P`.

**Example:**

```ada
R1 : constant BI.R.Result := BI.Beta_Inc_Inv (2.0, 3.0, 0.5);
```

### Digamma

**In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

**Ada call:** `function Digamma (X : Real) return R.Result` in `Ricemath_Special.Polygamma`, used as `PG.Digamma (1.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `X` is not finite (Invalid_Input `x`). `X` is a pole (No_Value).

**Example:**

```ada
R1 : constant PG.R.Result := PG.Digamma (1.0);
```

### Trigamma

**In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

**Ada call:** `function Trigamma (X : Real) return R.Result` in `Ricemath_Special.Polygamma`, used as `PG.Trigamma (1.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** As `Digamma`. A tiny `X` can give No_Value by overflow.

**Example:**

```ada
R1 : constant PG.R.Result := PG.Trigamma (1.0);
```

### Polygamma

**In plain words:** Gives the derivative of order `n` of the digamma function. `N` = 0 is digamma and `N` = 1 is trigamma.

**Ada call:** `function Polygamma (N : Natural; X : Real) return R.Result` in `Ricemath_Special.Polygamma`, used as `PG.Polygamma (2, 1.5)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`), and `N` is a `Natural`.

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `N` is above 64 (Invalid_Input `n`). `X` is not finite, or is negative with `N` at least 2 (Invalid_Input `x`). `X` is a pole, or the result is too large (No_Value).

**Example:**

```ada
R1 : constant PG.R.Result := PG.Polygamma (2, 1.5);
```

### Hurwitz_Zeta

**In plain words:** Gives the Hurwitz zeta function, the sum of (q + k)^(-s) for k = 0, 1, 2, and so on.

**Ada call:** `function Hurwitz_Zeta (S, Q : Real) return R.Result` in `Ricemath_Special.Polygamma`, used as `PG.Hurwitz_Zeta (2.0, 1.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `S` is not finite or not above 1 (Invalid_Input `s`). `Q` is not finite or not above 0 (Invalid_Input `q`).

**Example:**

```ada
R1 : constant PG.R.Result := PG.Hurwitz_Zeta (2.0, 1.0);
```

### Zeta

**In plain words:** Gives the Riemann zeta function.

**Ada call:** `function Zeta (S : Real) return R.Result` in `Ricemath_Special.Polygamma`, used as `PG.Zeta (2.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `S` is NaN or infinite (Invalid_Input `s`). `S` is 1 (No_Value).

**Example:**

```ada
R1 : constant PG.R.Result := PG.Zeta (2.0);
```

### Zetac

**In plain words:** Gives zeta(s) minus 1. It stays exact for large `s`, where zeta(s) is close to 1.

**Ada call:** `function Zetac (S : Real) return R.Result` in `Ricemath_Special.Polygamma`, used as `PG.Zetac (10.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** As `Zeta`.

**Example:**

```ada
R1 : constant PG.R.Result := PG.Zetac (10.0);
```

### Dilog

**In plain words:** Gives the real dilogarithm Li_2(x).

**Ada call:** `function Dilog (X : Real) return R.Result` in `Ricemath_Special.Polygamma`, used as `PG.Dilog (0.5)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `X` is NaN, infinite or above 1 (Invalid_Input `x`).

**Example:**

```ada
R1 : constant PG.R.Result := PG.Dilog (0.5);
```

### Dirichlet_Eta

**In plain words:** Gives the Dirichlet eta function, (1 - 2^(1 - s)) zeta(s).

**Ada call:** `function Dirichlet_Eta (S : Real) return R.Result` in `Ricemath_Special.Polygamma`, used as `PG.Dirichlet_Eta (2.0)`.

**Parameter types:** `Real` is the float type of the instance (`Float` or `Long_Float`).

**Units:** none. All inputs and the result are plain numbers.

**Result:** `Ok` is True and `Value` holds the number.

**It fails when:** `S` is NaN or infinite (Invalid_Input `s`). The result is too large (No_Value).

**Example:**

```ada
R1 : constant PG.R.Result := PG.Dirichlet_Eta (2.0);
```

## Bulk calls and statistics

`Ricemath_Special.Bulk.Call_Batch` is the Ada form of `call_batch`.
`Call_Batch_Stats` also collects statistics through the C library, and
`Bulk_Stats_Merge` merges summaries from separate chunks. Both calls return
status codes as values; inspect each row status before using its output.
The caller owns the columns, output arrays and statistics storage. Initialize
each summary with `Initialize_Summary` and set `Bulk_Stats.Struct_Size` to
`Bulk_Stats'Size / System.Storage_Unit` before use. See
[the Ada README](../ada/README.md#bulk-calls-and-statistics) for the array and
storage requirements. `ada/tests/language_gaps_tests.adb` checks batch shape
errors, summary values and chunk merging.

## Fresnel, sine, cosine and exponential integrals

These functions are an Ada translation of the Rust modules `fresnel`, `trig_integrals` and `expint_ei`.
The packages are `Ricemath_Special.Fresnel_Trig` and `Ricemath_Special.Expint_Ei`. Each one is generic over a float type
and has the package `R` with the result type `R.Result`, as the other packages do. All inputs are plain real numbers with no unit.
The plain call comes first: `F.Fresnel_C (1.0)` gives 0.779893.

| Ada function | What it computes | Valid input |
|---|---|---|
| `Fresnel_C`, `Fresnel_S` | C(x) and S(x), odd | finite x |
| `Fresnel` | record `Fresnel_Result` with `S` and `C` | finite x |
| `Fresnel_F`, `Fresnel_G` | auxiliary f(x) and g(x) | finite x >= 0 |
| `Sin_Integral`, `Sin_Integral_Si` | Si(x), and si(x) = Si(x) - pi/2 | finite x |
| `Cos_Integral` | Ci(x) | finite x > 0 |
| `Cos_Integral_Cin` | Cin(x), even | finite x |
| `Sinh_Integral`, `Cosh_Integral` | Shi(x) (finite x) and Chi(x) (x > 0) | `No_Value` past about 713 |
| `Sin_Cos_Integral` | record `Sin_Cos_Result` with `Si` and `Ci` | finite x > 0 |
| `Trig_Integral_F`, `Trig_Integral_G` | auxiliary f(x) and g(x) | finite x > 0 |
| `Expint_Ein`, `Expint_Ei`, `Expint_Ei_Scaled` | Ein(x), Ei(x), exp(-x) Ei(x) | finite x; Ei(0) is minus infinity |
| `Log_Integral`, `Log_Integral_Offset` | li(x) (x >= 0), li(x) - li(2) (x >= 2) | finite x |

A bad input gives `Invalid_Input` with the name `x`. A result that is too large gives `No_Value`
(`Sinh_Integral` and `Cosh_Integral` past about 713, `Expint_Ei` above about 709.7, `Expint_Ein` below about -710).
A pair has the record type shown in the table; its `Ok` field is `False` for an error and then `Failure` holds the error.
The tests replay `tests/data/fresnel_trig/fresnel_trig.tsv` and `tests/data/ei/ei.tsv` in place (`ada/tests/fresnel_trig_tests.adb`).
The Fresnel and trigonometric rows use the relative bound 1.05e-15 of the Rust test plus 5 per cent. The rows of Ei at a
negative argument use twice the bound of the row, because they call the existing Ada `Expint_E1`.

```ada
package F is new Ricemath_Special.Fresnel_Trig (Long_Float);
C : constant F.R.Result := F.Fresnel_C (1.0);
P : constant F.Fresnel_Result := F.Fresnel (2.5);
```

## Complex zeta, Hardy Z, zeta zeros and Dirichlet L-functions

These functions are an Ada translation of the Rust module `zeta_complex`. The package is
`Ricemath_Special.Zeta_Complex`. It is generic over a float type and has the package `R` with the result type
`R.Result`. A complex value is the record `Complex_Result`: `Ok` is `True` and `Re`, `Im` hold the number, or `Ok` is
`False` and `Failure` holds the error. All values have no unit; `T` is in radians of the argument `1/2 + i t`.
The plain call comes first: `Z.Zeta_Complex (2.0, 0.0)` gives `Re` 1.644934. The constants are in
`Ricemath_Special.Zeta_Complex_Consts`, made by `tools/rs_consts_to_ada.py`.

| Ada function | What it computes | Valid input |
|---|---|---|
| `Zeta_Complex (Re, Im)` | zeta(s) as `Complex_Result` | `abs Re <= 200`, `abs Im <= 10000`, not s = 1 |
| `Hurwitz_Zeta_Complex (Re, Im, A)` | Hurwitz zeta(s, a) | `0 <= Re <= 200`, `abs Im <= 10000`, `0 < A <= 1000` |
| `Riemann_Siegel_Theta (T)` | theta(t) in radians | `abs T <= 1e6` |
| `Hardy_Z (T)` | Z(t), real and even | `abs T <= 1e6` |
| `Gram_Point (N)` | Gram point g_n | `-1 <= N <= 10001` |
| `Zeta_Zero (N)` | imaginary part of the n-th zero | `1 <= N <= 10000` |
| `Stieltjes_Gamma (K)` | Stieltjes constant gamma_k | `0 <= K <= 20` |
| `Make_Character (Q, N)` | `Character_Result` with the character of Conrey | `1 <= Q <= 1000`, `gcd (N, Q) = 1` |
| `Value (Chi, M)` | chi(m) as `Complex_Result` | any `M` |
| `Dirichlet_L (Re, Im, Chi)` | L(s, chi) | `0 <= Re <= 100`, `abs Im <= 1000` |

`Is_Principal`, `Is_Even`, `Order`, `Conductor` and `Modulus` read a `Dirichlet_Character`. A bad input gives
`Invalid_Input`. `No_Value` is returned at the pole `s = 1` (for `Dirichlet_L` only for the principal character) and
when a result does not fit the type. `Zeta_Zero` gives `No_Convergence` when the sign changes in the Gram block do not
agree with `N`. The tests replay `tests/data/zeta_complex/` in place with the bounds of the Rust test
(`ada/tests/zeta_complex_tests.adb`). Not in Ada: `riemann_siegel_theta_u` and `hardy_z_u`. The Ada measured forms call the
C library, and the C library does not have these two functions yet.

```ada
package Z is new Ricemath_Special.Zeta_Complex (Long_Float);
V : constant Z.Complex_Result := Z.Zeta_Complex (2.0, 0.0);
T : constant Z.R.Result := Z.Zeta_Zero (1);
```

## Measured numbers

A guide for all languages: [numbers with an uncertainty](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Use this section only when an input comes from a measurement and you want the standard deviation of the result. The package `Ricemath_Special.Uncertain` is separate: you add it with one `with` clause and one instance. **Plain calls do not change.** A plain call keeps its signature, its result type, its error texts and its result bits, and a program that never names this package is not affected.

The plain call and the measured call side by side (the plain call comes first):

```ada
with Ricemath_Special.Gamma;
with Ricemath_Special.Uncertain;

procedure Side_By_Side is
   package G is new Ricemath_Special.Gamma (Long_Float);
   package U is new Ricemath_Special.Uncertain (Long_Float);

   Plain : constant G.R.Result := G.Gamma (2.5);
   --  Plain call: a value or an error.

   Measured : constant U.Result := U.Gamma ((Value => 2.5, Std_Dev => 0.05));
   --  Measured call: one Measured (Value, Std_Dev) for each input, in the
   --  order of the plain function.
begin
   null;
end Side_By_Side;
```

The value of a measured result has the same bits as the plain result. `U.Std_Dev` gives the standard deviation of the result, and `Item.Gradient (1 .. Item.Count)` gives the partial derivatives in input order. `Std_Dev` 0 means an exact input, and all inputs exact give a standard deviation of 0. A `Std_Dev` that is negative, infinite or NaN gives an `Invalid_Input` error with the name `std_dev`. The inputs are independent. The calls cover the functions `Beta`, `Ln_Beta`, `Beta_Inc`, `Beta_Inc_Inv`, `Erf`, `Erfc`, `Erfcx`, `Dawson`, `Gamma`, `Ln_Gamma`, `Gamma_P`, `Gamma_Q`, `Gamma_P_Inv`, `Gamma_Q_Inv`, `Gamma_Ratio`, `Pochhammer`, `Digamma` and `Trigamma`. The package calls the C functions with the ending `_propagate`, so a program that uses it links the C library `ricemath_special_capi`.

### How to read the note

A result can carry a note. `U.Image (Item.Note)` shows it, and `U.Image (Item)` shows the number and the note.

- `near_limit: p` means that the nominal value of the input `p`, plus or minus 2 standard deviations, leaves the range of the input. The full result is returned, the call is a success, and no exception is raised. The note without a name is a place where the formula changes near the nominal point.
- `unavailable: <reason>` means that the output has no usable value. `U.Value` and `U.Std_Dev` raise the exception `U.Unavailable_Output` for such an output. A function with one output has no output left, and the call returns an error instead.

A nominal value outside the range of the input is an error, as in the plain call.

`Ricemath_Special.Uncertain` has measured forms of `Sin_Integral`, `Cos_Integral`, `Sinh_Integral`, `Cosh_Integral`, `Fresnel_C`, `Fresnel_S`, `Expint_Ein`, `Expint_Ei`, `Expint_Ei_Scaled`, `Log_Integral` and `Log_Integral_Offset`. Each takes one `Measured` value. The pairs and the auxiliary functions stay plain.

## Limits

The inverse error functions are not in the Ada package. Results can differ from the Rust crate in the last bits, because the Ada runtime has its own math functions. The tests hold each result within the same bounds as the Rust tests.

## Release notes

Newest first.

- This page documents the Ada package, a checked example and its Alire description.

## Licence

MIT or Apache-2.0, at your option.

### Measured forms of more functions

Each C function with a `_propagate` form has a Measured overload with the same name in `Ricemath_Special.Uncertain`. The 15 functions below were added last. Each has a plain call and a Measured call (`X.Y` is an input with a standard deviation `Y`). The plain call comes first, in the package of the plain function. The exact leading inputs of `Polygamma`, `Expint_En` and `Binomial_Cdf` are plain values and carry no deviation. Correlations are not passed: the inputs are independent.

```ada
--  Erfcx package (instance Ex): the plain call, then the Measured call.
P1 : constant Ex.R.Result := Ex.Erfi (1.0);
M1 : constant U.Result := U.Erfi ((Value => 1.0, Std_Dev => 0.02));
P2 : constant Ex.R.Result := Ex.Ln_Erfc (1.0);
M2 : constant U.Result := U.Ln_Erfc ((Value => 1.0, Std_Dev => 0.02));
P3 : constant Ex.R.Result := Ex.Normal_Cdf (1.0);
M3 : constant U.Result := U.Normal_Cdf ((Value => 1.0, Std_Dev => 0.02));
P4 : constant Ex.R.Result := Ex.Ln_Normal_Cdf (1.0);
M4 : constant U.Result := U.Ln_Normal_Cdf ((Value => 1.0, Std_Dev => 0.02));

--  Gamma_Ratio package (instance Gr).
P5 : constant Gr.R.Result := Gr.Ln_Pochhammer (3.0, 2.0);
M5 : constant U.Result :=
  U.Ln_Pochhammer ((3.0, 0.05), (2.0, 0.05));
P6 : constant Gr.R.Result := Gr.Binomial (10.0, 3.0);
M6 : constant U.Result := U.Binomial ((10.0, 0.1), (3.0, 0.1));
P7 : constant Gr.R.Result := Gr.Ln_Binomial (10.0, 3.0);
M7 : constant U.Result := U.Ln_Binomial ((10.0, 0.1), (3.0, 0.1));

--  Incomplete_Beta package (instance Ib).
P8 : constant Ib.R.Result := Ib.Beta_Inc_C (2.0, 3.0, 0.4);
M8 : constant U.Result :=
  U.Beta_Inc_C ((2.0, 0.05), (3.0, 0.05), (0.4, 0.01));
P9 : constant Ib.R.Result := Ib.Student_T_Cdf (5.0, 1.3);
M9 : constant U.Result := U.Student_T_Cdf ((5.0, 0.1), (1.3, 0.05));
P10 : constant Ib.R.Result := Ib.F_Cdf (4.0, 6.0, 1.5);
M10 : constant U.Result :=
  U.F_Cdf ((4.0, 0.1), (6.0, 0.1), (1.5, 0.05));
P11 : constant Ib.R.Result := Ib.F_Sf (4.0, 6.0, 1.5);
M11 : constant U.Result :=
  U.F_Sf ((4.0, 0.1), (6.0, 0.1), (1.5, 0.05));
P12 : constant Ib.R.Result := Ib.Binomial_Cdf (3.0, 10.0, 0.3);
M12 : constant U.Result :=
  U.Binomial_Cdf (3.0, 10.0, (0.3, 0.01));

--  Incomplete_Gamma package (instance Ig).
P13 : constant Ig.R.Result := Ig.Expint_E1 (1.5);
M13 : constant U.Result := U.Expint_E1 ((1.5, 0.05));
P14 : constant Ig.R.Result := Ig.Expint_En (2, 1.5);
M14 : constant U.Result := U.Expint_En (2, (1.5, 0.05));

--  Polygamma package (instance Pg).
P15 : constant Pg.R.Result := Pg.Polygamma (2, 1.5);
M15 : constant U.Result := U.Polygamma (2, (1.5, 0.05));
```

## Bessel functions of order 0 and 1

The package `Ricemath_Special.Bessel` (generic in `Real`) has 12 functions: `Bessel_J0`, `Bessel_J1`, `Bessel_Y0`, `Bessel_Y1`, `Bessel_I0`, `Bessel_I1`, `Bessel_I0e`, `Bessel_I1e`, `Bessel_K0`, `Bessel_K1`, `Bessel_K0e` and `Bessel_K1e`. Each takes `X : Real` and returns `R.Result`. The input is a plain number. The `e` forms give `exp(-|x|) I(x)` and `exp(x) K(x)`.

It fails when `X` is not finite (Invalid_Input `x`). For Y and K, `X` below 0 is Invalid_Input and `X` equal to 0 is No_Value. For I and K, a result that does not fit the type is No_Value.

## Bessel functions of all orders and spherical Bessel functions

`Ricemath_Special.Bessel` also has `Spherical_Bessel_J (N, X)` and `Spherical_Bessel_Y (N, X)`. They take `N : Natural` (at most 100000) and return `R.Result`. They fail with Invalid_Input `n` when `N` is too large, and with Invalid_Input `x` when `X` is not finite. `Spherical_Bessel_Y` needs `X` above 0: `X` equal to 0 is No_Value.

The procedures `Bessel_J_Fill`, `Bessel_Y_Fill`, `Bessel_I_Fill`, `Bessel_Ie_Fill`, `Bessel_K_Fill` and `Bessel_Ke_Fill` take `X` and an array `Values : out Real_Array`. They write the orders 0 to `Values'Length - 1` in one call. `Status` is a `R.Result`: when `Status.Ok` is False, it holds the error. More than 100001 values is Invalid_Input `out`.

## Airy functions

The generic package `Ricemath_Special.Airy` (generic in `Real`) has `Airy_Ai`, `Airy_Aip`, `Airy_Bi` and `Airy_Bip`. It has the scaled forms `Airy_Aie`, `Airy_Aipe`, `Airy_Bie` and `Airy_Bipe`. Each takes `X : Real` and returns `R.Result`. The scaled forms need `X` of 0 or more (Invalid_Input `x` otherwise). Every form fails with Invalid_Input `x` when `X` is not finite, and with No_Value when the result does not fit the type.

The procedures `Airy` and `Airy_Scaled` give the four values in a `Quad` record. The procedures `Airy_Ai_Zeros`, `Airy_Aip_Zeros`, `Airy_Bi_Zeros` and `Airy_Bip_Zeros` fill `Values` with the first zeros. More than 100000 values is Invalid_Input `out`. `tests/ada_special_coverage.rs` reads the C header and fails, with the name of the function, when one of the 33 functions of the Airy and Bessel list is not in the folder.

## Stable helper functions

The generic package `Ricemath_Special.Stable` has the 20 stable helper functions of the Rust module `stable`: `Log1p_Exp`, `Log1m_Exp`, `Log_Add_Exp`, `Log_Sub_Exp`, `Log_Sum_Exp`, `Log_Sum_Exp_Weighted`, `Logit`, `Expit`, `Log_Expit`, `Xlogy`, `Xlog1py`, `Entr`, `Rel_Entr`, `Sinc`, `Sinc_Pi`, `Cosm1`, `Exprel`, `Powm1`, `Sqrt1pm1`, `Log1pmx` and `Hypot3`. Instantiate it with a 32-bit or 64-bit float type. Inputs are dimensionless numbers. A function with a limited input returns a `Result` record: `Ok` is true and `Value` holds the number, or `Ok` is false and the error is set. `Log_Sum_Exp` takes one array. The test is `ada/tests/stable_tests.adb`. It replays `tests/data/stable.dat` and `stable_f32.dat` in place and tests `Logit (2)`. `Ricemath_Special.Uncertain` has measured forms of `Logit`, `Expit`, `Exprel`, `Log1pexp`, `Sinc` and `Xlogy`. The other stable helpers stay plain.

## Distribution functions

The generic package `Ricemath_Special.Distributions` (instantiate it with `Float` or `Long_Float`) has the 16 distribution functions of the Rust module `distributions`: `Chi2_Cdf`, `Chi2_Sf`, `Chi_Square_Quantile`, `Chi_Square_Quantile_Upper`, `Gamma_Dist_Cdf`, `Gamma_Dist_Sf`, `Gamma_Dist_Quantile`, `Poisson_Cdf`, `Poisson_Sf`, `Student_T_Sf`, `Student_T_Ppf`, `Student_T_Two_Sided_Quantile`, `F_Quantile`, `F_Quantile_Upper`, `Binomial_Sf` and `Neg_Binomial_Cdf`. The argument order is that of the Rust function. Inputs are plain numbers; `X`, `Scale` and the gamma quantile share one unit. Each function returns a `R.Result`: `Ok` is true and `Value` holds the number, or `Ok` is false and `Failure` is `Invalid_Input` with the name of the argument (shape arguments first) or `No_Value` for an infinite quantile or an overflow. No function is left out. The call is `D.Chi2_Cdf (2.0, 2.0)`, which gives 0.6321205588285577. The test is `ada/tests/distributions_tests.adb`: it replays `tests/data/distributions/distributions.tsv` in place at the tolerance of the Rust test and tests invalid inputs.

## Bessel real order and whole-order zeros

The generic package `Ricemath_Special.Bessel_Real` (generic in `Real`) has `Bessel_J_Nu`, `Bessel_Y_Nu`, `Bessel_I_Nu`, `Bessel_K_Nu`, `Bessel_I_Nu_Scaled` and `Bessel_K_Nu_Scaled`. They are the Ada forms of `bessel_j_nu`, `bessel_y_nu`, `bessel_i_nu`, `bessel_k_nu`, `bessel_i_nu_scaled` and `bessel_k_nu_scaled`. Each takes `Nu, X : Real` (`|Nu|` at most 200, `X` from 0 to 100000) and returns `R.Result`. The procedures `Bessel_JY_Nu` and `Bessel_IK_Nu` are the forms of `bessel_jy_nu` and `bessel_ik_nu`: they fill a `JY_Pair` or an `IK_Pair` record and set `Status`. An input outside the range is Invalid_Input `nu` or `x`. A region that the Rust code does not answer (for example `J` at `X = 0` with a negative non-whole order) is No_Value with the text "not supported".

The generic package `Ricemath_Special.Bessel_Zeros` has `Bessel_J_Zero`, `Bessel_Y_Zero` and `Bessel_J_Prime_Zero` (the Ada forms of `bessel_j_zero`, `bessel_y_zero` and `bessel_j_prime_zero`), each with `N` up to 100 and `K` from 1 to 1000. The procedure `Bessel_J_Zeros` is the form of `bessel_j_zeros`: it fills `Values` with the first zeros of `J_n` (at most 1000). The first zeros come from `Ricemath_Special.Bessel_Zeros_Table`, which `tools/bessel_zeros_ports/gen_tables.py` writes from `src/bessel_zeros_table.rs`. Both packages work in `Long_Float` inside and use `Ricemath_Special.Bessel` for the whole orders.

`Ricemath_Special.Uncertain` has measured forms `Bessel_J_Nu`, `Bessel_Y_Nu`, `Bessel_I_Nu`, `Bessel_K_Nu`, `Bessel_I_Nu_Scaled` and `Bessel_K_Nu_Scaled`, the Ada forms of `bessel_j_nu_u`, `bessel_y_nu_u`, `bessel_i_nu_u`, `bessel_k_nu_u`, `bessel_i_nu_scaled_u` and `bessel_k_nu_scaled_u`. `Nu` is a `Measured` value whose standard deviation is 0, and `X` carries the uncertainty. The pairs and the zero functions stay plain. `ada/tests/bessel_real_tests.adb` replays `tests/data/bessel_real/jy.tsv`, `tests/data/bessel_real/ik.tsv` and `tests/data/bessel_zeros/zeros.tsv` with the tolerances of the Rust tests, and tests invalid input for each function.

## Technical notes

### Tests

From the repository root, `tools/gate.sh` runs all checks and ends with `GATE GREEN`. The Ada steps build with warnings as errors, check the format, run `gnatcheck` and `gnatprove`, and run the AUnit tests for `Float` and `Long_Float`. `Docs_Tests` checks this page: the example code, the example output, and a section for each public function.

`tests/ada_uncertain_coverage.rs` runs in the gate. It reads the C header and `ada/ricemath_special-uncertain.ads` and fails, with the name of the function, when a function with a `_u` or `_propagate` form has no Measured overload in Ada.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
