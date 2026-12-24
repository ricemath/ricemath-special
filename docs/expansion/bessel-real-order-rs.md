# Bessel I and K of real order (SPECIAL-BESSEL-REAL-ORDER-RS, part 1)

Module `ricemath_special::bessel_real`. Part 2 adds J and Y. Part 3 adds the `_u` and `_f32` forms.
No draft of `docs/sverif/proposed/` or `docs/sverif/expansion.md` names these functions; no draft was moved.

## Signatures and measured accuracy

All take `nu` and `x` (dimensionless reals, `|nu| <= 200`, `0 <= x <= 100000`). Measured against mpmath
(60 digits) at 1100 points (`tests/data/bessel_real/ik.tsv`), worst relative error 4.6e-15
(21 ulp); all but 17 of 4400 values are within 10 ulp. The test bound is 5e-15 in general and 1e-13
for `0.5 |nu| <= x <= 2 |nu|`. The 10 ulp aim is not met everywhere: the large cases are `K` at
`x << nu` (recurrence over many orders, 4.5e-15) and the scaled `I` at `x >= 1e4` (continued fraction, 3.5e-15).
No region returns "not supported" because of accuracy.

- `bessel_i_nu<T: Float>(nu: T, x: T) -> Result<T, Error>`: `I_nu(x)`. Worst case 4.6e-15 (shared table).
- `bessel_k_nu<T: Float>(nu: T, x: T) -> Result<T, Error>`: `K_nu(x)`. Worst case 4.5e-15 (`nu = 100`, `x = 0.1`).
- `bessel_i_nu_scaled<T: Float>(nu: T, x: T) -> Result<T, Error>`: `e^-x I_nu(x)`. Worst case 3.4e-15 (`x = 1e5`).
- `bessel_k_nu_scaled<T: Float>(nu: T, x: T) -> Result<T, Error>`: `e^x K_nu(x)`. Worst case 4.5e-15.
- `bessel_ik_nu<T: Float>(nu: T, x: T) -> Result<(T, T), Error>`: the pair; it is the same code as the single calls.

## Method

1. `e^x K_v(x) = int_0^inf exp(-x (cosh t - 1)) cosh(v t) dt` (derived, not read; confirmed by the generator).
   Trapezoid rule, step `min(0.2, 0.45 / sqrt(x))`, for the orders `|mu|` and `mu + 1`, `mu = nu - round(nu)`.
2. `K_{v+1} = K_{v-1} + (2 v / x) K_v` upward to order `nu` (derived from the recurrence of `src/bessel.rs`; confirmed).
3. `I_nu(x)` for `x <= 2`: the series DLMF 10.25.2 (read via the task text).
4. `I_nu(x)` for `x > 2`: `r = I_{v+1}/I_v` by the continued fraction of the recurrence (derived, confirmed), then the
   Wronskian `I_v K_{v+1} + I_{v+1} K_v = 1/x` (derived, not read, confirmed): `I_v = 1 / (x (K_{v+1} + r K_v))`.
5. Negative non-whole `nu`: `I_{-v} = I_v + (2/pi) sin(v pi) K_v` (DLMF 10.27.2, via the task text), and `K_{-v} = K_v`.
6. Whole `nu`: the functions `bessel_in`, `bessel_ine`, `bessel_kne` are called (the same result).

## Limits, errors and overflow

- `|nu| > 200`, `x < 0`, `x > 100000`, NaN or infinite: `Error::InvalidInput`.
- `x = 0`: `I_0 = 1`, `I_nu = 0` for `nu > 0` and for negative whole `nu`, `K = +infinity` (the integer
  function `bessel_kn` gives `NoValue` at 0; the task text asks for the limit here).
- `I` at `x = 0` with negative non-whole `nu`: `Error::NoValue` ("not supported"), as the task text gives no limit.
- A result above the largest `f64` (`I` for `x` above about 713, `K` for small `x` and large `nu`): `Error::NoValue`,
  as for the integer functions. Use the scaled forms for large `x`. `bessel_ik_nu` fails when `I` overflows.
- `K` underflows to 0 or a subnormal value for `x` above about 700 (use the scaled form).

## Left out

- The recurrences DLMF 10.29, the Wronskians 10.28, the asymptotic expansions 10.40 and the uniform expansions 10.41
  were not read. No Temme or Steed method was written. The 10 ulp aim is missed in the cases above because only
  the three-term recurrence and the continued fraction were used.
- `f32` and `_u` forms: part 3. J and Y: part 2.

## Generator

`python3 -I tools/oracle/gen_bessel_real.py --check` confirms at 20 points (60 digits): the K integral, the K and I
recurrences, the Wronskian, 10.27.2, 10.27.3, 10.25.2 and `K_{1/2} = sqrt(pi/(2x)) e^-x`.
`--write tests/data/bessel_real/ik.tsv` writes the table. The generator shares no code with the crate.
