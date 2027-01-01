# Language coverage

Each language folder of this library offers the functions of the C header. A function that a
language does not have, and that cannot be there, has a row in the table below with the technical
reason. A function that is not written yet is in `tools/language_gaps/LANGUAGE.txt` (one file for each language), and the list only
becomes shorter.

| language | function | reason |
| --- | --- | --- |
| excel | bulk_stats_merge | The C API requires caller-owned mutable statistics structs with pointer fields and opaque accumulator state. Office.js worksheet cells carry only values, not persistent mutable records or wasm-memory handles, so these structs cannot be passed between worksheet calls. |
| excel | call_batch_stats | The C API requires caller-owned mutable statistics structs with pointer fields and opaque accumulator state. Office.js worksheet cells carry only values, not persistent mutable records or wasm-memory handles, so these structs cannot be passed between worksheet calls. |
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
