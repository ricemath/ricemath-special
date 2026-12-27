# Methods of src/airy.rs

What each function calculates and what the code does. The code decides; the sources are in docs/bibliography/functions.toml.

## airy_ai

Calculates the Airy function Ai(x). Equation: y'' = x y (x real, no unit); Ai = c1 f - c2 g with c1 = Ai(0), c2 = -Ai'(0), with Ai(0) and -Ai'(0) from src/airy_consts.rs.

For |x| <= 9 the code sums the Maclaurin series of the two solutions f (f(0)=1, f'(0)=0) and g (g(0)=0, g'(0)=1) of y'' = x y in double-double, with the coefficient recurrence a(n+3) = a(n) / ((n+3)(n+2)). For x > 9 or x < -9 it uses the asymptotic series in 1/zeta, zeta = (2/3)|x|^(3/2) (non-oscillating for x > 0; with the angle zeta - pi/4 for x < 0). The result is rounded to the type.

Range and errors: finite x; Ai underflows to 0 above about x = 105. An input that is not finite gives InvalidInput. Source: the equation y'' = x y and the series are the usual handbook forms; none was read (see the register).

## airy_aip

Calculates the derivative Ai'(x). Equation: y'' = x y (x real, no unit); Ai' = c1 f' - c2 g' from the differentiated series, with Ai(0) and -Ai'(0) from src/airy_consts.rs.

For |x| <= 9 the code sums the Maclaurin series of the two solutions f (f(0)=1, f'(0)=0) and g (g(0)=0, g'(0)=1) of y'' = x y in double-double, with the coefficient recurrence a(n+3) = a(n) / ((n+3)(n+2)). For x > 9 or x < -9 it uses the asymptotic series in 1/zeta, zeta = (2/3)|x|^(3/2) (non-oscillating for x > 0; with the angle zeta - pi/4 for x < 0). The result is rounded to the type.

Range and errors: finite x; it underflows to 0 for large x. An input that is not finite gives InvalidInput. Source: the equation y'' = x y and the series are the usual handbook forms; none was read (see the register).

## airy_bi

Calculates the Airy function Bi(x). Equation: y'' = x y (x real, no unit); Bi = sqrt(3) (c1 f + c2 g), with Ai(0) and -Ai'(0) from src/airy_consts.rs.

For |x| <= 9 the code sums the Maclaurin series of the two solutions f (f(0)=1, f'(0)=0) and g (g(0)=0, g'(0)=1) of y'' = x y in double-double, with the coefficient recurrence a(n+3) = a(n) / ((n+3)(n+2)). For x > 9 or x < -9 it uses the asymptotic series in 1/zeta, zeta = (2/3)|x|^(3/2) (non-oscillating for x > 0; with the angle zeta - pi/4 for x < 0). The result is rounded to the type.

Range and errors: finite x; Bi overflows above about x = 104 (NoValue). An input that is not finite gives InvalidInput. Source: the equation y'' = x y and the series are the usual handbook forms; none was read (see the register).

## airy_bip

Calculates the derivative Bi'(x). Equation: y'' = x y (x real, no unit); Bi' = sqrt(3) (c1 f' + c2 g'), with Ai(0) and -Ai'(0) from src/airy_consts.rs.

For |x| <= 9 the code sums the Maclaurin series of the two solutions f (f(0)=1, f'(0)=0) and g (g(0)=0, g'(0)=1) of y'' = x y in double-double, with the coefficient recurrence a(n+3) = a(n) / ((n+3)(n+2)). For x > 9 or x < -9 it uses the asymptotic series in 1/zeta, zeta = (2/3)|x|^(3/2) (non-oscillating for x > 0; with the angle zeta - pi/4 for x < 0). The result is rounded to the type.

Range and errors: finite x; it overflows above about x = 104 (NoValue). An input that is not finite gives InvalidInput. Source: the equation y'' = x y and the series are the usual handbook forms; none was read (see the register).

## airy_aie

Calculates the scaled function exp(zeta) Ai(x) for x >= 0. Equation: y'' = x y (x real, no unit); the unscaled series with the factor exp(zeta) applied, zeta = (2/3) x^(3/2), with Ai(0) and -Ai'(0) from src/airy_consts.rs.

For |x| <= 9 the code sums the Maclaurin series of the two solutions f (f(0)=1, f'(0)=0) and g (g(0)=0, g'(0)=1) of y'' = x y in double-double, with the coefficient recurrence a(n+3) = a(n) / ((n+3)(n+2)). For x > 9 or x < -9 it uses the asymptotic series in 1/zeta, zeta = (2/3)|x|^(3/2) (non-oscillating for x > 0; with the angle zeta - pi/4 for x < 0). The result is rounded to the type.

Range and errors: finite x; x < 0 gives an error because the scale is for x >= 0. An input that is not finite gives InvalidInput. Source: the equation y'' = x y and the series are the usual handbook forms; none was read (see the register).

## airy_aipe

