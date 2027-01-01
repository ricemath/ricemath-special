# ricemath-special for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-special/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-special/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-special/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-special/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

This library calculates real special functions for science, engineering and statistics.
It includes gamma and beta functions, error functions, probability tails and their inverses.
Each function has a `double` form and a `float` overload. The float form calculates in float precision.
It needs Java 22 or later. The jar includes the native C library and has no Java dependency.

### functionCount

`int Special.functionCount()` returns the number of bulk functions.

### functionName

`String Special.functionName(int function)` returns the C name for an id from zero through
`functionCount() - 1`. An invalid id throws `SpecialException` with kind `INVALID_INPUT`.
`BulkStatistics.merge` joins summaries when both objects were made with `summaryOnly()`.

## Install

Install it with Maven: `com.ricemath:ricemath-special:0.1.2`, or with Gradle: `implementation 'com.ricemath:ricemath-special:0.1.2'`. If the registry does not have this version, build it from the source. Run these commands in a copy of this repository:

```sh
cargo build --release -p ricemath-special-capi
mkdir -p build/classes
javac --release 22 -d build/classes java/src/main/java/com/ricemath/special/*.java
jar --create --file ricemath-special.jar -C build/classes .
```

The C library is `target/release/libricemath_special_capi.so` (`.dylib` on macOS, `ricemath_special_capi.dll` on Windows).
Tell Java where it is with the system property `ricemath.special.lib`:

```sh
javac --release 22 -cp ricemath-special.jar Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.special.lib=target/release/libricemath_special_capi.so -cp ricemath-special.jar:. Example
```

Maven dependency:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-special</artifactId>
  <version>0.1.2</version>
</dependency>
```

The jar contains Linux (glibc) x86_64 and aarch64, macOS x86_64 and aarch64,
and Windows x86_64. Windows aarch64 is not bundled.
Run Java with `--enable-native-access=ALL-UNNAMED`.

The loader uses the system property `ricemath.special.lib` first, then the environment variable
`RICEMATH_SPECIAL_LIB`. A nonempty explicit path must load successfully; a bad explicit path reports an error.
Otherwise it loads `native/<os>-<arch>/<file>` from the jar. It extracts the file into a private
process temporary directory, unloads it at JVM shutdown, then removes the file and directory.
For source builds without bundled resources, supported platforms can use the system library path.
A missing platform error names the platform and the `ricemath.special.lib` override property.
No C library installation is needed for the bundled platforms.

To compile the example against the jar:

```sh
javac --release 22 -cp ricemath-special-0.1.2.jar Example.java
java --enable-native-access=ALL-UNNAMED -cp ricemath-special-0.1.2.jar:. Example
```

Use `;` instead of `:` between class path entries on Windows.

## Complete example

Save this as `Example.java`:

```java
import com.ricemath.special.Special;
import com.ricemath.special.SpecialException;

public class Example {
    public static void main(String[] args) {
        System.out.println("gamma(5) = " + Special.gamma(5.0));
        try {
            Special.beta(2.0, -1.0);
        } catch (SpecialException error) {
            System.out.println(error.kind + ": " + error.field);
        }
    }
}
```

Output:

```text
gamma(5) = 24.0
INVALID_INPUT: b
```

## Read an error

A failed calculation throws `SpecialException`, an unchecked exception.
Its `kind` is `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
Read `field` for the core argument name and `reason` for its explanation.
`argumentPosition` is the zero-based position in the C signature, or -1 if absent.
The exception also exposes `code`, `set`, `expected`, `found`, `index`, `expectedValue` and `foundValue`.
These copy every field of the C error detail. This library leaves `set` and the numeric detail fields at zero.
Unsigned 64-bit fields use Java long bits; use `Long.toUnsignedString` to display them.
The message includes the kind and every detail field. Successful calculations return only a value.
The example catches an invalid second beta argument and continues normally.

## Bulk call

`Special.callArray(name, double[]... columns)` calculates a whole column with one call into the C library.
It gives a `BulkResult`: `value()` and `status()` (0 value, 1 invalid input, 2 no value, 3 no convergence).
A bad row has NaN. A column of length 1 is used for every row. A wrong call throws `SpecialException`.

```java bulk
BulkResult out = Special.callArray("ln_gamma", new double[] {1, 2.5, Double.NaN, 4});
```

## Functions

All inputs and results are dimensionless, except that a normal standard score measures standard deviations.
Every floating input must be finite. Each call closes its own native storage before returning.
Calls can run at the same time on different threads. The library mapping stays open for the life of the JVM.
No C functions are excluded. The header has no slice arguments, callbacks or returned result structs.
For `expintEn` and `polygamma`, the order `n` is a Java `long` representing an unsigned 32-bit integer.
The library may reject orders within that representation if the mathematical method does not support them.

### gamma

`double gamma(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

**Inputs:**
- `x`: a real number, no unit. It must be finite (not NaN and not infinite).

**Result:** The value of gamma at `x`. It is negative for some negative `x`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The result is larger than the biggest number of the type (no value); for `f64` this starts at about `x = 171.62`.


### lnGamma

`double lnGamma(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).


### gammaSign

`double gammaSign(double x)` and a `float` overload with float arguments.

**In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** `1` if gamma(x) is positive, `-1` if it is negative.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).


### digamma

`double digamma(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of digamma at `x`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).


### trigamma

`double trigamma(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of trigamma at `x`. It is positive for `x > 0`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).


### erf

`double erf(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A value from -1 to 1. It is 0 at `x = 0`.

**It fails when:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare.


### erfc

`double erfc(double x)` and a `float` overload with float arguments.

**In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A value from 0 to 2.

**It fails when:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare.


### erfcx

`double erfcx(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A positive value. It is 1 at `x = 0`.

**It fails when:** `x` is not finite (invalid input). The result is larger than the biggest number of the type, for a very negative `x` (no value). The continued fraction does not converge (no convergence).


### dawson

`double dawson(double x)` and a `float` overload with float arguments.

**In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.

**It fails when:** `x` is not finite (invalid input).


### erfInv

`double erfInv(double p)` and a `float` overload with float arguments.

**In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

**Inputs:**
- `p`: a value of the error function, no unit. It must be finite and from -1 to 1.

**Result:** The `x` with `erf(x) = p`.

**It fails when:** `p` is not finite or is outside -1 to 1 (invalid input). `p` is exactly -1 or 1 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence).


### erfcInv

`double erfcInv(double q)` and a `float` overload with float arguments.

**In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

**Inputs:**
- `q`: a value of the complementary error function, no unit. It must be finite and from 0 to 2.

**Result:** The `x` with `erfc(x) = q`.

**It fails when:** `q` is not finite or is outside 0 to 2 (invalid input). `q` is exactly 0 or 2 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence).


### beta

`double beta(double a, double b)` and a `float` overload with float arguments.

**In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.

**Result:** The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value).


### lnBeta

`double lnBeta(double a, double b)` and a `float` overload with float arguments.

**In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.

**Result:** The value of ln(beta(a, b)).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is not finite in the type (no value).


### gammaRatio

`double gammaRatio(double a, double b)` and a `float` overload with float arguments.

**In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

**Inputs:**
- `a`: no unit. It must be finite and greater than 0.
- `b`: no unit. It must be finite and greater than 0.

**Result:** The value of gamma(a) / gamma(b).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value).


### pochhammer

`double pochhammer(double x, double n)` and a `float` overload with float arguments.

**In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

**Inputs:**
- `x`: start of the product, no unit. It must be finite and greater than 0.
- `n`: count of factors, no unit. It must be finite and at least 0.

**Result:** The value of gamma(x + n) / gamma(x).

**It fails when:** `x` is not finite or not above 0 (invalid input). `n` is not finite or below 0 (invalid input). The result is larger than the biggest number of the type (no value).


### gammaP

`double gammaP(double a, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `x`: upper limit, no unit. It must be finite and at least 0.

**Result:** A value from 0 to 1 (the regularized lower incomplete gamma function).

**It fails when:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value).


### gammaQ

`double gammaQ(double a, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `x`: lower limit, no unit. It must be finite and at least 0.

**Result:** A value from 0 to 1. It is `1 - gamma_p(a, x)`.

**It fails when:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value).


### gammaPInv

`double gammaPInv(double a, double p)` and a `float` overload with float arguments.

**In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `p`: a chance, no unit. It must be finite and from 0 to 1.

**Result:** The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0.

**It fails when:** `a` or `p` is not valid (invalid input). `p` is exactly 1 (no value, because the answer is infinite). The solver does not converge (no convergence).


