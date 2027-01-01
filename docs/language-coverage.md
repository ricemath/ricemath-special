# Language coverage

Each language folder of this library offers the functions of the C header. A function that a
language does not have, and that cannot be there, has a row in the table below with the technical
reason. A function that is not written yet is in `tools/language_gaps/LANGUAGE.txt` (one file for each language), and the list only
becomes shorter.

| language | function | reason |
| --- | --- | --- |
| excel | bulk_stats_merge | The C API requires caller-owned mutable statistics structs with pointer fields and opaque accumulator state. Office.js worksheet cells carry only values, not persistent mutable records or wasm-memory handles, so these structs cannot be passed between worksheet calls. |
| excel | call_batch_stats | The C API requires caller-owned mutable statistics structs with pointer fields and opaque accumulator state. Office.js worksheet cells carry only values, not persistent mutable records or wasm-memory handles, so these structs cannot be passed between worksheet calls. |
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
