# Methods of src/bessel_zeros.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml.

## bessel_j_zero

Calculates the k-th positive zero of J_n. Steps the code does: first zero from a table made by tools/oracle/gen_bessel_zeros.py (mpmath, the oracle only); the next zero: consecutive zeros are more than 2.4 apart, so the function is scanned from z + 2 in steps of 1/2 until its sign changes; then Newton steps kept inside the bracket (bisection when a step leaves it) until the step is below half an ulp. Derivative: J_n' = J_(n-1) - (n/x) J_n (J_0' = -J_1); at a zero of J_n' the second derivative is -(1 - n^2/x^2) J_n.

Range: order 0 <= n <= 100 and index 1 <= k <= 1000; outside it the function gives 'not supported'. Zeros are positive and counted from 1; the zero of J_0' at x = 0 is not counted. A zero is a constant: there is no uncertainty form.

## bessel_y_zero

Calculates the k-th positive zero of Y_n. Steps the code does: first zero from a table made by tools/oracle/gen_bessel_zeros.py (mpmath, the oracle only); the next zero: consecutive zeros are more than 2.4 apart, so the function is scanned from z + 2 in steps of 1/2 until its sign changes; then Newton steps kept inside the bracket (bisection when a step leaves it) until the step is below half an ulp. Derivative: J_n' = J_(n-1) - (n/x) J_n (J_0' = -J_1); at a zero of J_n' the second derivative is -(1 - n^2/x^2) J_n.

Range: order 0 <= n <= 100 and index 1 <= k <= 1000; outside it the function gives 'not supported'. Zeros are positive and counted from 1; the zero of J_0' at x = 0 is not counted. A zero is a constant: there is no uncertainty form.

## bessel_j_prime_zero

Calculates the k-th positive zero of J_n'. Steps the code does: first zero from a table made by tools/oracle/gen_bessel_zeros.py (mpmath, the oracle only); the next zero: consecutive zeros are more than 2.4 apart, so the function is scanned from z + 2 in steps of 1/2 until its sign changes; then Newton steps kept inside the bracket (bisection when a step leaves it) until the step is below half an ulp. Derivative: J_n' = J_(n-1) - (n/x) J_n (J_0' = -J_1); at a zero of J_n' the second derivative is -(1 - n^2/x^2) J_n.

Range: order 0 <= n <= 100 and index 1 <= k <= 1000; outside it the function gives 'not supported'. Zeros are positive and counted from 1; the zero of J_0' at x = 0 is not counted. A zero is a constant: there is no uncertainty form.

## bessel_j_zeros

Calculates the first out.len() positive zeros of J_n in one call. Steps the code does: first zero from a table made by tools/oracle/gen_bessel_zeros.py (mpmath, the oracle only); the next zero: consecutive zeros are more than 2.4 apart, so the function is scanned from z + 2 in steps of 1/2 until its sign changes; then Newton steps kept inside the bracket (bisection when a step leaves it) until the step is below half an ulp. Derivative: J_n' = J_(n-1) - (n/x) J_n (J_0' = -J_1); at a zero of J_n' the second derivative is -(1 - n^2/x^2) J_n. The slice is filled in order.

Range: order 0 <= n <= 100 and index 1 <= k <= 1000; outside it the function gives 'not supported'. Zeros are positive and counted from 1; the zero of J_0' at x = 0 is not counted. A zero is a constant: there is no uncertainty form.

