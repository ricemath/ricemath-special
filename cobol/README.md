# Ricemath Special for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

COBOL programs call the C library `ricemath_special_capi` with `CALL`. The copybooks are in `cobol/copy`. Build with GnuCOBOL: `cobc -x -fstatic-call -I cobol/copy -o prog prog.cob libricemath_special_capi.a -lpthread -ldl -lm`.

## Call a function

Each function takes its inputs by value, and gives the result and a detail record by reference. The return value is the status. The status is 0 when the call works.

```cobol
       WORKING-STORAGE SECTION.
       01 WS-X          COMP-2.
       01 WS-R          COMP-2.
       01 WS-RC         BINARY-LONG.
       COPY RMSTATUS.
       COPY RMDETAIL.
       PROCEDURE DIVISION.
           MOVE 2.5 TO WS-X
           CALL "rm_special_gamma" USING BY VALUE WS-X
               BY REFERENCE WS-R BY REFERENCE RM-DETAIL
               RETURNING WS-RC
```

If the status is not 0, it is the kind of the error, and `RM-DETAIL` tells which input was wrong. The names of the kinds are in `RMSTATUS`.

`gamma_sign` (the sign of gamma, +1 or -1) is a plain call only: `CALL "rm_special_gamma_sign" USING BY VALUE WS-X BY REFERENCE WS-R BY REFERENCE RM-DETAIL RETURNING WS-RC`. It has no `-U` form because a sign has no slope. The tests replay its fixture rows.

## Numbers with an uncertainty (optional)

Use this section only when an input has a standard deviation. You do not need it for plain calls.

Add `COPY RMUNCERT.` in WORKING-STORAGE, and `COPY RMUNCERT-NOTE.` and `COPY rmuncert-proc.` in the PROCEDURE DIVISION. For each input, in the order of the plain call, move the value to `RM-U-VALUE(i)` and the standard deviation to `RM-U-SD(i)`. Then `PERFORM RM-<NAME>-U`.

| Plain call | Call with uncertainty |
|---|---|
| `CALL "rm_special_gamma" USING BY VALUE WS-X BY REFERENCE WS-R BY REFERENCE RM-DETAIL RETURNING WS-RC` | `MOVE 2.5 TO RM-U-VALUE(1)`, `MOVE 0.1 TO RM-U-SD(1)`, `PERFORM RM-GAMMA-U` |

The paragraphs call the C functions with the ending `_propagate`. `RM-U-RESULT` has the same bits as the plain result. `RM-U-RESULT-SD` is the standard deviation of the result. `RM-U-SLOPE(i)` is the slope for each input. A standard deviation of 0 means an exact input. A standard deviation that is negative, infinite or NaN gives an error status that names `std_dev`. `RM-U-STATUS` is the status of the call. The full program is `cobol/examples/measured.cob`.

### How to read the note

After each `-U` call, `RM-U-NOTE-KIND` and `RM-U-NOTE-TEXT` hold the note. `RM-NOTE-TEXT-U` is the text call.

- `RM-U-NOTE-KIND` = 0: nothing to report.
- `RM-U-NOTE-KIND` = 1 (`near_limit`): the input `RM-U-NOTE-INPUT` is within 2 standard deviations of its limit, or a formula changes near the input. The result is complete and `RM-U-STATUS` is 0. Check that the standard deviation is good enough for you.
- `RM-U-NOTE-KIND` = 2 (`unavailable`): the output cannot be given with a correct standard deviation. `RM-U-NOTE-TEXT` says why.

Plain calls do not change: their names, arguments, errors and results are the same as before.

Not in this language yet: the Bessel functions of real order (`bessel_j_nu`, `bessel_y_nu`, `bessel_i_nu`, `bessel_k_nu`, `bessel_i_nu_scaled`, `bessel_k_nu_scaled`, `bessel_jy_nu`, `bessel_ik_nu`) and the Bessel zeros (`bessel_j_zero`, `bessel_y_zero`, `bessel_j_prime_zero`, `bessel_j_zeros`). The C library, C# and Java have them. This language has no wrapper for them yet, because the pair results and the two-integer calls need their own code and tests here. See docs/pages/functions.md.