### gammaQInv

`double gammaQInv(double a, double q)` and a `float` overload with float arguments.

**In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `q`: a chance, no unit. It must be finite and from 0 to 1.

**Result:** The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1.

**It fails when:** `a` or `q` is not valid (invalid input). `q` is exactly 0 (no value, because the answer is infinite). The solver does not converge (no convergence).


### betaInc

`double betaInc(double a, double b, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.
- `x`: upper limit, no unit. It must be finite and from 0 to 1.

**Result:** A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`.

**It fails when:** `a`, `b` or `x` is not valid (invalid input). The continued fraction does not converge (no convergence). The result is not finite (no value).


### betaIncInv

`double betaIncInv(double a, double b, double p)` and a `float` overload with float arguments.

**In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.
- `p`: a chance, no unit. It must be finite and from 0 to 1. Do not use percent.

**Result:** The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`.

**It fails when:** `a`, `b` or `p` is not valid (invalid input). The solver does not converge (no convergence). A step has no finite value (no value).


### erfi

`double erfi(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the imaginary error function as a real value. Use it for integrals of exp(t squared).

**Inputs:** x is any finite real number. All values have no unit.

**Result:** The real integral 2/sqrt(pi) times the integral from 0 to x of exp(t squared).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### lnErfc

`double lnErfc(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the natural logarithm of the complementary error function. Use it for small tails that would round to zero.

**Inputs:** x is any finite real number. All values have no unit.

**Result:** ln(erfc(x)).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### normalCdf

`double normalCdf(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the chance that a standard normal value is at or below x.

**Inputs:** x is a finite standard score, measured in standard deviations from the mean. All values have no unit.

**Result:** A probability between 0 and 1.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### lnNormalCdf

`double lnNormalCdf(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the natural logarithm of the standard normal lower-tail chance.

**Inputs:** x is a finite standard score, measured in standard deviations from the mean. All values have no unit.

**Result:** ln(P(Z <= x)) for a standard normal Z.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### normalQuantile

`double normalQuantile(double p)` and a `float` overload with float arguments.

**In plain words:** Gives the standard normal value at a lower-tail chance.

**Inputs:** p is a finite probability strictly between 0 and 1. All values have no unit.

**Result:** The standard score x with P(Z <= x) = p.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### normalQuantileUpper

`double normalQuantileUpper(double q)` and a `float` overload with float arguments.

**In plain words:** Gives the standard normal value at an upper-tail chance.

**Inputs:** q is a finite probability strictly between 0 and 1. All values have no unit.

**Result:** The standard score x with P(Z > x) = q.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### lnNormalQuantile

`double lnNormalQuantile(double ln_p)` and a `float` overload with float arguments.

**In plain words:** Gives the standard normal value from the logarithm of a lower-tail chance.

**Inputs:** ln_p is finite and strictly negative. All values have no unit.

**Result:** The standard score x with ln(P(Z <= x)) = ln_p.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### binomial

`double binomial(double n, double k)` and a `float` overload with float arguments.

**In plain words:** Gives the number of ways to choose k objects from n objects.

**Inputs:** n and k are finite real numbers with n > -1, k > -1 and n - k > -1. Whole numbers with 0 <= k <= n give the usual count. All values have no unit.

**Result:** The binomial coefficient n choose k.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### lnBinomial

`double lnBinomial(double n, double k)` and a `float` overload with float arguments.

**In plain words:** Gives the natural logarithm of the number of ways to choose k objects from n objects.

**Inputs:** n and k are finite real numbers with n > -1, k > -1 and n - k > -1. Whole numbers with 0 <= k <= n give the usual count. All values have no unit.

**Result:** ln(n choose k).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### lnPochhammer

`double lnPochhammer(double x, double n)` and a `float` overload with float arguments.

**In plain words:** Gives the natural logarithm of the rising factorial.

**Inputs:** x is finite and positive; n is finite and nonnegative. All values have no unit.

**Result:** ln(Gamma(x + n) / Gamma(x)).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### betaIncC

`double betaIncC(double a, double b, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the upper-tail chance of a beta distribution directly. Use it to keep a small tail accurate.

**Inputs:** a and b are finite positive shapes; x is finite and between 0 and 1. All values have no unit.

**Result:** 1 - I_x(a, b), without subtracting the lower tail from 1.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### studentTCdf

`double studentTCdf(double df, double t)` and a `float` overload with float arguments.

**In plain words:** Gives the chance that a Student t value is at or below t.

**Inputs:** df is finite and positive, the degrees of freedom; t is any finite standard score. All values have no unit.

**Result:** P(T <= t), a probability between 0 and 1.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### fCdf

`double fCdf(double d1, double d2, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the chance that an F value is at or below x.

**Inputs:** d1 and d2 are finite positive degrees of freedom; x is finite and nonnegative. All values have no unit.

**Result:** P(F <= x), a probability between 0 and 1.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### fSf

`double fSf(double d1, double d2, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the chance that an F value is above x. Use it for a small upper tail.

**Inputs:** d1 and d2 are finite positive degrees of freedom; x is finite and nonnegative. All values have no unit.

**Result:** P(F > x), a probability between 0 and 1.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### binomialCdf

`double binomialCdf(double k, double n, double p)` and a `float` overload with float arguments.

**In plain words:** Gives the chance of at most k successes in n trials.

**Inputs:** k is a finite whole number; n is a finite nonnegative whole number; p is a finite success probability from 0 to 1. All values have no unit.

**Result:** P(X <= k), including 0 below the support and 1 at or above n.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### expintEn

`double expintEn(long n, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the generalized exponential integral of order n.

**Inputs:** n is an integer from 0 to 4294967295, passed as a Java long; x is finite and nonnegative. All values have no unit.

**Result:** The integral from 1 to infinity of exp(-x t) / t^n. At x = 0 it needs n > 1.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### expintE1

`double expintE1(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the exponential integral of order 1.

**Inputs:** x is finite and strictly positive. All values have no unit.

**Result:** The integral from x to infinity of exp(-t) / t.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### polygamma

`double polygamma(long n, double x)` and a `float` overload with float arguments.

**In plain words:** Gives a derivative of digamma of order n.

**Inputs:** n is an integer from 0 to 64, passed as a Java long; x is finite. Orders 0 and 1 accept negative nonintegers; higher orders need x > 0. All values have no unit.

**Result:** The order n derivative of digamma. Poles and overflow have no value.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### hurwitzZeta

`double hurwitzZeta(double s, double q)` and a `float` overload with float arguments.

**In plain words:** Gives the sum of inverse powers starting at q.

**Inputs:** s is finite and greater than 1; q is finite and positive. All values have no unit.

**Result:** The sum of (q + k)^(-s) for whole k from 0 to infinity.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### zeta

`double zeta(double s)` and a `float` overload with float arguments.

**In plain words:** Gives the Riemann zeta function and its real continuation.

**Inputs:** s is finite and different from 1. All values have no unit.

**Result:** The sum of k^(-s) from k = 1 to infinity when s > 1, and its real continuation elsewhere.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### zetac

`double zetac(double s)` and a `float` overload with float arguments.

**In plain words:** Gives zeta minus 1 while retaining small positive tails.

**Inputs:** s is finite and different from 1. All values have no unit.

**Result:** zeta(s) - 1.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### dilog

`double dilog(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the real dilogarithm.

**Inputs:** x is finite and no greater than 1. All values have no unit.

**Result:** Li_2(x), the integral from 0 to x of -ln(1 - t) / t.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### dirichletEta

`double dirichletEta(double s)` and a `float` overload with float arguments.

**In plain words:** Gives the alternating power sum and its real continuation.

**Inputs:** s is any finite real number. All values have no unit.

**Result:** (1 - 2^(1-s)) times zeta(s), with ln(2) at s = 1.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### struveH0

`double struveH0(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Struve function of order 0.

**Inputs:** x is any finite real number. All values have no unit.

**Result:** H0(x), an odd function.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### struveH1

`double struveH1(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Struve function of order 1.

**Inputs:** x is any finite real number. All values have no unit.

**Result:** H1(x), an even function.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### struveL0

`double struveL0(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the modified Struve function of order 0.

**Inputs:** x is any finite real number. All values have no unit.

**Result:** L0(x), an odd function that grows exponentially.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### struveL1

`double struveL1(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the modified Struve function of order 1.

**Inputs:** x is any finite real number. All values have no unit.

**Result:** L1(x), an even function that grows exponentially.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### version

`String version()` gives the version of the loaded C library. It has no input or unit.

### errorKind

`SpecialException.Kind errorKind(int code)` decodes a C error code. It returns `OK` for success.
The input is an encoded C code, with no unit. Calculation methods throw an exception instead of returning a code.

### errorKindName

`String errorKindName(int code)` gives the C name, such as `invalid_input`, for an encoded C code.
The input and output have no unit.

### besselJ0

`double besselJ0(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 0 form of [bessel_jn](#bessel_jn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_jn](#bessel_jn) for the limits.

**Result:** The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### besselJ1

`double besselJ1(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 1 form of [bessel_jn](#bessel_jn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_jn](#bessel_jn) for the limits.

**Result:** The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### besselY0

`double besselY0(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 0 form of [bessel_yn](#bessel_yn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_yn](#bessel_yn) for the limits.

**Result:** The value of Y.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### besselY1

`double besselY1(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 1 form of [bessel_yn](#bessel_yn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_yn](#bessel_yn) for the limits.

**Result:** The value of Y.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### besselI0

`double besselI0(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 0 form of [bessel_in](#bessel_in) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_in](#bessel_in) for the limits.

**Result:** The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there.

### besselI1

`double besselI1(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 1 form of [bessel_in](#bessel_in) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_in](#bessel_in) for the limits.

**Result:** The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there.

### besselI0e

`double besselI0e(double x)` and a `float` overload with float arguments.

**In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 0 form of [bessel_ine](#bessel_ine) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_ine](#bessel_ine) for the limits.

**Result:** The scaled value of I.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### besselI1e

`double besselI1e(double x)` and a `float` overload with float arguments.

**In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 1 form of [bessel_ine](#bessel_ine) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_ine](#bessel_ine) for the limits.

**Result:** The scaled value of I.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### besselK0

`double besselK0(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 0 form of [bessel_kn](#bessel_kn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_kn](#bessel_kn) for the limits.

**Result:** The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### besselK1

`double besselK1(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 1 form of [bessel_kn](#bessel_kn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_kn](#bessel_kn) for the limits.

**Result:** The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### besselK0e

`double besselK0e(double x)` and a `float` overload with float arguments.

**In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 0 form of [bessel_kne](#bessel_kne) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_kne](#bessel_kne) for the limits.

**Result:** The scaled value of K.

**It fails when:** As [bessel_kn](#bessel_kn), but it does not fall to 0.

### besselK1e

`double besselK1e(double x)` and a `float` overload with float arguments.

**In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 1 form of [bessel_kne](#bessel_kne) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_kne](#bessel_kne) for the limits.

**Result:** The scaled value of K.

**It fails when:** As [bessel_kn](#bessel_kn), but it does not fall to 0.

### airyAi

`double airyAi(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Airy function `Ai(x)`, the solution that goes to 0 for large positive `x`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Ai(x)`. It underflows to 0 above about `x = 105`; use [airy_aie](#airy_aie) there.

**It fails when:** `x` is not finite (invalid input).

### airyAip

`double airyAip(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the derivative `Ai'(x)` of the Airy function `Ai`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Ai'(x)`.

**It fails when:** `x` is not finite (invalid input).

### airyBi

`double airyBi(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Airy function `Bi(x)`, the solution that grows for large positive `x`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Bi(x)`.

**It fails when:** `x` is not finite (invalid input), or `Bi` does not fit in the type (above about `x = 104` for `f64`; no value).

### airyBip

`double airyBip(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the derivative `Bi'(x)` of the Airy function `Bi`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Bi'(x)`.

**It fails when:** `x` is not finite (invalid input), or the result does not fit in the type (no value).

### airyAie

`double airyAie(double x)` and a `float` overload with float arguments.

**In plain words:** Gives `exp(2/3 x^(3/2)) Ai(x)`, the scaled `Ai`, so that it does not underflow.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value; it is near `1 / (2 sqrt(pi) x^(1/4))` for large `x`.

**It fails when:** `x` is negative or not finite (invalid input).

### airyAipe

`double airyAipe(double x)` and a `float` overload with float arguments.

**In plain words:** Gives `exp(2/3 x^(3/2)) Ai'(x)`, the scaled derivative of `Ai`.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value.

**It fails when:** `x` is negative or not finite (invalid input).

### airyBie

`double airyBie(double x)` and a `float` overload with float arguments.

**In plain words:** Gives `exp(-2/3 x^(3/2)) Bi(x)`, the scaled `Bi`, so that it does not overflow.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value; it is near `1 / (sqrt(pi) x^(1/4))` for large `x`.

**It fails when:** `x` is negative or not finite (invalid input).

### airyBipe

`double airyBipe(double x)` and a `float` overload with float arguments.

**In plain words:** Gives `exp(-2/3 x^(3/2)) Bi'(x)`, the scaled derivative of `Bi`.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value.

**It fails when:** `x` is negative or not finite (invalid input).

### besselJn

`double besselJn(int n, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna.

**Inputs:**
- `n`: the order, a whole number with `-100000 <= n <= 100000`.
- `x`: a real number, no unit, finite.

**Result:** The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### besselYn

`double besselYn(int n, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, greater than 0.

**Result:** The value of Y.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### besselIn

`double besselIn(int n, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, finite.

**Result:** The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there.

### besselIne

`double besselIne(int n, double x)` and a `float` overload with float arguments.

**In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, finite.

**Result:** The scaled value of I.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### besselKn

`double besselKn(int n, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, greater than 0.

**Result:** The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### besselKne

`double besselKne(int n, double x)` and a `float` overload with float arguments.

**In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, greater than 0.

**Result:** The scaled value of K.

**It fails when:** As [bessel_kn](#bessel_kn), but it does not fall to 0.

### sphericalBesselJ

`double sphericalBesselJ(long n, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the spherical Bessel function j of integer order `n`. Use it for waves in three dimensions and for scattering.

**Inputs:**
- `n`: the order, a whole number from 0 to 100000.
- `x`: a real number, no unit, finite.

**Result:** The value of j. `j(n, -x) = (-1)^n j(n, x)`.

**It fails when:** `x` is not finite or `n` is above 100000 (invalid input).

### sphericalBesselY

`double sphericalBesselY(long n, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the spherical Bessel function y of integer order `n`; the second solution, which grows at 0.

**Inputs:**
- `n`: the order, a whole number from 0 to 100000.
- `x`: a real number, no unit, greater than 0.

**Result:** The value of y.

**It fails when:** `x` is negative or not finite, or `n` is above 100000 (invalid input). `x` is 0 or the result is too large (no value).

### besselJFill

`double[] besselJFill(double x, int count)` and a `float` overload with float arguments.

**In plain words:** Fills a caller-owned slice `out` with J of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_jn](#bessel_jn) with `n = k`. The recurrence runs in the stable direction (stable direction: backward for large orders).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### besselYFill

`double[] besselYFill(double x, int count)` and a `float` overload with float arguments.

**In plain words:** Fills a caller-owned slice `out` with Y of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_yn](#bessel_yn) with `n = k`. The recurrence runs in the stable direction (forward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### besselIFill

`double[] besselIFill(double x, int count)` and a `float` overload with float arguments.

**In plain words:** Fills a caller-owned slice `out` with I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_in](#bessel_in) with `n = k`. The recurrence runs in the stable direction (backward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### besselIeFill

`double[] besselIeFill(double x, int count)` and a `float` overload with float arguments.

**In plain words:** Fills a caller-owned slice `out` with the scaled I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_ine](#bessel_ine) with `n = k`. The recurrence runs in the stable direction (backward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### besselKFill

`double[] besselKFill(double x, int count)` and a `float` overload with float arguments.

**In plain words:** Fills a caller-owned slice `out` with K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_kn](#bessel_kn) with `n = k`. The recurrence runs in the stable direction (forward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### besselKeFill

`double[] besselKeFill(double x, int count)` and a `float` overload with float arguments.

**In plain words:** Fills a caller-owned slice `out` with the scaled K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_kne](#bessel_kne) with `n = k`. The recurrence runs in the stable direction (forward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### airy

`double[] airy(double x)` and a `float` overload with float arguments.

**In plain words:** Gives `Ai(x)`, `Ai'(x)`, `Bi(x)` and `Bi'(x)` in one call.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** A tuple `(Ai, Ai', Bi, Bi')`.

**It fails when:** `x` is not finite (invalid input), or `Bi` or `Bi'` does not fit in the type (no value).

### airyScaled

`double[] airyScaled(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the four scaled values `(exp(z) Ai, exp(z) Ai', exp(-z) Bi, exp(-z) Bi')`, `z = 2/3 x^(3/2)`, in one call.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** A tuple of the four scaled values.

**It fails when:** `x` is negative or not finite (invalid input).

### airyAiZeros

`double[] airyAiZeros(double[] out)` and a `float` overload with float arguments.

**In plain words:** Fills a slice with the first zeros of `Ai`, from the nearest to 0 downward. All are negative.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**It fails when:** `out` is longer than 100000 (invalid input), or a refinement does not converge.

### airyAipZeros

`double[] airyAipZeros(double[] out)` and a `float` overload with float arguments.

**In plain words:** Fills a slice with the first zeros of `Ai'`, from the nearest to 0 downward. All are negative.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**It fails when:** `out` is longer than 100000 (invalid input), or a refinement does not converge.

### airyBiZeros

`double[] airyBiZeros(double[] out)` and a `float` overload with float arguments.

**In plain words:** Fills a slice with the first zeros of `Bi`, from the nearest to 0 downward. All are negative.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**It fails when:** `out` is longer than 100000 (invalid input), or a refinement does not converge.

### airyBipZeros

`double[] airyBipZeros(double[] out)` and a `float` overload with float arguments.

**In plain words:** Fills a slice with the first zeros of `Bi'`, from the nearest to 0 downward. All are negative.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**It fails when:** `out` is longer than 100000 (invalid input), or a refinement does not converge.

### hyp1f1

`double hyp1f1(double a, double b, double x)` and a `float` overload with float arguments.

**In plain words:** Gives Kummer's function M(a, b, x), the sum of the series (a)(a+1)... x^s / ((b)(b+1)... s!).

**Inputs:** a, b, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### hyp1f1Regularized

`double hyp1f1Regularized(double a, double b, double x)` and a `float` overload with float arguments.

**In plain words:** Gives M(a, b, x) divided by gamma(b). Unlike [hyp1f1](#hyp1f1) it has a finite value also when `b` is 0, -1, -2, ...

**Inputs:** a, b, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### hyperu

`double hyperu(double a, double b, double x)` and a `float` overload with float arguments.

**In plain words:** Gives Tricomi's function U(a, b, x), the second solution of Kummer's equation, which decays like x^(-a) for large x.

**Inputs:** a, b, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### hyp2f1

`double hyp2f1(double a, double b, double c, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Gauss hypergeometric function `F(a, b; c; x)`.

**Inputs:** a, b, c, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### hyp2f1Regularized

`double hyp2f1Regularized(double a, double b, double c, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the regularized Gauss hypergeometric function `F(a, b; c; x) / Gamma(c)`.

**Inputs:** a, b, c, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### polylog

`double polylog(double s, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the polylogarithm `Li_s(x)` of real order `s` for real `x` up to 1.

**Inputs:** s, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### fermiDirac

`double fermiDirac(double s, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Fermi-Dirac integral `F_s(x)` of order `s`: the integral of `t^s / (e^(t-x) + 1)` from 0 to infinity, divided by `Gamma(s+1)`.

**Inputs:** s, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### fermiDiracMinusHalf

`double fermiDiracMinusHalf(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Fermi-Dirac integral of order -1/2, with the factor `1/Gamma(1/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

**Inputs:** x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### fermiDiracHalf

`double fermiDiracHalf(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Fermi-Dirac integral of order 1/2, with the factor `1/Gamma(3/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

**Inputs:** x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### fermiDiracThreeHalves

`double fermiDiracThreeHalves(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Fermi-Dirac integral of order 3/2, with the factor `1/Gamma(5/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

**Inputs:** x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### boseEinstein

`double boseEinstein(double s, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Bose-Einstein integral `G_s(x)` of order `s`: the integral of `t^s / (e^(t-x) - 1)` from 0 to infinity, divided by `Gamma(s+1)`.

**Inputs:** s, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### lnHyp1f1

`double[] lnHyp1f1(double a, double b, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the natural logarithm of the absolute value of M(a, b, x), and the sign of M.

**Inputs:** a, b, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** An array of two values: ln|M| and the sign of M (1 or -1).

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### log1pexp

`double log1pexp(double x)` and a `float` overload with float arguments.

**In plain words:** Gives ln(1 + e^x). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### log1mexp

`double log1mexp(double x)` and a `float` overload with float arguments.

**In plain words:** Gives ln(1 - e^x) for x at most 0. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### logaddexp

`double logaddexp(double a, double b)` and a `float` overload with float arguments.

**In plain words:** Gives ln(e^a + e^b). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### logsubexp

`double logsubexp(double a, double b)` and a `float` overload with float arguments.

**In plain words:** Gives ln(e^a - e^b) for a at least b. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### logit

`double logit(double p)` and a `float` overload with float arguments.

**In plain words:** Gives ln(p / (1 - p)). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### expit

`double expit(double x)` and a `float` overload with float arguments.

**In plain words:** Gives 1 / (1 + e^-x), the logistic function. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### logExpit

`double logExpit(double x)` and a `float` overload with float arguments.

**In plain words:** Gives ln(expit(x)). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### xlogy

`double xlogy(double x, double y)` and a `float` overload with float arguments.

**In plain words:** Gives x ln y, with 0 when x = 0. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### xlog1py

`double xlog1py(double x, double y)` and a `float` overload with float arguments.

**In plain words:** Gives x ln(1 + y), with 0 when x = 0. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### entr

`double entr(double x)` and a `float` overload with float arguments.

**In plain words:** Gives -x ln x. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### relEntr

`double relEntr(double x, double y)` and a `float` overload with float arguments.

**In plain words:** Gives x ln(x / y). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### sinc

`double sinc(double x)` and a `float` overload with float arguments.

**In plain words:** Gives sin(x) / x. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### sincPi

`double sincPi(double x)` and a `float` overload with float arguments.

**In plain words:** Gives sin(pi x) / (pi x), the NumPy sinc. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### cosm1

`double cosm1(double x)` and a `float` overload with float arguments.

**In plain words:** Gives cos(x) - 1. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### exprel

`double exprel(double x)` and a `float` overload with float arguments.

**In plain words:** Gives (e^x - 1) / x. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### powm1

`double powm1(double x, double y)` and a `float` overload with float arguments.

**In plain words:** Gives x^y - 1. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### sqrt1pm1

`double sqrt1pm1(double x)` and a `float` overload with float arguments.

**In plain words:** Gives sqrt(1 + x) - 1. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### log1pmx

`double log1pmx(double x)` and a `float` overload with float arguments.

**In plain words:** Gives ln(1 + x) - x. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### hypot3

`double hypot3(double x, double y, double z)` and a `float` overload with float arguments.

**In plain words:** Gives sqrt(x^2 + y^2 + z^2). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### logsumexp

`double logsumexp(double[] x)` and a `float` overload. The array goes to C as a pointer and a length.

**In plain words:** Gives ln(sum of e^x) without overflow. An empty array gives negative infinity.

### logsumexpWeighted

`double[] logsumexpWeighted(double[] x, double[] w)` and a `float` overload. The result holds the log of the absolute value and the sign.

**In plain words:** Gives ln|sum of w e^x| and the sign of the sum. The arrays must have the same length.

### log1pexp

`double log1pexp(double x)` and a `float` overload with float arguments.

**In plain words:** Gives ln(1 + e^x). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### log1mexp

`double log1mexp(double x)` and a `float` overload with float arguments.

**In plain words:** Gives ln(1 - e^x) for x at most 0. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### logaddexp

`double logaddexp(double a, double b)` and a `float` overload with float arguments.

**In plain words:** Gives ln(e^a + e^b). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### logsubexp

`double logsubexp(double a, double b)` and a `float` overload with float arguments.

**In plain words:** Gives ln(e^a - e^b) for a at least b. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### logit

`double logit(double p)` and a `float` overload with float arguments.

**In plain words:** Gives ln(p / (1 - p)). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### expit

`double expit(double x)` and a `float` overload with float arguments.

**In plain words:** Gives 1 / (1 + e^-x), the logistic function. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### logExpit

`double logExpit(double x)` and a `float` overload with float arguments.

**In plain words:** Gives ln(expit(x)). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### xlogy

`double xlogy(double x, double y)` and a `float` overload with float arguments.

**In plain words:** Gives x ln y, with 0 when x = 0. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### xlog1py

`double xlog1py(double x, double y)` and a `float` overload with float arguments.

**In plain words:** Gives x ln(1 + y), with 0 when x = 0. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### entr

`double entr(double x)` and a `float` overload with float arguments.

**In plain words:** Gives -x ln x. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### relEntr

`double relEntr(double x, double y)` and a `float` overload with float arguments.

**In plain words:** Gives x ln(x / y). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### sinc

`double sinc(double x)` and a `float` overload with float arguments.

**In plain words:** Gives sin(x) / x. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### sincPi

`double sincPi(double x)` and a `float` overload with float arguments.

**In plain words:** Gives sin(pi x) / (pi x), the NumPy sinc. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### cosm1

`double cosm1(double x)` and a `float` overload with float arguments.

**In plain words:** Gives cos(x) - 1. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### exprel

`double exprel(double x)` and a `float` overload with float arguments.

**In plain words:** Gives (e^x - 1) / x. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### powm1

`double powm1(double x, double y)` and a `float` overload with float arguments.

**In plain words:** Gives x^y - 1. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### sqrt1pm1

`double sqrt1pm1(double x)` and a `float` overload with float arguments.

**In plain words:** Gives sqrt(1 + x) - 1. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### log1pmx

`double log1pmx(double x)` and a `float` overload with float arguments.

**In plain words:** Gives ln(1 + x) - x. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### hypot3

`double hypot3(double x, double y, double z)` and a `float` overload with float arguments.

**In plain words:** Gives sqrt(x^2 + y^2 + z^2). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### logsumexp

`double logsumexp(double[] x)` and a `float` overload. The array goes to C as a pointer and a length.

**In plain words:** Gives ln(sum of e^x) without overflow. An empty array gives negative infinity.

### logsumexpWeighted

`double[] logsumexpWeighted(double[] x, double[] w)` and a `float` overload. The result holds the log of the absolute value and the sign.

**In plain words:** Gives ln|sum of w e^x| and the sign of the sum. The arrays must have the same length.

### chi2Cdf

`double chi2Cdf(double x, double k)` and a `float` overload with float arguments.

**In plain words:** Chance that a chi-square value with `k` degrees of freedom is at most `x`.

**Inputs:** `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, no unit, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).


### chi2Sf

`double chi2Sf(double x, double k)` and a `float` overload with float arguments.

**In plain words:** Chance that a chi-square value is above `x`: the p-value of a chi-square test.

**Inputs:** `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).


### chiSquareQuantile

`double chiSquareQuantile(double p, double k)` and a `float` overload with float arguments.

**In plain words:** The `x` where the chi-square chance of at most `x` is `p`.

**Inputs:** `p`: chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).


### chiSquareQuantileUpper

`double chiSquareQuantileUpper(double q, double k)` and a `float` overload with float arguments.

**In plain words:** The `x` where the chi-square chance of more than `x` is `q`: a critical value from a p-value.

**Inputs:** `q`: upper-tail chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).


### poissonCdf

`double poissonCdf(double k, double mean)` and a `float` overload with float arguments.

**In plain words:** Chance of at most `k` events when `mean` events are expected.

**Inputs:** `k`: whole number of events, 0 or more. `mean`: expected count, finite and at least 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).


### poissonSf

`double poissonSf(double k, double mean)` and a `float` overload with float arguments.

**In plain words:** Chance of more than `k` events when `mean` events are expected.

**Inputs:** As `poisson_cdf`.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).


### studentTSf

`double studentTSf(double t, double df)` and a `float` overload with float arguments.

**In plain words:** Chance that a Student t value is above `t`.

**Inputs:** `t`: finite, no unit. `df`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).


### studentTPpf

`double studentTPpf(double p, double df)` and a `float` overload with float arguments.

**In plain words:** The `t` where the chance of at most `t` is `p` (the Student t quantile; `student_t_quantile` of the task text).

**Inputs:** `p`: chance, greater than 0 and less than 1. `df`: finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).


### studentTTwoSidedQuantile

`double studentTTwoSidedQuantile(double confidence, double df)` and a `float` overload with float arguments.

**In plain words:** Critical value of a two-sided Student t interval.

**Inputs:** `confidence`: from 0 to 1. `df`: finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).


### gammaDistCdf

`double gammaDistCdf(double x, double shape, double scale)` and a `float` overload with float arguments.

**In plain words:** Chance that a gamma value is at most `x`.

**Inputs:** `x`: value in the unit of `scale`, finite and at least 0. `shape` and `scale`: finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).


### gammaDistSf

`double gammaDistSf(double x, double shape, double scale)` and a `float` overload with float arguments.

**In plain words:** Chance that a gamma value is above `x`.

**Inputs:** As `gamma_dist_cdf`.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).


### gammaDistQuantile

`double gammaDistQuantile(double p, double shape, double scale)` and a `float` overload with float arguments.

**In plain words:** The `x` where the gamma chance of at most `x` is `p`.

**Inputs:** `p`: chance from 0 to 1. `shape` and `scale`: finite and greater than 0; the result has the unit of `scale`.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).


### fQuantile

`double fQuantile(double p, double d1, double d2)` and a `float` overload with float arguments.

**In plain words:** The `x` where the F chance of at most `x` is `p`.

**Inputs:** `p`: from 0 to 1. `d1`, `d2`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).


### fQuantileUpper

`double fQuantileUpper(double q, double d1, double d2)` and a `float` overload with float arguments.

**In plain words:** The `x` where the F chance of more than `x` is `q` (an F critical value).

**Inputs:** `q`: from 0 to 1. `d1`, `d2`: finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).


### binomialSf

`double binomialSf(double k, double n, double p)` and a `float` overload with float arguments.

**In plain words:** Chance of more than `k` successes in `n` trials.

**Inputs:** `k`, `n`: whole numbers, `n` at least 0. `p`: success chance from 0 to 1.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).


### negBinomialCdf

`double negBinomialCdf(double k, double r, double p)` and a `float` overload with float arguments.

**In plain words:** Chance of at most `k` failures before the `r`-th success.

**Inputs:** `k`: whole number, 0 or more. `r`: finite and greater than 0. `p`: success chance from 0 to 1.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).


## Numbers with an uncertainty

A guide for all languages: [numbers with an uncertainty](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/numbers-with-an-uncertainty.md).

This section is for a measured input that has a standard deviation.
Each function that has an uncertain form has a second overload that takes a `Measured` and returns a `MeasuredResult`.
The plain call and the uncertain call, side by side:

```java
double plain = Special.erf(0.5);                              // a double
MeasuredResult measured = Special.erf(new Measured(0.5, 0.01)); // value, stdDev, gradient, warnings
```

`measured.value()` has the same bits as `plain`. `measured.stdDev()` is the standard deviation of the result,
and `measured.gradient()` holds the derivative for each measured input.
An input that is near a limit gives the full result with a `near_limit` warning that names the input in `measured.warnings()`.
A point where the C function gives an error throws `SpecialException` that names the reason and the input.
`Special.erfPropagate(values, stdDevs, correlation)` takes arrays and an optional correlation matrix.
Plain calls do not change: a call with `double` or `float` arguments compiles without a cast and gives the same bits as before.

### lambertW0

`double lambertW0(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Lambert W function of branch 0: the solution `w >= -1` of `w exp(w) = x`.

**Inputs:** x is a finite real number, at least -1/e (about -0.3679). All values have no unit.

**Result:** W0(x), the value w >= -1 with w exp(w) = x.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### lambertWm1

`double lambertWm1(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Lambert W function of branch -1: the solution `w <= -1` of `w exp(w) = x`.

**Inputs:** x is a finite real number from -1/e up to but not including 0. All values have no unit.

**Result:** W-1(x), the value w <= -1 with w exp(w) = x.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### wrightOmega

`double wrightOmega(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Wright omega function `omega(x) = W0(exp(x))`, with no overflow of `exp(x)`.

**Inputs:** x is any finite real number. All values have no unit.

**Result:** omega(x), the value w with w + ln(w) = x.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### lambertW0Prime

`double lambertW0Prime(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the slope `W0'(x) = 1 / (exp(W) (1 + W))` of branch 0.

**Inputs:** x is a finite real number greater than -1/e. All values have no unit.

**Result:** dW0/dx at x.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### lambertWm1Prime

`double lambertWm1Prime(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the slope `W-1'(x) = 1 / (exp(W) (1 + W))` of branch -1.

**Inputs:** x is a finite real number greater than -1/e and below 0. All values have no unit.

**Result:** dW-1/dx at x.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### wrightOmegaPrime

`double wrightOmegaPrime(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the slope `omega'(x) = omega / (1 + omega)` of the Wright omega function.

**Inputs:** x is any finite real number. All values have no unit.

**Result:** d omega/dx at x.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### lambertW0Branch

`double lambertW0Branch(double p)` and a `float` overload with float arguments.

**In plain words:** Gives `W0(p - 1/e)` for the distance `p` from the branch point `-1/e`: all digits are kept for very small `p`.

**Inputs:** p is a finite real number, at least 0 (the distance from -1/e). All values have no unit.

**Result:** W0(p - 1/e).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### lambertWm1Branch

`double lambertWm1Branch(double p)` and a `float` overload with float arguments.

**In plain words:** Gives `W-1(p - 1/e)` for the distance `p` from the branch point `-1/e`.

**Inputs:** p is a finite real number from 0 up to 1/e (about 0.3679). All values have no unit.

**Result:** W-1(p - 1/e).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### lambertW0PrimeBranch

`double lambertW0PrimeBranch(double p)` and a `float` overload with float arguments.

**In plain words:** Gives the slope of branch 0 at `x = p - 1/e`.

**Inputs:** p is a finite real number greater than 0. All values have no unit.

**Result:** dW0/dx at p - 1/e.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### lambertWm1PrimeBranch

`double lambertWm1PrimeBranch(double p)` and a `float` overload with float arguments.

**In plain words:** Gives the slope of branch -1 at `x = p - 1/e`.

**Inputs:** p is a finite real number greater than 0 and at most 1/e. All values have no unit.

**Result:** dW-1/dx at p - 1/e.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### faddeevaW

`double[] faddeevaW(double re, double im)` and a `float` overload with float arguments.

**In plain words:** Gives the Faddeeva function `w(z) = exp(-z^2) erfc(-i z)` for a complex `z = re + i im`.

**Inputs:** re and im are finite real numbers (the real and the imaginary part of z). All values have no unit.

**Result:** an array of two values: the real part, then the imaginary part. `NoValue` is thrown when exp(-z^2) overflows (for example im = -30 with re = 0).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### erfComplex

`double[] erfComplex(double re, double im)` and a `float` overload with float arguments.

**In plain words:** Gives the error function `erf(z)` for a complex `z`.

**Inputs:** re and im are finite real numbers (the real and the imaginary part of z). All values have no unit.

**Result:** an array of two values: the real part, then the imaginary part. `NoValue` is thrown when exp(-z^2) overflows (for example im = -30 with re = 0).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### erfcComplex

`double[] erfcComplex(double re, double im)` and a `float` overload with float arguments.

**In plain words:** Gives the complementary error function `erfc(z) = 1 - erf(z)` for a complex `z`.

**Inputs:** re and im are finite real numbers (the real and the imaginary part of z). All values have no unit.

**Result:** an array of two values: the real part, then the imaginary part. `NoValue` is thrown when exp(-z^2) overflows (for example im = -30 with re = 0).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### erfiComplex

`double[] erfiComplex(double re, double im)` and a `float` overload with float arguments.

**In plain words:** Gives the imaginary error function `erfi(z) = -i erf(i z)` for a complex `z`.

**Inputs:** re and im are finite real numbers (the real and the imaginary part of z). All values have no unit.

**Result:** an array of two values: the real part, then the imaginary part. `NoValue` is thrown when exp(-z^2) overflows (for example im = -30 with re = 0).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### voigtProfile

`double voigtProfile(double x, double sigma, double gamma)` and a `float` overload with float arguments.

**In plain words:** Gives the Voigt line profile `V(x; sigma, gamma)`: a Gaussian of standard deviation `sigma` convolved with a Lorentz profile of half width `gamma`, with area 1.

**Inputs:** x is a finite real number; sigma and gamma are finite and not negative, and not both 0. All values have no unit.

**Result:** the profile value at x.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### voigtProfileDx

`double voigtProfileDx(double x, double sigma, double gamma)` and a `float` overload with float arguments.

**In plain words:** Gives the derivative of the Voigt profile with respect to `x`.

**Inputs:** x is a finite real number; sigma and gamma are finite and not negative, and not both 0. All values have no unit.

**Result:** dV/dx.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### voigtProfileDsigma

`double voigtProfileDsigma(double x, double sigma, double gamma)` and a `float` overload with float arguments.

**In plain words:** Gives the derivative of the Voigt profile with respect to `sigma`.

**Inputs:** x is a finite real number; sigma and gamma are finite and not negative, and not both 0. All values have no unit.

**Result:** dV/dsigma.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### voigtProfileDgamma

`double voigtProfileDgamma(double x, double sigma, double gamma)` and a `float` overload with float arguments.

**In plain words:** Gives the derivative of the Voigt profile with respect to `gamma`.

**Inputs:** x is a finite real number; sigma and gamma are finite and not negative, and not both 0. All values have no unit.

**Result:** dV/dgamma.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### fresnelC

`double fresnelC(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Fresnel cosine integral C(x), the integral of cos(pi t squared / 2) from 0 to x. Use it for diffraction, antenna work and transition curves (clothoids) of roads and rails.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** It is odd, and it goes to 1/2 for large `x`.

**It fails when:** `x` is not finite (invalid input).

Calls the C function `rm_special_fresnel_c`. An input that the library cannot use throws `SpecialException`.

### fresnelS

`double fresnelS(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Fresnel sine integral S(x), the integral of sin(pi t squared / 2) from 0 to x. Use it with `fresnel_c` for diffraction and clothoid curves.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** It is odd, and it goes to 1/2 for large `x`.

**It fails when:** `x` is not finite (invalid input).

Calls the C function `rm_special_fresnel_s`. An input that the library cannot use throws `SpecialException`.

### fresnelF

`double fresnelF(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Fresnel auxiliary function f(x). It is smooth, and `fresnel_c` and `fresnel_s` for large `x` are made from it.

**Inputs:**
- `x`: a real number, no unit. It must be finite and 0 or more.

**Result:** f(x) for `x` of 0 or more. `f(0)` is 1/2, and `f(x)` goes to 1/(pi x) for large `x`.

**It fails when:** `x` is negative or not finite (invalid input).

Calls the C function `rm_special_fresnel_f`. An input that the library cannot use throws `SpecialException`.

### fresnelG

`double fresnelG(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Fresnel auxiliary function g(x), the companion of `fresnel_f`.

**Inputs:**
- `x`: a real number, no unit. It must be finite and 0 or more.

**Result:** g(x) for `x` of 0 or more. `g(0)` is 1/2, and `g(x)` goes to 1/(pi squared x cubed) for large `x`.

**It fails when:** `x` is negative or not finite (invalid input).

Calls the C function `rm_special_fresnel_g`. An input that the library cannot use throws `SpecialException`.

### sinIntegral

`double sinIntegral(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the sine integral Si(x), the integral of sin(t)/t from 0 to x. Use it in signal processing (the Gibbs effect) and in diffraction.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** Si(x). It is odd, and it goes to pi/2 for large `x`.

**It fails when:** `x` is not finite (invalid input).

Calls the C function `rm_special_sin_integral`. An input that the library cannot use throws `SpecialException`.

### sinIntegralSi

`double sinIntegralSi(double x)` and a `float` overload with float arguments.

**In plain words:** Gives si(x), which is Si(x) minus pi/2, without the loss of digits that the subtraction has for large `x`.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** si(x) = Si(x) - pi/2. For negative `x`, si(-x) = -si(x) - pi.

**It fails when:** `x` is not finite (invalid input).

Calls the C function `rm_special_sin_integral_si`. An input that the library cannot use throws `SpecialException`.

### cosIntegral

`double cosIntegral(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the cosine integral Ci(x) for positive `x`. Use it in signal processing and in the study of oscillating integrals.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** Ci(x), which goes to 0 for large `x` and is 0 near 0.6165. Near a zero the error is absolute, below 2e-16.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input).

Calls the C function `rm_special_cos_integral`. An input that the library cannot use throws `SpecialException`.

### cosIntegralCin

`double cosIntegralCin(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the entire cosine integral Cin(x), the integral of (1 - cos t)/t from 0 to x. It is defined for all `x`, also at 0 and below.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** Cin(x). It is even, and Cin(x) = ln|x| + gamma - Ci(|x|).

**It fails when:** `x` is not finite (invalid input).

Calls the C function `rm_special_cos_integral_cin`. An input that the library cannot use throws `SpecialException`.

### sinhIntegral

`double sinhIntegral(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the hyperbolic sine integral Shi(x), the integral of sinh(t)/t from 0 to x.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** Shi(x). It is odd, and it grows like exp(x)/(2x).

**It fails when:** `x` is not finite (invalid input), or the result is above the largest finite number (no value, for `|x|` above about 713).

Calls the C function `rm_special_sinh_integral`. An input that the library cannot use throws `SpecialException`.

### coshIntegral

`double coshIntegral(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the hyperbolic cosine integral Chi(x) for positive `x`.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** Chi(x) = gamma + ln x + the integral of (cosh t - 1)/t from 0 to x. It is 0 near 0.5238, where the error is absolute, below 2e-16.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input), or the result is above the largest finite number (no value).

Calls the C function `rm_special_cosh_integral`. An input that the library cannot use throws `SpecialException`.

### trigIntegralF

`double trigIntegralF(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the auxiliary function f(x) = Ci(x) sin x - si(x) cos x for positive `x`. It is smooth, and it is the base of the large-`x` values of Si and Ci.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** f(x), which goes to 1/x for large `x`.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input).

Calls the C function `rm_special_trig_integral_f`. An input that the library cannot use throws `SpecialException`.

### trigIntegralG

`double trigIntegralG(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the auxiliary function g(x) = -Ci(x) cos x - si(x) sin x for positive `x`, the companion of `trig_integral_f`.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** g(x), which goes to 1/x squared for large `x`.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input).

Calls the C function `rm_special_trig_integral_g`. An input that the library cannot use throws `SpecialException`.

### expintEin

`double expintEin(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the entire function `Ein(x)`, the integral of `(1 - e^-t) / t` from 0 to `x`, for every real `x`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Ein(x)`, no unit. `Ein(0)` is 0.

**It fails when:** `x` is not finite (invalid input). `x` is below about -710 and the result does not fit in the type (no value).

Calls the C function `rm_special_expint_ein`. An input that the library cannot use throws `SpecialException`.

### expintEi

`double expintEi(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the exponential integral `Ei(x)` for a real `x`. For negative `x` it is minus the function `E1` of `-x`.

**Inputs:**
- `x`: a real number, no unit, finite. `x = 0` gives minus infinity.

**Result:** The value `Ei(x)`, no unit. It is 0 at `x = 0.3725074107813666`.

**It fails when:** `x` is not finite (invalid input). `x` is above about 709.7 and the result does not fit in the type (no value).

Calls the C function `rm_special_expint_ei`. An input that the library cannot use throws `SpecialException`.

### expintEiScaled

`double expintEiScaled(double x)` and a `float` overload with float arguments.

**In plain words:** Gives `e^-x Ei(x)`. Use it for large `x`, where `Ei(x)` itself does not fit in the type.

**Inputs:**
- `x`: a real number, no unit, finite. `x = 0` gives minus infinity.

**Result:** The value `e^-x Ei(x)`, no unit. For large `|x|` it is close to `1/x`.

**It fails when:** `x` is not finite (invalid input).

Calls the C function `rm_special_expint_ei_scaled`. An input that the library cannot use throws `SpecialException`.

### logIntegral

`double logIntegral(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the logarithmic integral `li(x)`, the integral of `1 / ln t` from 0 to `x`. It estimates the number of primes up to `x`.

**Inputs:**
- `x`: a real number, no unit, finite, at least 0. `x = 1` gives minus infinity.

**Result:** The value `li(x) = Ei(ln x)`, no unit. `li(0)` is 0. The zero of `li` is at `1.4513692348833811`.

**It fails when:** `x` is not finite or is negative (invalid input). The result does not fit in the type (no value).

Calls the C function `rm_special_log_integral`. An input that the library cannot use throws `SpecialException`.

### logIntegralOffset

`double logIntegralOffset(double x)` and a `float` overload with float arguments.

**In plain words:** Gives `li(x) - li(2)` for `x` of at least 2. Use it as the estimate of the number of primes up to `x`.

**Inputs:**
- `x`: a real number, no unit, finite, at least 2.

**Result:** The value of the integral of `1 / ln t` from 2 to `x`, no unit. `x = 2` gives 0.

**It fails when:** `x` is below 2 or not finite (invalid input).

Calls the C function `rm_special_log_integral_offset`. An input that the library cannot use throws `SpecialException`.

### fresnel

`double[] fresnel(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the pair (S(x), C(x)) of the two Fresnel integrals in one call.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The pair `(S, C)`, both odd in `x`.

**It fails when:** `x` is not finite (invalid input).

Calls the C function `rm_special_fresnel`. An input that the library cannot use throws `SpecialException`.

### sinCosIntegral

`double[] sinCosIntegral(double x)` and a `float` overload with float arguments.

**In plain words:** Gives the pair (Si(x), Ci(x)) in one call, for positive `x`.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** The pair `(Si, Ci)`.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input).

Calls the C function `rm_special_sin_cos_integral`. An input that the library cannot use throws `SpecialException`.

### besselJNu

`double besselJNu(double nu, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Bessel function J of real order `nu`. Use it for heat conduction in wedges and Airy-type solutions.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** J_nu(x). At `x = 0`: 1 for `nu = 0`, 0 for `nu > 0`.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported".

Calls the C function `rm_special_bessel_j_nu`. An input that the library cannot use throws `SpecialException`.

### besselYNu

`double besselYNu(double nu, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the Bessel function Y of real order `nu`; it gives `-infinity` at `x = 0` for `nu >= 0`.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** Y_nu(x).

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported". The result outside the range of `f64` (small `x`, large `nu`) is an error, as for `bessel_yn`.

Calls the C function `rm_special_bessel_y_nu`. An input that the library cannot use throws `SpecialException`.

### besselINu

`double besselINu(double nu, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the modified Bessel function I of real order `nu`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** I_nu(x); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

Calls the C function `rm_special_bessel_i_nu`. An input that the library cannot use throws `SpecialException`.

### besselKNu

`double besselKNu(double nu, double x)` and a `float` overload with float arguments.

**In plain words:** Gives the modified Bessel function K of real order `nu`; it gives `+infinity` at `x = 0`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** K_nu(x); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

Calls the C function `rm_special_bessel_k_nu`. An input that the library cannot use throws `SpecialException`.

### besselINuScaled

`double besselINuScaled(double nu, double x)` and a `float` overload with float arguments.

**In plain words:** Gives `exp(-x)` times [bessel_i_nu](#bessel_i_nu); it does not overflow for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** exp(-x) I_nu(x); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

Calls the C function `rm_special_bessel_i_nu_scaled`. An input that the library cannot use throws `SpecialException`.

### besselKNuScaled

`double besselKNuScaled(double nu, double x)` and a `float` overload with float arguments.

**In plain words:** Gives `exp(x)` times [bessel_k_nu](#bessel_k_nu); it does not fall to 0 for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** exp(x) K_nu(x); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

Calls the C function `rm_special_bessel_k_nu_scaled`. An input that the library cannot use throws `SpecialException`.

### besselJyNu

`double[] besselJyNu(double nu, double x)` and a `float` overload with float arguments.

**In plain words:** Gives J and Y of real order `nu` in one call.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** The pair `(J_nu(x), Y_nu(x))`.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported".

Calls the C function `rm_special_bessel_jy_nu`. An input that the library cannot use throws `SpecialException`.

### besselIkNu

`double[] besselIkNu(double nu, double x)` and a `float` overload with float arguments.

**In plain words:** Gives `I` and `K` of real order in one call. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** (I_nu(x), K_nu(x)); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

Calls the C function `rm_special_bessel_ik_nu`. An input that the library cannot use throws `SpecialException`.

### besselJZero

`double besselJZero(long n, long k)` and `float besselJZeroF32(long n, long k)`, because the arguments do not show the precision.

**In plain words:** Gives the k-th positive zero of the Bessel function J of order `n`. Use it for the vibration modes of a round membrane.

**Inputs:**
- `n`: the order, a whole number from 0 to 100.
- `k`: the index of the zero, from 1 to 1000.

**Result:** A real number, no unit (the zero, as the argument `x` of the Bessel function).

**It fails when:** `n` is above 100, `k` is 0 or above 1000 (not supported).

Calls the C function `rm_special_bessel_j_zero`. An input that the library cannot use throws `SpecialException`.

### besselYZero

`double besselYZero(long n, long k)` and `float besselYZeroF32(long n, long k)`, because the arguments do not show the precision.

**In plain words:** Gives the k-th positive zero of the Bessel function Y of order `n`.

**Inputs:**
- `n`: the order, a whole number from 0 to 100.
- `k`: the index of the zero, from 1 to 1000.

**Result:** A real number, no unit (the zero, as the argument `x` of the Bessel function).

**It fails when:** `n` is above 100, `k` is 0 or above 1000 (not supported).

Calls the C function `rm_special_bessel_y_zero`. An input that the library cannot use throws `SpecialException`.

### besselJPrimeZero

`double besselJPrimeZero(long n, long k)` and `float besselJPrimeZeroF32(long n, long k)`, because the arguments do not show the precision.

**In plain words:** Gives the k-th positive zero of the derivative of J of order `n`. Use it for the cut-off of the TE modes of a round waveguide.

**Inputs:**
- `n`: the order, a whole number from 0 to 100.
- `k`: the index of the zero, from 1 to 1000.

**Result:** A real number, no unit (the zero, as the argument `x` of the Bessel function).

**It fails when:** `n` is above 100, `k` is 0 or above 1000 (not supported).

Calls the C function `rm_special_bessel_j_prime_zero`. An input that the library cannot use throws `SpecialException`.

### besselJZeros

`double[] besselJZeros(long n, double[] out)` and a `float` overload with float arguments.

**In plain words:** Fills a slice with the first zeros of J of order `n`, in one pass.

**Inputs:**
- `n`: the order, a whole number from 0 to 100.
- `out`: the slice to fill; its length (at most 1000) is the number of zeros.

**Result:** Nothing; the slice `out` holds the first zeros in rising order.

**It fails when:** `n` is above 100, `k` is 0 or above 1000, or `out` has more than 1000 places (not supported).

Calls the C function `rm_special_bessel_j_zeros`. It returns an array that holds the values in order. An input that the library cannot use throws `SpecialException`.

### zetaComplex

`double[] zetaComplex(double re, double im)` and a `float` overload with float arguments.

**In plain words:** Gives the Riemann zeta function `zeta(s)` for a complex `s = re + i im`.

**Inputs:** re and im are finite real numbers. s = 1 has no value. All values have no unit.

**Result:** an array of two values: the real part, then the imaginary part.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### hurwitzZetaComplex

`double[] hurwitzZetaComplex(double re, double im, double a)` and a `float` overload with float arguments.

**In plain words:** Gives the Hurwitz zeta function `zeta(s, a)` for a complex `s` and a real `a > 0`.

**Inputs:** re and im are finite real numbers; a is finite and greater than 0. All values have no unit.

**Result:** an array of two values: the real part, then the imaginary part.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### riemannSiegelTheta

`double riemannSiegelTheta(double t)` and a `float` overload with float arguments.

**In plain words:** Gives the phase `theta(t)` that turns `zeta(1/2 + i t)` into a real number.

**Inputs:** t is a finite real number. The value is in radians.

**Result:** theta(t).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### hardyZ

`double hardyZ(double t)` and a `float` overload with float arguments.

**In plain words:** Gives the real function `Z(t) = exp(i theta(t)) zeta(1/2 + i t)`, which is zero where zeta has a zero on the critical line.

**Inputs:** t is a finite real number. All values have no unit.

**Result:** Z(t).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### gramPoint

`double gramPoint(int n)` and `float` result: `gramPointFloat` with the same inputs.

**In plain words:** Gives the Gram point `g_n`, where `theta(t) = n pi`.

**Inputs:** n is an integer from -1 upward, passed as a Java int.

**Result:** the Gram point t.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### zetaZero

`double zetaZero(long n)` and `float` result: `zetaZeroFloat` with the same inputs.

**In plain words:** Gives the height `t` of the `n`-th zero of zeta on the line `Re s = 1/2`.

**Inputs:** n is an integer from 1, passed as a Java long.

**Result:** the height t of the zero.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### stieltjesGamma

`double stieltjesGamma(long k)` and `float` result: `stieltjesGammaFloat` with the same inputs.

**In plain words:** Gives the Stieltjes constant `gamma_k`, a coefficient of the series of zeta at its pole `s = 1`.

**Inputs:** k is an integer from 0, passed as a Java long.

**Result:** gamma_k.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### dirichletL

`double[] dirichletL(double re, double im, long q, long n)` and a `float` overload with float arguments.

**In plain words:** Gives the Dirichlet L-function `L(s, chi)` of a character `chi` for a complex `s`.

**Inputs:** re and im are finite real numbers; q and n are integers passed as Java long values.

**Result:** an array of two values: the real part, then the imaginary part.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### dirichletCharacterValue

`double[] dirichletCharacterValue(long q, long n, long m)` and `float` result: `dirichletCharacterValueFloat` with the same inputs.

**In plain words:** The value chi(m) of the character with the Conrey label q, n.

**Inputs:** q, n and m are integers passed as Java long values.

**Result:** an array of two values: the real part, then the imaginary part.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### dirichletCharacterInfo

`long[] dirichletCharacterInfo(long q, long n)`.

**In plain words:** Properties of the character with the Conrey label q, n.

**Inputs:** q and n are integers passed as Java long values.

**Result:** an array of four values: 1 if the character is principal, 1 if it is even, its order, its conductor. There is no `float` overload.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### hyp1f1_u

`MeasuredResult hyp1f1(Measured a, Measured b, Measured x)`. The standard deviations of `a` and `b` must be 0.

**In plain words:** Gives M(a, b, x) and its first-order standard deviation for an uncertain `x`.

### hyperu_u

`MeasuredResult hyperu(Measured a, Measured b, Measured x)`. The standard deviations of `a` and `b` must be 0.

**In plain words:** Gives U(a, b, x) and its first-order standard deviation for an uncertain `x`.

### bessel_j_nu_u

`MeasuredResult besselJNu(Measured nu, Measured x)`. The standard deviation of `nu` must be 0.

**In plain words:** Gives J of real order with a standard uncertainty in `x`. The order has no uncertainty.

### bessel_y_nu_u

`MeasuredResult besselYNu(Measured nu, Measured x)`. The standard deviation of `nu` must be 0.

**In plain words:** Gives Y of real order with a standard uncertainty in `x`. The order has no uncertainty.

### bessel_i_nu_u

`MeasuredResult besselINu(Measured nu, Measured x)`. The standard deviation of `nu` must be 0.

**In plain words:** Gives I of real order with a standard uncertainty in `x`. The order has no uncertainty.

### bessel_k_nu_u

`MeasuredResult besselKNu(Measured nu, Measured x)`. The standard deviation of `nu` must be 0.

**In plain words:** Gives K of real order with a standard uncertainty in `x`. The order has no uncertainty.

### bessel_i_nu_scaled_u

`MeasuredResult besselINuScaled(Measured nu, Measured x)`. The standard deviation of `nu` must be 0.

**In plain words:** Gives e^-x I of real order with a standard uncertainty in `x`. The order has no uncertainty.

### bessel_k_nu_scaled_u

`MeasuredResult besselKNuScaled(Measured nu, Measured x)`. The standard deviation of `nu` must be 0.

**In plain words:** Gives e^x K of real order with a standard uncertainty in `x`. The order has no uncertainty.

### lambert_w0_u

`MeasuredResult lambertW0(Measured x)`.

**In plain words:** Gives `W0(x)` for a measured `x` (a value and a standard deviation) with the standard deviation of the result.

### lambert_wm1_u

`MeasuredResult lambertWm1(Measured x)`.

**In plain words:** Gives `W-1(x)` for a measured `x` with the standard deviation of the result.

### wright_omega_u

`MeasuredResult wrightOmega(Measured x)`.

**In plain words:** Gives `omega(x)` for a measured `x` with the standard deviation of the result.

### voigt_profile_u

`MeasuredResult voigtProfile(Measured x, Measured sigma, Measured gamma)`.

**In plain words:** Gives the Voigt profile for measured inputs, with its standard deviation.

## Release notes

The Java binding provides the C library's real functions in float and double precision.
It requires Java 22 and uses the Foreign Function and Memory API.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Statistics of a bulk call

`Special.callArrayStats(name, stats, firstRow, values, columns...)` is a second bulk function. It counts the results into a `BulkStatistics` in the same C call. `Special.callArray` does not change. The object has the accessors `summary()`, `limits()`, `histogram()` and `groups()` and the method `merge(other)`; close it to free the native memory. The C library calculates every number.

```java
try (BulkStatistics stats = BulkStatistics.summaryOnly()) {
    Special.callArrayStats("erf", stats, 0, false, new double[] {0, 0.5, Double.NaN, 2});
    // stats.summary().count() is 3 and stats.summary().failed() is 1
}
```
