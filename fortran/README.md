# Ricemath Special for Fortran

The Fortran module `ricemath_special` (file `fortran/src/ricemath_special.f90`) wraps the C library. It needs the C library `ricemath_special_capi` at link time.

## Call a function

Each function is a subroutine. The status is 0 when the call works.

```fortran
use, intrinsic :: iso_c_binding
use ricemath_special
real(c_double) :: r
integer :: status
call rm_gamma(2.5_c_double, r, status)
if (status /= 0) print '(a)', rm_error_kind_name(status)
```

If the status is not 0, `rm_error_kind(status)` tells the kind of the error, and the optional last argument `detail` tells which input was wrong.

## Airy, Bessel and stable helper functions

The module has the Airy functions (`rm_airy`, `rm_airy_scaled`, `rm_airy_ai`, `rm_airy_aip`, `rm_airy_bi`, `rm_airy_bip`, the scaled forms `rm_airy_aie`, `rm_airy_aipe`, `rm_airy_bie`, `rm_airy_bipe`, and the zeros `rm_airy_ai_zeros`, `rm_airy_aip_zeros`, `rm_airy_bi_zeros`, `rm_airy_bip_zeros`), the Bessel functions of order 0 and 1 (`rm_bessel_j0`, `rm_bessel_j1`, `rm_bessel_y0`, `rm_bessel_y1`, `rm_bessel_i0`, `rm_bessel_i1`, `rm_bessel_i0e`, `rm_bessel_i1e`, `rm_bessel_k0`, `rm_bessel_k1`, `rm_bessel_k0e`, `rm_bessel_k1e`), the fill subroutines (`rm_bessel_j_fill`, `rm_bessel_y_fill`, `rm_bessel_i_fill`, `rm_bessel_ie_fill`, `rm_bessel_k_fill`, `rm_bessel_ke_fill`) and the stable helpers (`rm_cosm1`, `rm_expit`, `rm_exprel`, `rm_hypot3`, `rm_log1mexp`, `rm_log1pexp`, `rm_log1pmx`, `rm_log_expit`, `rm_logaddexp`, `rm_logit`). Each has a double and a single precision form under one generic name. These calls give a plain number only.

- `call rm_airy(x, v, status)` writes Ai, Ai', Bi and Bi' to `v(4)`.
- A fill subroutine writes the values of order 0 to `size(result) - 1` to `result(:)`. A zeros subroutine writes the first `size(result)` zeros.
- An invalid input gives `rm_invalid_input` in `status`; a pole or an overflow gives `rm_no_value`.

The tests `airy_bessel` and `stable` compare the results with the reference data of `tests/data`. The test `coverage` reads the C header and fails when a function is not in the module and not in its list of exceptions.

## Numbers with an uncertainty (optional)

A guide for all languages: [numbers with an uncertainty](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Use this section only when an input has a standard deviation. You do not need it for plain calls.

A `measured` number holds a value and a standard deviation. The measured call has the same name as the plain call. It takes one `measured` for each input, in the order of the plain call, and gives a `measured_result`.

| Plain call | Measured call |
|---|---|
| `call rm_beta(2.5_c_double, 3.5_c_double, r, status)` | `call rm_beta(measured(2.5_c_double, 0.1_c_double), measured(3.5_c_double, 0.2_c_double), res, status)` |

The value `res%value` has the same bits as the plain result. `res%std_dev` is the standard deviation of the result. `res%gradient(1:res%n_inputs)` holds the slope for each input. A standard deviation of 0 means an exact input. A negative, infinite or NaN standard deviation gives an error, and `rm_detail_field(detail)` is `std_dev`.

To tell the library that the inputs are linked, give the optional argument `correlation`, a square matrix with one row for each input: `call rm_beta(a, b, res, status, correlation=c)`. Without it, the inputs are independent.

### How to read the note

A result can carry a note. Read it with `rm_note_text(res)`.

- Empty text: nothing to report.
- `near_limit: x`: the input `x` is within 2 standard deviations of its limit, or a formula changes near the input. The result is complete and the status is 0. Check that the standard deviation is good enough for you.
- No result: when the only output cannot be given with a correct standard deviation, the status is `rm_unavailable` and there is no value.

Plain calls do not change: their names, arguments, errors and results are the same as before.

Functions with a measured call: `rm_gamma`, `rm_ln_gamma`, `rm_digamma`, `rm_trigamma`, `rm_erf`, `rm_erfc`, `rm_erfcx`, `rm_dawson`, `rm_beta`, `rm_ln_beta`, `rm_gamma_ratio`, `rm_pochhammer`, `rm_gamma_p`, `rm_gamma_q`, `rm_gamma_p_inv`, `rm_gamma_q_inv`, `rm_beta_inc`, `rm_beta_inc_inv`.

The module also reaches the C functions with the ending `_propagate` through these calls.