Calculates the scaled derivative exp(zeta) Ai'(x) for x >= 0. Equation: y'' = x y (x real, no unit); as for airy_aie, applied to Ai', with Ai(0) and -Ai'(0) from src/airy_consts.rs.

For |x| <= 9 the code sums the Maclaurin series of the two solutions f (f(0)=1, f'(0)=0) and g (g(0)=0, g'(0)=1) of y'' = x y in double-double, with the coefficient recurrence a(n+3) = a(n) / ((n+3)(n+2)). For x > 9 or x < -9 it uses the asymptotic series in 1/zeta, zeta = (2/3)|x|^(3/2) (non-oscillating for x > 0; with the angle zeta - pi/4 for x < 0). The result is rounded to the type.

Range and errors: finite x; x < 0 gives an error. An input that is not finite gives InvalidInput. Source: the equation y'' = x y and the series are the usual handbook forms; none was read (see the register).

## airy_bie

Calculates the scaled function exp(-zeta) Bi(x) for x >= 0. Equation: y'' = x y (x real, no unit); as for airy_aie with the factor exp(-zeta), with Ai(0) and -Ai'(0) from src/airy_consts.rs.

For |x| <= 9 the code sums the Maclaurin series of the two solutions f (f(0)=1, f'(0)=0) and g (g(0)=0, g'(0)=1) of y'' = x y in double-double, with the coefficient recurrence a(n+3) = a(n) / ((n+3)(n+2)). For x > 9 or x < -9 it uses the asymptotic series in 1/zeta, zeta = (2/3)|x|^(3/2) (non-oscillating for x > 0; with the angle zeta - pi/4 for x < 0). The result is rounded to the type.

Range and errors: finite x; x < 0 gives an error. An input that is not finite gives InvalidInput. Source: the equation y'' = x y and the series are the usual handbook forms; none was read (see the register).

## airy_bipe

Calculates the scaled derivative exp(-zeta) Bi'(x) for x >= 0. Equation: y'' = x y (x real, no unit); as for airy_bie, applied to Bi', with Ai(0) and -Ai'(0) from src/airy_consts.rs.

For |x| <= 9 the code sums the Maclaurin series of the two solutions f (f(0)=1, f'(0)=0) and g (g(0)=0, g'(0)=1) of y'' = x y in double-double, with the coefficient recurrence a(n+3) = a(n) / ((n+3)(n+2)). For x > 9 or x < -9 it uses the asymptotic series in 1/zeta, zeta = (2/3)|x|^(3/2) (non-oscillating for x > 0; with the angle zeta - pi/4 for x < 0). The result is rounded to the type.

Range and errors: finite x; x < 0 gives an error. An input that is not finite gives InvalidInput. Source: the equation y'' = x y and the series are the usual handbook forms; none was read (see the register).

## airy

Calculates the four values (Ai, Ai', Bi, Bi') at one x in one call. It runs the same series or asymptotic branch as airy_ai, airy_aip, airy_bi and airy_bip once and returns the four results. Range and errors are those of the single functions; the Wronskian Ai Bi' - Ai' Bi = 1/pi holds as a check in the tests.

## airy_scaled

Calculates the four scaled values (exp(zeta) Ai, exp(zeta) Ai', exp(-zeta) Bi, exp(-zeta) Bi') at one x >= 0 in one call, with the same branches as airy. x < 0 gives an error.

## airy_ai_zeros

Calculates the first n values of the zeros of Ai (a_k). Equation: Ai(x) = 0 on the negative axis.

Steps the code does: a first guess from the leading term of the oscillating asymptotic series (guess for the k-th zero), then Newton's method on the function, using Ai'' = x Ai (the same for Bi) for the derivative. Range: out.len() <= 100000; a longer slice gives an error. The method is written from the equation y'' = x y; no source was read.

## airy_aip_zeros

Calculates the first n values of the zeros of Ai' (a'_k). Equation: Ai'(x) = 0 on the negative axis.

Steps the code does: a first guess from the leading term of the oscillating asymptotic series (guess for the k-th zero), then Newton's method on the function, using Ai'' = x Ai (the same for Bi) for the derivative. Range: out.len() <= 100000; a longer slice gives an error. The method is written from the equation y'' = x y; no source was read.

## airy_bi_zeros

Calculates the first n values of the zeros of Bi (b_k). Equation: Bi(x) = 0 on the negative axis.

Steps the code does: a first guess from the leading term of the oscillating asymptotic series (guess for the k-th zero), then Newton's method on the function, using Ai'' = x Ai (the same for Bi) for the derivative. Range: out.len() <= 100000; a longer slice gives an error. The method is written from the equation y'' = x y; no source was read.

## airy_bip_zeros

Calculates the first n values of the zeros of Bi' (b'_k). Equation: Bi'(x) = 0 on the negative axis.

Steps the code does: a first guess from the leading term of the oscillating asymptotic series (guess for the k-th zero), then Newton's method on the function, using Ai'' = x Ai (the same for Bi) for the derivative. Range: out.len() <= 100000; a longer slice gives an error. The method is written from the equation y'' = x y; no source was read.

