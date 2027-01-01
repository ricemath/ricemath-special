# Language coverage

Each language folder of this library offers the functions of the C header. A function that a
language does not have, and that cannot be there, has a row in the table below with the technical
reason. A function that is not written yet is in `tools/language_gaps/LANGUAGE.txt` (one file for each language), and the list only
becomes shorter.

| language | function | reason |
| --- | --- | --- |
| wasm | *_i64 | The forms of this language come with its own task. |
| wasm | *_ratio | The forms of this language come with its own task. |
| go | *_i64 | The forms of this language come with its own task. |
| go | *_ratio | The forms of this language come with its own task. |
| ada | *_i64 | The forms of this language come with its own task. |
| ada | *_ratio | The forms of this language come with its own task. |
| r | *_i64 | The forms of this language come with its own task. |
| r | *_ratio | The forms of this language come with its own task. |
| java | *_i64 | The forms of this language come with its own task. |
| java | *_ratio | The forms of this language come with its own task. |
| csharp | *_i64 | The forms of this language come with its own task. |
| csharp | *_ratio | The forms of this language come with its own task. |
| fortran | *_i64 | The forms of this language come with its own task. |
| fortran | *_ratio | The forms of this language come with its own task. |
| cobol | *_i64 | The forms of this language come with its own task. |
| cobol | *_ratio | The forms of this language come with its own task. |
| perl | *_i64 | The forms of this language come with its own task. |
| perl | *_ratio | The forms of this language come with its own task. |
| matlab | *_i64 | The forms of this language come with its own task. |
| matlab | *_ratio | The forms of this language come with its own task. |
| excel | *_i64 | The forms of this language come with its own task. |
| excel | *_ratio | The forms of this language come with its own task. |
| excel-xll | *_i64 | The forms of this language come with its own task. |
| excel-xll | *_ratio | The forms of this language come with its own task. |
| ada | bose_einstein_u | the name is Ricemath_Special.Uncertain.Bose_Einstein (Measured overload) |
| ada | dirichlet_character_info | the name is Ricemath_Special.Zeta_Complex.Make_Character with Is_Principal, Is_Even, Order and Conductor |
| ada | dirichlet_character_value | the name is Ricemath_Special.Zeta_Complex.Value after Make_Character |
| ada | fermi_dirac_u | the name is Ricemath_Special.Uncertain.Fermi_Dirac (Measured overload) |
| ada | summary_init | the name is Ricemath_Special.Bulk.Initialize_Summary |
| ada | summary_merge | the name is Ricemath_Special.Bulk.Bulk_Stats_Merge; with summary-only objects it joins their summaries |
| ada | summary_values_get | the name is Ricemath_Special.Bulk.Read_Summary |
| csharp | summary_merge | the name is BulkStatistics.Merge; with summary-only objects it joins their summaries |
| excel | bulk_stats_merge | The C API requires caller-owned mutable statistics structs with pointer fields and opaque accumulator state. Office.js worksheet cells carry only values, not persistent mutable records or wasm-memory handles, so these structs cannot be passed between worksheet calls. |
| excel | call_batch_stats | The C API requires caller-owned mutable statistics structs with pointer fields and opaque accumulator state. Office.js worksheet cells carry only values, not persistent mutable records or wasm-memory handles, so these structs cannot be passed between worksheet calls. |
| excel | summary_init | The C API operates on caller-owned opaque mutable summary accumulator state, initialized and updated in wasm memory. Office.js worksheet cells cannot retain this state or persistent wasm-memory handles between calls. |
| excel | summary_merge | The C API operates on caller-owned opaque mutable summary accumulator state, initialized and updated in wasm memory. Office.js worksheet cells cannot retain this state or persistent wasm-memory handles between calls. |
| excel | summary_values_get | The C API operates on caller-owned opaque mutable summary accumulator state, initialized and updated in wasm memory. Office.js worksheet cells cannot retain this state or persistent wasm-memory handles between calls. |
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
| excel-xll | ln_hyp1f1 | The C call writes a pair of ln absolute M and its sign into a two-value buffer; the scalar XLL shape returns one value and the list shapes produce Airy values or zero and order sequences. |
| excel-xll | log_integral_offset_propagate | The C call accepts measured arrays and a correlation matrix and returns a gradient buffer; XLL _U shapes accept independent scalar values and deviations and return value, std_dev and note only. |
| excel-xll | log_integral_offset_u | the name is SPECIAL.LOG_INTEGRAL_OFFSET_U |
| excel-xll | log_integral_propagate | The C call accepts measured arrays and a correlation matrix and returns a gradient buffer; XLL _U shapes accept independent scalar values and deviations and return value, std_dev and note only. |
| excel-xll | log_integral_u | the name is SPECIAL.LOG_INTEGRAL_U |
| excel-xll | logsumexp | The C call takes an input array and length; XLL numeric inputs are scalar doubles and the list shapes only produce output sequences, so they cannot pass input arrays. |
| excel-xll | logsumexp_weighted | The C call takes an input array and length; XLL numeric inputs are scalar doubles and the list shapes only produce output sequences, so they cannot pass input arrays. |
| excel-xll | polylog_propagate | The C call accepts measured arrays and a correlation matrix and returns a gradient buffer; XLL _U shapes accept independent scalar values and deviations and return value, std_dev and note only. |
| excel-xll | polylog_u | the name is SPECIAL.POLYLOG_U |
| excel-xll | sin_cos_integral | The C function writes two output pointers; the scalar XLL shape returns one value. Use SPECIAL.SIN_INTEGRAL and SPECIAL.COS_INTEGRAL. |
| excel-xll | sin_integral_propagate | The C call accepts measured arrays and a correlation matrix and returns a gradient buffer; XLL _U shapes accept independent scalar values and deviations and return value, std_dev and note only. |
| excel-xll | sin_integral_u | the name is SPECIAL.SIN_INTEGRAL_U |
| excel-xll | sinh_integral_propagate | The C call accepts measured arrays and a correlation matrix and returns a gradient buffer; XLL _U shapes accept independent scalar values and deviations and return value, std_dev and note only. |
| excel-xll | sinh_integral_u | the name is SPECIAL.SINH_INTEGRAL_U |
| excel-xll | summary_init | The C call uses caller-owned mutable summary records; XLL cells expose scalar values and real sequences, with no persistent summary record handles. |
| excel-xll | summary_merge | The C call uses caller-owned mutable summary records; XLL cells expose scalar values and real sequences, with no persistent summary record handles. |
| excel-xll | summary_values_get | The C call uses caller-owned mutable summary records; XLL cells expose scalar values and real sequences, with no persistent summary record handles. |
| excel-xll | version | The C call returns a character string with no arguments; XLL numeric shapes take scalar doubles and return numbers or real sequences. |
| excel-xll | voigt_profile_u | the name is SPECIAL.VOIGT_PROFILE_U |
| excel-xll | wright_omega_u | the name is SPECIAL.WRIGHT_OMEGA_U |
| excel-xll | zeta_complex | The C result is a complex pair, which the scalar XLL shape cannot hold; the supported list shapes are real Airy values and zero or order sequences. |
| go | dirichlet_character_info | the name is NewDirichletCharacter with DirichletCharacter.IsPrincipal, IsEven, Order and Conductor |
| go | dirichlet_character_value | the name is DirichletValue |
| go | summary_merge | the name is specialcgo.Statistics.Merge; with summary-only objects it joins their summaries |
| java | summary_merge | the name is BulkStatistics.merge; with summary-only objects it joins their summaries |
| matlab | bessel_ik_nu | The one-value scalar gateway cannot return the I and K pair; use ricemath.special.bessel_i_nu and ricemath.special.bessel_k_nu separately. |
| matlab | bessel_j_zeros | The C export takes an integer order and an output length together, which the existing fill/zero gateway cannot pass; use ricemath.special.bessel_j_zero for individual zeros. |
| matlab | bessel_jy_nu | The one-value scalar gateway cannot return the J and Y pair; use ricemath.special.bessel_j_nu and ricemath.special.bessel_y_nu separately. |
| matlab | dirichlet_character_info | The C export returns four values; the one-value scalar gateway cannot represent this result. |
| matlab | dirichlet_character_value | The C export returns real and imaginary parts; the scalar gateway accepts real arrays and returns one real value per input. |
| matlab | dirichlet_l | The C export returns real and imaginary parts; the scalar gateway accepts real arrays and returns one real value per input. |
| matlab | erf_complex | The C export takes and returns complex values; the scalar gateway accepts real arrays and returns one real value per input. |
| matlab | erfc_complex | The C export takes and returns complex values; the scalar gateway accepts real arrays and returns one real value per input. |
| matlab | erfi_complex | The C export takes and returns complex values; the scalar gateway accepts real arrays and returns one real value per input. |
| matlab | faddeeva_w | The C export takes and returns complex values; the scalar gateway accepts real arrays and returns one real value per input. |
| matlab | function_count | Registry metadata is internal to the MEX bulk-call gateway used by ricemath.special.call_array; it has no separate namespace wrapper. |
| matlab | function_name | Registry metadata is internal to the MEX bulk-call gateway used by ricemath.special.call_array; it has no separate namespace wrapper. |
| matlab | hurwitz_zeta_complex | The C export returns real and imaginary parts; the scalar gateway accepts real arrays and returns one real value per input. |
| matlab | ln_hyp1f1 | The C export returns both a logarithm and a sign; the one-value scalar gateway cannot represent this result. |
| matlab | sin_cos_integral | The one-value scalar gateway cannot return the Si and Ci pair; use ricemath.special.sin_integral and ricemath.special.cos_integral separately. |
| matlab | summary_merge | The C export merges opaque C summary handles, which the package does not expose; ricemath.special.bulk_stats_merge merges the package statistics instead. |
| matlab | zeta_complex | The C export returns real and imaginary parts; the scalar gateway accepts real arrays and returns one real value per input. |
| perl | cos_integral_propagate | the name is cos_integral with a { value, std_dev } input; the returned record includes the gradient |
| perl | cos_integral_u | the name is cos_integral with a { value, std_dev } input; the returned record includes the gradient |
| perl | cosh_integral_propagate | the name is cosh_integral with a { value, std_dev } input; the returned record includes the gradient |
| perl | cosh_integral_u | the name is cosh_integral with a { value, std_dev } input; the returned record includes the gradient |
| perl | expint_ei_propagate | the name is expint_ei with a { value, std_dev } input; the returned record includes the gradient |
| perl | expint_ei_scaled_propagate | the name is expint_ei_scaled with a { value, std_dev } input; the returned record includes the gradient |
| perl | expint_ei_scaled_u | the name is expint_ei_scaled with a { value, std_dev } input; the returned record includes the gradient |
| perl | expint_ei_u | the name is expint_ei with a { value, std_dev } input; the returned record includes the gradient |
| perl | expint_ein_propagate | the name is expint_ein with a { value, std_dev } input; the returned record includes the gradient |
| perl | expint_ein_u | the name is expint_ein with a { value, std_dev } input; the returned record includes the gradient |
| perl | fresnel_c_propagate | the name is fresnel_c with a { value, std_dev } input; the returned record includes the gradient |
| perl | fresnel_c_u | the name is fresnel_c with a { value, std_dev } input; the returned record includes the gradient |
| perl | fresnel_s_propagate | the name is fresnel_s with a { value, std_dev } input; the returned record includes the gradient |
| perl | fresnel_s_u | the name is fresnel_s with a { value, std_dev } input; the returned record includes the gradient |
| perl | lambert_w0_u | the C form takes its measured input record by value and the Perl loader passes such records only through the pointer form of the propagate functions; this function has no propagate symbol in the C library |
| perl | lambert_wm1_u | the C form takes its measured input record by value and the Perl loader passes such records only through the pointer form of the propagate functions; this function has no propagate symbol in the C library |
| perl | log_integral_offset_propagate | the name is log_integral_offset with a { value, std_dev } input; the returned record includes the gradient |
| perl | log_integral_offset_u | the name is log_integral_offset with a { value, std_dev } input; the returned record includes the gradient |
| perl | log_integral_propagate | the name is log_integral with a { value, std_dev } input; the returned record includes the gradient |
| perl | log_integral_u | the name is log_integral with a { value, std_dev } input; the returned record includes the gradient |
| perl | sin_integral_propagate | the name is sin_integral with a { value, std_dev } input; the returned record includes the gradient |
| perl | sin_integral_u | the name is sin_integral with a { value, std_dev } input; the returned record includes the gradient |
| perl | sinh_integral_propagate | the name is sinh_integral with a { value, std_dev } input; the returned record includes the gradient |
| perl | sinh_integral_u | the name is sinh_integral with a { value, std_dev } input; the returned record includes the gradient |
| perl | voigt_profile_u | the C form takes its measured input record by value and the Perl loader passes such records only through the pointer form of the propagate functions; this function has no propagate symbol in the C library |
| perl | wright_omega_u | the C form takes its measured input record by value and the Perl loader passes such records only through the pointer form of the propagate functions; this function has no propagate symbol in the C library |
| r | bessel_ik_nu | the result is two numbers in one buffer, and R has no call that returns two numbers from one buffer |
| r | bessel_j_prime_zero | the call has two whole-number arguments, and R has no call shape for two whole numbers and one result |
| r | bessel_j_zero | the call has two whole-number arguments, and R has no call shape for two whole numbers and one result |
| r | bessel_j_zeros | the call has a whole-number order and a buffer that it fills, and R has no call shape for it |
| r | bessel_jy_nu | the result is two numbers in one buffer, and R has no call that returns two numbers from one buffer |
| r | bessel_y_zero | the call has two whole-number arguments, and R has no call shape for two whole numbers and one result |
| r | dirichlet_character_info | the result is a record of properties written into a whole-number buffer, and an R call has no such output shape |
| r | fresnel | the result is two numbers in one buffer, and R has no call that returns two numbers from one buffer |
| r | function_count | the function lists the names of the C library; R calls a function by its own name in the package, so a table of C names is of no use there |
| r | function_name | the function gives a C name by its index; R calls a function by its own name in the package, so a table of C names is of no use there |
| r | hyp2f1 | the call has four numbers, and R has no call with four numbers |
| r | hyp2f1_regularized | the call has four numbers, and R has no call with four numbers |
| r | ln_hyp1f1 | the result is two numbers in one buffer, and R has no call that returns two numbers from one buffer |
| r | sin_cos_integral | the result is two numbers in one buffer, and R has no call that returns two numbers from one buffer |
| r | summary_merge | the call changes a C record of statistics through a pointer, and an R value cannot hold a C record that the library changes in place |

## Rust measured forms outside the C ABI

`trig_integral_g_u`, `zeta_complex_u`, `hurwitz_zeta_complex_u` and
`dirichlet_l_u` have no C export in this task. The C forms come with their
own task. Packages that call the C or wasm ABI therefore do not expose these
Rust forms. Complex results carry two marginal uncertainties and can be
correlated; a binding needs a return shape that preserves both results.
