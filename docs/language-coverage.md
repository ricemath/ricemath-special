# Language coverage

Each language folder of this library offers the functions of the C header. A function that a
language does not have, and that cannot be there, has a row in the table below with the technical
reason. A function that is not written yet is in `tools/language_gaps/LANGUAGE.txt` (one file for each language), and the list only
becomes shorter.

| language | function | reason |
| --- | --- | --- |
| excel | bulk_stats_merge | The C API requires caller-owned mutable statistics structs with pointer fields and opaque accumulator state. Office.js worksheet cells carry only values, not persistent mutable records or wasm-memory handles, so these structs cannot be passed between worksheet calls. |
| excel | call_batch_stats | The C API requires caller-owned mutable statistics structs with pointer fields and opaque accumulator state. Office.js worksheet cells carry only values, not persistent mutable records or wasm-memory handles, so these structs cannot be passed between worksheet calls. |
| excel | summary_init | The C API operates on caller-owned opaque mutable summary accumulator state, initialized and updated in wasm memory. Office.js worksheet cells cannot retain this state or persistent wasm-memory handles between calls. |
| excel | summary_merge | The C API operates on caller-owned opaque mutable summary accumulator state, initialized and updated in wasm memory. Office.js worksheet cells cannot retain this state or persistent wasm-memory handles between calls. |
| excel | summary_values_get | The C API operates on caller-owned opaque mutable summary accumulator state, initialized and updated in wasm memory. Office.js worksheet cells cannot retain this state or persistent wasm-memory handles between calls. |
