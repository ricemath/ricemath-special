# Language coverage

Each language folder of this library offers the functions of the C header. A function that a
language does not have, and that cannot be there, has a row in the table below with the technical
reason. A function that is not written yet is in `tools/language_gaps/LANGUAGE.txt` (one file for each language), and the list only
becomes shorter.

| language | function | reason |
| --- | --- | --- |
| excel | bulk_stats_merge | The C API requires caller-owned mutable statistics structs with pointer fields and opaque accumulator state. Office.js worksheet cells carry only values, not persistent mutable records or wasm-memory handles, so these structs cannot be passed between worksheet calls. |
| excel | call_batch_stats | The C API requires caller-owned mutable statistics structs with pointer fields and opaque accumulator state. Office.js worksheet cells carry only values, not persistent mutable records or wasm-memory handles, so these structs cannot be passed between worksheet calls. |
| excel-xll | bessel_ik_nu | The C function writes two output pointers; the real-order XLL shape returns one scalar. Use SPECIAL.BESSEL_I_NU and SPECIAL.BESSEL_K_NU. |
| excel-xll | bessel_in | The C function takes a signed 32-bit order; the XLL order shape is unsigned. Use the corresponding BESSEL_*_FILL function for nonnegative orders. |
| excel-xll | bessel_ine | The C function takes a signed 32-bit order; the XLL order shape is unsigned. Use the corresponding BESSEL_*_FILL function for nonnegative orders. |
| excel-xll | bessel_j_zeros | The C function takes an unsigned order and a buffer length; XLL list shapes accept a real argument or a length. Use SPECIAL.BESSEL_J_ZERO for each index. |
| excel-xll | bessel_jn | The C function takes a signed 32-bit order; the XLL order shape is unsigned. Use the corresponding BESSEL_*_FILL function for nonnegative orders. |
| excel-xll | bessel_jy_nu | The C function writes two output pointers; the real-order XLL shape returns one scalar. Use SPECIAL.BESSEL_J_NU and SPECIAL.BESSEL_Y_NU. |
| excel-xll | bessel_kn | The C function takes a signed 32-bit order; the XLL order shape is unsigned. Use the corresponding BESSEL_*_FILL function for nonnegative orders. |
| excel-xll | bessel_kne | The C function takes a signed 32-bit order; the XLL order shape is unsigned. Use the corresponding BESSEL_*_FILL function for nonnegative orders. |
| excel-xll | bessel_yn | The C function takes a signed 32-bit order; the XLL order shape is unsigned. Use the corresponding BESSEL_*_FILL function for nonnegative orders. |
| excel-xll | bose_einstein_propagate | The C call accepts measured arrays and a correlation matrix and returns a gradient buffer; XLL _U shapes accept independent scalar values and deviations and return value, std_dev and note only. |
| excel-xll | bose_einstein_u | the name is SPECIAL.BOSE_EINSTEIN_U |
| excel-xll | bulk_stats_merge | The C call mutates caller-owned statistics records containing pointers to summaries, limits, bins and groups; XLL cells expose no such record handles. |
| excel-xll | call_batch | The C call requires arrays of column pointers and a row-status buffer; XLL inputs are scalar doubles and do not accept worksheet ranges or pointer arrays. |
| excel-xll | call_batch_stats | The C call requires column pointers, row statuses and a mutable bulk-statistics record; XLL scalar inputs cannot carry these buffers or records. |
| excel-xll | cos_integral_propagate | The C call accepts measured arrays and a correlation matrix and returns a gradient buffer; XLL _U shapes accept independent scalar values and deviations and return value, std_dev and note only. |
| excel-xll | cos_integral_u | the name is SPECIAL.COS_INTEGRAL_U |
| excel-xll | cosh_integral_propagate | The C call accepts measured arrays and a correlation matrix and returns a gradient buffer; XLL _U shapes accept independent scalar values and deviations and return value, std_dev and note only. |
| excel-xll | cosh_integral_u | the name is SPECIAL.COSH_INTEGRAL_U |
| excel-xll | dirichlet_character_info | The C result is a record of four unsigned character properties; the scalar XLL return shape and real sequence list shapes cannot represent that record. |
| excel-xll | dirichlet_character_value | The C result is a complex pair, which the scalar XLL return shape cannot hold; the supported list shapes are real Airy values and zero or order sequences. |
| excel-xll | dirichlet_l | The C result is a complex pair, which the scalar XLL return shape cannot hold; the supported list shapes are real Airy values and zero or order sequences. |
| excel-xll | erf_complex | The C result is a complex pair, which the scalar XLL return shape cannot hold; the supported list shapes are real Airy values and zero or order sequences. |
| excel-xll | erfc_complex | The C result is a complex pair, which the scalar XLL return shape cannot hold; the supported list shapes are real Airy values and zero or order sequences. |
| excel-xll | erfi_complex | The C result is a complex pair, which the scalar XLL return shape cannot hold; the supported list shapes are real Airy values and zero or order sequences. |
| excel-xll | expint_ei_propagate | The C call accepts measured arrays and a correlation matrix and returns a gradient buffer; XLL _U shapes accept independent scalar values and deviations and return value, std_dev and note only. |
| excel-xll | expint_ei_scaled_propagate | The C call accepts measured arrays and a correlation matrix and returns a gradient buffer; XLL _U shapes accept independent scalar values and deviations and return value, std_dev and note only. |
| excel-xll | expint_ei_scaled_u | the name is SPECIAL.EXPINT_EI_SCALED_U |
| excel-xll | expint_ei_u | the name is SPECIAL.EXPINT_EI_U |
| excel-xll | expint_ein_propagate | The C call accepts measured arrays and a correlation matrix and returns a gradient buffer; XLL _U shapes accept independent scalar values and deviations and return value, std_dev and note only. |
| excel-xll | expint_ein_u | the name is SPECIAL.EXPINT_EIN_U |
| excel-xll | faddeeva_w | The C result is a complex pair, which the scalar XLL return shape cannot hold; the supported list shapes are real Airy values and zero or order sequences. |
| excel-xll | fermi_dirac_propagate | The C call accepts measured arrays and a correlation matrix and returns a gradient buffer; XLL _U shapes accept independent scalar values and deviations and return value, std_dev and note only. |
| excel-xll | fermi_dirac_u | the name is SPECIAL.FERMI_DIRAC_U |
| excel-xll | fresnel | The C function writes two output pointers; the scalar XLL shape returns one value. Use SPECIAL.FRESNEL_C and SPECIAL.FRESNEL_S. |
| excel-xll | fresnel_c_propagate | The C call accepts measured arrays and a correlation matrix and returns a gradient buffer; XLL _U shapes accept independent scalar values and deviations and return value, std_dev and note only. |
| excel-xll | fresnel_c_u | the name is SPECIAL.FRESNEL_C_U |
| excel-xll | fresnel_s_propagate | The C call accepts measured arrays and a correlation matrix and returns a gradient buffer; XLL _U shapes accept independent scalar values and deviations and return value, std_dev and note only. |
| excel-xll | fresnel_s_u | the name is SPECIAL.FRESNEL_S_U |
| excel-xll | function_arity | The C registry query returns an integer directly and uses a negative sentinel for an unknown ID; XLL scalar shapes wrap status-returning calls with a separate double output. |
| excel-xll | function_count | The C registry query has no input arguments; XLL numeric shapes require at least one scalar input and wrap fallible real-valued calls. |
| excel-xll | function_id | The C registry lookup requires a character string input and an integer output pointer; XLL numeric shapes accept scalar doubles only. |
| excel-xll | function_name | The C registry lookup writes a caller-owned character buffer; XLL scalar shapes return real numbers and list shapes return real sequences. |
| excel-xll | hurwitz_zeta_complex | The C result is a complex pair, which the scalar XLL shape cannot hold; the supported list shapes are real Airy values and zero or order sequences. |
| excel-xll | hyp1f1_u | the name is SPECIAL.HYP1F1_U |
| excel-xll | hyperu_u | the name is SPECIAL.HYPERU_U |
| excel-xll | lambert_w0_u | the name is SPECIAL.LAMBERT_W0_U |
| excel-xll | lambert_wm1_u | the name is SPECIAL.LAMBERT_WM1_U |
