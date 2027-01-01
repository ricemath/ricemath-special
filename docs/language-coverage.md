# Language coverage

Each language folder of this library offers the functions of the C header. A function that a
language does not have, and that cannot be there, has a row in the table below with the technical
reason. A function that is not written yet is in `tools/language_gaps/LANGUAGE.txt` (one file for each language), and the list only
becomes shorter.

| language | function | reason |
| --- | --- | --- |
| perl | cos_integral_propagate | the name is cos_integral with a { value, std_dev } input; the returned record includes the gradient |
| perl | cos_integral_u | the name is cos_integral with a { value, std_dev } input; the returned record includes the gradient |
| perl | cosh_integral_propagate | the name is cosh_integral with a { value, std_dev } input; the returned record includes the gradient |
| perl | cosh_integral_u | the name is cosh_integral with a { value, std_dev } input; the returned record includes the gradient |
| perl | expint_ei_propagate | the name is expint_ei with a { value, std_dev } input; the returned record includes the gradient |
| perl | expint_ei_u | the name is expint_ei with a { value, std_dev } input; the returned record includes the gradient |
| perl | expint_ei_scaled_propagate | the name is expint_ei_scaled with a { value, std_dev } input; the returned record includes the gradient |
| perl | expint_ei_scaled_u | the name is expint_ei_scaled with a { value, std_dev } input; the returned record includes the gradient |
| perl | expint_ein_propagate | the name is expint_ein with a { value, std_dev } input; the returned record includes the gradient |
| perl | expint_ein_u | the name is expint_ein with a { value, std_dev } input; the returned record includes the gradient |
| excel | bulk_stats_merge | The C API requires caller-owned mutable statistics structs with pointer fields and opaque accumulator state. Office.js worksheet cells carry only values, not persistent mutable records or wasm-memory handles, so these structs cannot be passed between worksheet calls. |
| excel | call_batch_stats | The C API requires caller-owned mutable statistics structs with pointer fields and opaque accumulator state. Office.js worksheet cells carry only values, not persistent mutable records or wasm-memory handles, so these structs cannot be passed between worksheet calls. |
