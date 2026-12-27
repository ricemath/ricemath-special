# Bessel I and K of real order (SPECIAL-BESSEL-REAL-ORDER-RS, part 1)

Module `ricemath_special::bessel_real`. Part 2 (below) adds J and Y. Part 3 adds the `_u` and `_f32` forms.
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

# Part 2: J and Y of real order (SPECIAL-BESSEL-REAL-ORDER-RS-2)

No draft of `docs/sverif/proposed/` or `docs/sverif/expansion.md` was read as naming these functions; no draft was moved.

## Signatures and measured accuracy

All take `nu` and `x` (dimensionless reals, `|nu| <= 200`, `0 <= x <= 100000`).

- `bessel_j_nu<T: Float>(nu: T, x: T) -> Result<T, Error>`: `J_nu(x)`.
- `bessel_y_nu<T: Float>(nu: T, x: T) -> Result<T, Error>`: `Y_nu(x)`.
- `bessel_jy_nu<T: Float>(nu: T, x: T) -> Result<(T, T), Error>`: the pair `(J, Y)`; each value is bit for bit the single call.

Measured against mpmath (60 digits) at 1139 points (`tests/data/bessel_real/jy.tsv`, 2181 values; 1400 answered,
781 refused as "not supported"): worst relative error 6.7e-15 over all answered values with `|value| >= 1e-3`,
worst absolute error 6.0e-15 (near zeros). Non-whole `nu` outside the transition region: at most 2.2e-15 (10 ulp, the test bound).
The 6.7e-15 cases are in the transition region (bound 1e-13) or whole `nu` (the result of `bessel_yn`: `Y_50(0.1)` and
`Y_100(0.1)` are 3e-15 off the reference). The absolute bound 1e-15 near zeros is not met everywhere: the series
refusal threshold is 2e-15 absolute, and the test allows 1e-14 only for whole order.

## Method

1. Whole `nu`: `bessel_jn`, `bessel_yn` (the same result). `|nu| <= 200` and `x <= 1e5` for these too.
2. Other `nu`: the power series DLMF 10.2.2 (read via the task text) for `J_nu` and `J_-nu`. The first term is made with
   double-double products (no overflow of the gamma function, no loss from 200 roundings). `Gamma(1 + mu)` for
   `0 <= mu < 1` is the exponential of the crate's `ln Gamma(1 + a)` series for `a <= 1/4`; above it
   `Gamma(20 + a) / prod (a + j)` with the crate's `ln_gamma_difference` (derived from the recurrence of Gamma; the crate's
   own `gamma_core` is 7 ulp off here). Negative order uses the reflection `1/Gamma(1 + o) = -sin(pi o) Gamma(-o) / pi` (derived, not read).
3. `Y_nu = (J_nu cos(nu pi) - J_-nu) / sin(nu pi)`, DLMF 10.2.3 (read via the task text), for both signs of `nu`.
4. A rounding bound `2 eps * (largest term) / |sum|` (and `/ |sin(nu pi)|` for `Y`) decides: if it is above 2e-15 relative
   and above 2e-15 absolute, the call returns `Error::NoValue` "not supported". No wrong digit is returned.

## Region that answers ("supported") and what is refused

- Whole `nu`: all `x` in `0 < x <= 1e5` (integer functions).
- Non-whole `nu` at least 0.25 from a whole number and `x <= 1.5 sqrt(|nu| + 1)`: answered (tested: every such point of the table).
  Other non-whole points answer when the bound allows it (1400 of 2181 values), else "not supported".
- Refused with "not supported": non-whole `nu` with larger `x` (series cancellation), `nu` within about 0.25 of a whole number for `Y`
  (the formula 10.2.3 loses digits; `+-1e-8` of a whole number is always refused), and `x = 0` with negative non-whole `nu`.
