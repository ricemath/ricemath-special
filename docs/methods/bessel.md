# Methods of src/bessel.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml.

## bessel_jn

Calculates J_n(x), the Bessel function of the first kind of integer order. Equation: J_n(x) = sum_k (-1)^k (x/2)^(2k+n) / (k! (n+k)!); J_n(-x) = (-1)^n J_n(x) (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: finite x. Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## bessel_j0

Calculates J_0(x). Equation: the same series with n = 0 (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: finite x. Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## bessel_j1

Calculates J_1(x). Equation: the same series with n = 1 (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: finite x. Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## bessel_yn

Calculates Y_n(x), the Bessel function of the second kind of integer order. Equation: Y_n as the limit of (J_v cos(v pi) - J_-v) / sin(v pi); Y_0, Y_1 by series, then the upward recurrence Y_(n+1) = (2n/x) Y_n - Y_(n-1) (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: x > 0 (x <= 0 gives an error). Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## bessel_y0

Calculates Y_0(x). Equation: the series with ln(x/2) and harmonic numbers (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: x > 0 (x <= 0 gives an error). Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## bessel_y1

Calculates Y_1(x). Equation: the series with ln(x/2) and harmonic numbers (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: x > 0 (x <= 0 gives an error). Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## bessel_in

Calculates I_n(x), the modified Bessel function of the first kind. Equation: I_n(x) = sum_k (x/2)^(2k+n) / (k! (n+k)!) (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: finite x. Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## bessel_ine

Calculates exp(-|x|) I_n(x), the scaled modified function. Equation: the I_n value times exp(-|x|); the doc example is bessel_ine(0, 1000.0), where I_0 alone would overflow (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: finite x. Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## bessel_i0

Calculates I_0(x). Equation: the series with n = 0 (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: finite x. Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## bessel_i1

Calculates I_1(x). Equation: the series with n = 1 (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: finite x. Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## bessel_i0e

Calculates exp(-|x|) I_0(x). Equation: the scaled form of I_0 (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: finite x. Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## bessel_i1e

Calculates exp(-|x|) I_1(x). Equation: the scaled form of I_1 (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: finite x. Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## bessel_kn

Calculates K_n(x), the modified Bessel function of the second kind. Equation: K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt; K_n by the upward recurrence K_(n+1) = K_(n-1) + (2n/x) K_n (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: x > 0 (x <= 0 gives an error). Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## bessel_kne

Calculates exp(x) K_n(x), the scaled form. Equation: the integral with the factor exp(x), so that exp(-x (cosh t - 1)) is used (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: x > 0 (x <= 0 gives an error). Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## bessel_k0

Calculates K_0(x). Equation: the trapezoid rule on the integral with v = 0 (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: x > 0 (x <= 0 gives an error). Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## bessel_k1

Calculates K_1(x). Equation: the trapezoid rule on the integral with v = 1 (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: x > 0 (x <= 0 gives an error). Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## bessel_k0e

Calculates exp(x) K_0(x). Equation: the scaled form of K_0 (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: x > 0 (x <= 0 gives an error). Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## bessel_k1e

Calculates exp(x) K_1(x). Equation: the scaled form of K_1 (x and the result dimensionless).

Steps the code does: J_n and I_n for x <= 25: the power series, summed in double-double. For x > 25 and n^2 <= 3x: the Hankel asymptotic series with the angle x - (n/2 + 1/4) pi. Larger orders use the recurrences: forward for Y_n and K_n (the stable direction); for J_n forward while n < x - 3 x^(1/3), else backward (Miller) normalised with two reference orders; backward for I_n normalised with I_0 and I_1. K_0 and K_1 use the trapezoid rule on K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt (positive terms). Y_0 and Y_1 for x <= 25 use the series with ln(x/2) and harmonic numbers. The work is done in f64 and rounded to the type.

Range and errors: x > 0 (x <= 0 gives an error). Orders are limited to |n| <= 100000; a larger order gives InvalidInput. Near a zero of J, Y only the absolute error is small. Source: the definitions, series, recurrences and asymptotic series as the handbooks give them; none was read (see the register).

## spherical_bessel_j

Calculates the spherical Bessel function j_n(x) of order n >= 0. Equation: j_n(x) = sqrt(pi / (2x)) J_(n+1/2)(x). Steps: closed forms for n = 0 and n = 1 (sin x / x and sin x / x^2 - cos x / x), the power series for small x, and the recurrence j_(n+1) = ((2n+1)/x) j_n - j_(n-1) otherwise. j_n(-x) = (-1)^n j_n(x). Non-finite x or n > 100000 gives InvalidInput. Near a zero only the absolute error is small. Source: the definition as the handbooks give it; none was read.

## spherical_bessel_y

Calculates the spherical Bessel function y_n(x) of order n >= 0. Equation: y_n(x) = sqrt(pi / (2x)) Y_(n+1/2)(x). Steps: closed forms for n = 0 (-cos x / x) and n = 1, the series for small x, and the upward recurrence (stable for y). x > 0 is needed; non-finite x or n > 100000 gives InvalidInput. Source: the definition as the handbooks give it; none was read.

## bessel_j_fill

Fills out[0..len] with J_n(x) for the orders 0..len-1 at one x, in one call. For x <= 25 the series gives the orders in increasing steps with one h^n/n! each; above that the forward recurrence while stable and the backward (Miller) fill from a higher start order. The values are the same as the single calls to the plain functions of each order, in the same recurrence direction; an empty slice is allowed; at most 100001 orders. Source: the recurrences as the handbooks give them; none was read.

## bessel_y_fill

Fills out[0..len] with Y_n(x) for the orders 0..len-1 at one x, in one call. Y_0 and Y_1 as in bessel_y0 and bessel_y1, then the upward recurrence. x > 0 is needed. The values are the same as the single calls to the plain functions of each order, in the same recurrence direction; an empty slice is allowed; at most 100001 orders. Source: the recurrences as the handbooks give them; none was read.

## bessel_i_fill

Fills out[0..len] with I_n(x) for the orders 0..len-1 at one x, in one call. The series for small x and the backward recurrence normalised with I_0 for larger x. The values are the same as the single calls to the plain functions of each order, in the same recurrence direction; an empty slice is allowed; at most 100001 orders. Source: the recurrences as the handbooks give them; none was read.

## bessel_ie_fill

Fills out[0..len] with exp(-|x|) I_n(x) for the orders 0..len-1 at one x, in one call. The same fill as bessel_i_fill with the scale applied. The values are the same as the single calls to the plain functions of each order, in the same recurrence direction; an empty slice is allowed; at most 100001 orders. Source: the recurrences as the handbooks give them; none was read.

## bessel_k_fill

Fills out[0..len] with K_n(x) for the orders 0..len-1 at one x, in one call. K_0 and K_1 as in bessel_k0 and bessel_k1, then the upward recurrence. x > 0 is needed. The values are the same as the single calls to the plain functions of each order, in the same recurrence direction; an empty slice is allowed; at most 100001 orders. Source: the recurrences as the handbooks give them; none was read.

## bessel_ke_fill

Fills out[0..len] with exp(x) K_n(x) for the orders 0..len-1 at one x, in one call. The same fill as bessel_k_fill with the scale applied. The values are the same as the single calls to the plain functions of each order, in the same recurrence direction; an empty slice is allowed; at most 100001 orders. Source: the recurrences as the handbooks give them; none was read.

