# Methods of src/bessel_real.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml.

## bessel_i_nu

Calculates I_nu(x), real order nu, real x > 0, dimensionless.

Steps the code does: K of the two base orders mu and mu + 1 (mu = nu - round(nu), |mu| <= 1/2): the trapezoid rule on exp(x) K_v(x) = int_0^inf exp(-x (cosh t - 1)) cosh(v t) dt (derived; positive terms). K of order nu: the upward recurrence K_(v+1) = K_(v-1) + (2v/x) K_v. I for x <= 2: the power series DLMF 10.25.2. I for x > 2: the continued fraction of I_(v+1)/I_v from the recurrence and the Wronskian I_v K_(v+1) + I_(v+1) K_v = 1/x (derived). I of negative non-whole order for x > 2: DLMF 10.27.2.

Range and errors: nu and x finite, x > 0; a result that overflows gives NoValue. The equations are quoted in the task text that asked for the function (the register records this as read: via); the K integral, the ratio recurrence and the Wronskian are derived.

## bessel_k_nu

Calculates K_nu(x), real order nu, real x > 0, dimensionless.

Steps the code does: K of the two base orders mu and mu + 1 (mu = nu - round(nu), |mu| <= 1/2): the trapezoid rule on exp(x) K_v(x) = int_0^inf exp(-x (cosh t - 1)) cosh(v t) dt (derived; positive terms). K of order nu: the upward recurrence K_(v+1) = K_(v-1) + (2v/x) K_v. I for x <= 2: the power series DLMF 10.25.2. I for x > 2: the continued fraction of I_(v+1)/I_v from the recurrence and the Wronskian I_v K_(v+1) + I_(v+1) K_v = 1/x (derived). I of negative non-whole order for x > 2: DLMF 10.27.2.

Range and errors: nu and x finite, x > 0; a result that overflows gives NoValue. The equations are quoted in the task text that asked for the function (the register records this as read: via); the K integral, the ratio recurrence and the Wronskian are derived.

## bessel_i_nu_scaled

Calculates exp(-x) I_nu(x), real order nu, real x > 0, dimensionless.

Steps the code does: K of the two base orders mu and mu + 1 (mu = nu - round(nu), |mu| <= 1/2): the trapezoid rule on exp(x) K_v(x) = int_0^inf exp(-x (cosh t - 1)) cosh(v t) dt (derived; positive terms). K of order nu: the upward recurrence K_(v+1) = K_(v-1) + (2v/x) K_v. I for x <= 2: the power series DLMF 10.25.2. I for x > 2: the continued fraction of I_(v+1)/I_v from the recurrence and the Wronskian I_v K_(v+1) + I_(v+1) K_v = 1/x (derived). I of negative non-whole order for x > 2: DLMF 10.27.2.

Range and errors: nu and x finite, x > 0; a result that overflows gives NoValue. The equations are quoted in the task text that asked for the function (the register records this as read: via); the K integral, the ratio recurrence and the Wronskian are derived.

## bessel_k_nu_scaled

Calculates exp(x) K_nu(x), real order nu, real x > 0, dimensionless.

Steps the code does: K of the two base orders mu and mu + 1 (mu = nu - round(nu), |mu| <= 1/2): the trapezoid rule on exp(x) K_v(x) = int_0^inf exp(-x (cosh t - 1)) cosh(v t) dt (derived; positive terms). K of order nu: the upward recurrence K_(v+1) = K_(v-1) + (2v/x) K_v. I for x <= 2: the power series DLMF 10.25.2. I for x > 2: the continued fraction of I_(v+1)/I_v from the recurrence and the Wronskian I_v K_(v+1) + I_(v+1) K_v = 1/x (derived). I of negative non-whole order for x > 2: DLMF 10.27.2.

Range and errors: nu and x finite, x > 0; a result that overflows gives NoValue. The equations are quoted in the task text that asked for the function (the register records this as read: via); the K integral, the ratio recurrence and the Wronskian are derived.

## bessel_ik_nu

Calculates the pair (I_nu(x), K_nu(x)) from one run of the steps, real order nu, real x > 0, dimensionless.

Steps the code does: K of the two base orders mu and mu + 1 (mu = nu - round(nu), |mu| <= 1/2): the trapezoid rule on exp(x) K_v(x) = int_0^inf exp(-x (cosh t - 1)) cosh(v t) dt (derived; positive terms). K of order nu: the upward recurrence K_(v+1) = K_(v-1) + (2v/x) K_v. I for x <= 2: the power series DLMF 10.25.2. I for x > 2: the continued fraction of I_(v+1)/I_v from the recurrence and the Wronskian I_v K_(v+1) + I_(v+1) K_v = 1/x (derived). I of negative non-whole order for x > 2: DLMF 10.27.2.

Range and errors: nu and x finite, x > 0; a result that overflows gives NoValue. The equations are quoted in the task text that asked for the function (the register records this as read: via); the K integral, the ratio recurrence and the Wronskian are derived.

## bessel_j_nu

Calculates J_nu(x), real order nu, x > 0.

Steps the code does: a whole order calls the integer functions of src/bessel.rs. Other order: the power series DLMF 10.2.2 for J_nu and J_-nu, and Y_nu = (J_nu cos(nu pi) - J_-nu) / sin(nu pi) from DLMF 10.2.3, with the reflection of Gamma and the Gamma(20 + a) product derived. The result is refused with 'not supported' when the rounding error bound of the series is above the aim (large x, or nu near a whole number).

The equations are quoted in the task text that asked for the function (read: via).

## bessel_y_nu

Calculates Y_nu(x), real order nu, x > 0.

Steps the code does: a whole order calls the integer functions of src/bessel.rs. Other order: the power series DLMF 10.2.2 for J_nu and J_-nu, and Y_nu = (J_nu cos(nu pi) - J_-nu) / sin(nu pi) from DLMF 10.2.3, with the reflection of Gamma and the Gamma(20 + a) product derived. The result is refused with 'not supported' when the rounding error bound of the series is above the aim (large x, or nu near a whole number).

The equations are quoted in the task text that asked for the function (read: via).

## bessel_jy_nu

Calculates the pair (J_nu(x), Y_nu(x)), real order nu, x > 0.

Steps the code does: a whole order calls the integer functions of src/bessel.rs. Other order: the power series DLMF 10.2.2 for J_nu and J_-nu, and Y_nu = (J_nu cos(nu pi) - J_-nu) / sin(nu pi) from DLMF 10.2.3, with the reflection of Gamma and the Gamma(20 + a) product derived. The result is refused with 'not supported' when the rounding error bound of the series is above the aim (large x, or nu near a whole number).

The equations are quoted in the task text that asked for the function (read: via).