- `x = 0`: `J_0 = 1`, `J_nu = 0` for `nu > 0` and negative whole `nu`; `Y = -infinity` for `nu >= 0`, `Y_{-n} = (-1)^n Y_n`.
- `|nu| > 200`, `x < 0`, `x > 1e5`, NaN, infinite: `Error::InvalidInput`.
- A `Y` outside the range of `f64` (small `x`, large `nu`): `Error::NoValue`, as `bessel_yn` does.

## Left out, with the reason

- Large `x` for non-whole `nu` and `Y` near whole `nu`: the recurrences DLMF 10.6, the Wronskians 10.5, the asymptotic
  expansions 10.17 and the uniform expansions 10.20 were not read, and no copy is in `docs/sources/`. No Temme or Steed method
  was written (it was not derived and confirmed in this run). The region is smaller than the aim `0 < x <= 1e5`.
- `f32` and `_u` forms: part 3.

## Generator

`python3 -I tools/oracle/gen_bessel_real.py --check` also confirms at 20 points (60 digits): the series 10.2.2 for `+-nu`,
the formula 10.2.3 for `+-nu`, `J_1/2 = sqrt(2/(pi x)) sin x` and `Y_1/2 = -sqrt(2/(pi x)) cos x`.
`--write-jy tests/data/bessel_real/jy.tsv` writes the table. The reflection of Gamma and the double-double steps are
checked through the table.

# Part 3: `_u` forms, `f32` calls, final note (SPECIAL-BESSEL-REAL-ORDER-RS-3)

No draft of `docs/sverif/proposed/` or `docs/sverif/expansion.md` names these functions; no draft was moved. The spec is
`spec/bessel_real_u.yaml`.

## New signatures

All in `bessel_real`. `nu` is exact (no uncertainty in `nu`: the derivative with respect to the order is not written).
`x` is a `Measured<T>`. The result is `Result<Uncertain<T>, UncertainError>`; the value is bit for bit that of the plain call.

- `bessel_j_nu_u<T: Float>(nu: T, x: Measured<T>)`: `dJ/dx = J_{nu-1} - (nu/x) J_nu` (derived, confirmed).
- `bessel_y_nu_u`: `dY/dx = Y_{nu-1} - (nu/x) Y_nu` (derived, confirmed).
- `bessel_i_nu_u`: `dI/dx = I_{nu-1} - (nu/x) I_nu` (derived, confirmed).
- `bessel_k_nu_u`: `dK/dx = -K_{nu-1} - (nu/x) K_nu` (derived, confirmed).
- `bessel_i_nu_scaled_u`: `S' = S_{nu-1} - (nu/x + 1) S_nu`, `S = e^-x I` (derived, confirmed).
- `bessel_k_nu_scaled_u`: `S' = (1 - nu/x) S_nu - S_{nu-1}`, `S = e^x K` (derived, confirmed).

The DLMF 10.6 and 10.29 recurrences were not read. Each form above is derived and the generator confirms it with `mp.diff`
(60 digits) at 20 points and both signs of `nu` (`python3 -I tools/oracle/gen_bessel_real.py --check`, line "CHECK OK du").

## Measured accuracy

Reference: `tests/data/bessel_real/du.tsv` (`--write-du`; `mp.diff` of mpmath, 60 digits; 12 orders, 5 points). Worst relative
error of the standard deviation: 2.9e-13 (cancellation in `b - (nu/x) a` near zeros of the derivative); the test bound is
1e-12 relative or 1e-15 absolute. Values: bit for bit the plain call. `f32`: the generic functions run with `T = f32`; the
test compares 1349 values of the I and K table with `f32` result at most 5.7e-8 relative (bound 1e-6).

## Region and errors

- Slope region: `-199 <= nu <= 200` and `0 < x <= 1e5`. The plain function must also answer at order `nu - 1`.
- `|nu| > 200`, `x < 0`, `x > 1e5`, NaN, infinite: `Error::InvalidInput` (as the plain call).
- `x = 0` or `nu < -199` (the slope needs order below -200), or a refused order `nu - 1` (J, Y regions of part 2):
  `Error::NoValue` ("not supported").
- Negative, infinite or NaN `std_dev`: `UncertainError::BadStdDev`.
- A slope that is not finite: `UncertainError::Unavailable`.

## Left out, with the reason

- No `_f32` names: the crate has none for like functions; every function is generic over `Float`, so `f32` is the same call.
- No `_propagate` forms and no `_u` form of the pair calls `bessel_jy_nu`, `bessel_ik_nu`: not asked, and the single
  forms cover them.
- No uncertainty in `nu`: the derivative with respect to the order has no recurrence form in this text and was not derived.
- The recurrences DLMF 10.6 and 10.29, the asymptotic and uniform expansions, Temme and Steed methods were not read or
  written (see parts 1 and 2). The J and Y region of part 2 stays smaller than the aim `0 < x <= 1e5`.

## Work list check

`bessel_j_nu`, `bessel_y_nu`, `bessel_i_nu`, `bessel_k_nu`, `bessel_i_nu_scaled`, `bessel_k_nu_scaled`, `bessel_jy_nu` and
`bessel_ik_nu` all exist in `src/bessel_real.rs` with the signatures and the measured accuracy above.

## Languages (SPECIAL-BESSEL-REAL-ORDER-AND-ZEROS-C-BINDINGS)

The eight functions above and the four of `docs/expansion/bessel-zeros-rs.md` are now in the C library
(`rm_special_<name>` and `_f32`; header made by `tools/gen_capi.py`), in C# (`csharp/`, generated), in Java (`java/`, `Special.java`), in Python (`python/pyrmathspecial/_bessel.py`, the C-library layer only), in R (`r/`, generated)
in MATLAB and Octave (`matlab/generated/`), in Perl (`perl/lib/Math/RiceMath/Special/Bessel.pm`) and in the Excel XLL (`excel-xll/`, 9 functions). MATLAB does not offer the pair calls and `bessel_j_zeros`; R does not offer the pairs and the four zero functions (their
generators read one result pointer; the R shapes do not cover two whole-number arguments). the compiled pyo3 module of Python does not have
<<<<<<< HEAD
them yet (its wrappers are written by hand and are not part of this step); the XLL does not have the two pairs and `bessel_j_zeros` (a cell holds one value). The six `_u` forms are exported to C with measured order of zero deviation.
The other language generators require `_propagate` partners and do not expose these forms.
The reference tables are replayed in place by `capi/tests/bessel_real_zeros.rs`, `python/tests/test_bessel_real.py` `r/tests/testthat/test-bessel-real.R`. Fortran and COBOL do not have them yet.

## Languages (SPECIAL-BESSEL-REAL-ORDER-AND-ZEROS-NATIVE-PORTS)

Go has the functions now, as a native port (`go/bessel_real.go`, `go/bessel_zeros.go`). WebAssembly and JavaScript have them (`wasm/src/real_order.rs`, `wasm/js/special.js`); the Excel add-in has them (`excel/src/airy_bessel.ts`). Ada does not have them yet (see `docs/pages/functions.md`).
## C extension header

`capi/include/ricemath_special_bessel.h` exposes the canonical C declarations in
both precisions, including measured forms with zero deviation in the order.
The C tests replay shared references and check details, null pointers and unchanged outputs.
=======
them yet (its wrappers are written by hand and are not part of this step); the XLL does not have the two pairs and `bessel_j_zeros` (a cell holds one value). The six scalar `_u` forms are exported to C; `nu` must have zero deviation.
There is no `_propagate` form for this family.
The reference tables are replayed in place by `capi/tests/bessel_real_zeros.rs`, `python/tests/test_bessel_real.py` `r/tests/testthat/test-bessel-real.R`, `fortran/test/bessel_real.f90` and `cobol/tests/bessel_real.cob`.
## C binding availability

C now exports every function listed in this note in double and float precision.
The scalar uncertainty calls take measured nu with zero deviation and measured x.
See docs/c-api.md for domains, errors and checked examples.
Language coverage and shape limitations are listed above.
>>>>>>> 0356db24b13373358c17de4c48119e77ad5cd615
