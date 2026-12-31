# Language coverage

Each language folder of this library offers the functions of the C header. A function that a
language does not have, and that cannot be there, has a row in the table below with the technical
reason. A function that is not written yet is in `tools/language_gaps/LANGUAGE.txt` (one file for each language), and the list only
becomes shorter.

| language | function | reason |
| --- | --- | --- |
| excel | bose_einstein | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `bose_einstein`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
| excel | bose_einstein_propagate | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `bose_einstein_propagate`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
| excel | bose_einstein_u | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `bose_einstein_u`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
| excel | bulk_stats_merge | This merges caller-owned C statistics structs containing pointers and opaque accumulator state. Worksheet values cannot preserve or pass native C addresses; the wasm statistics handles are JavaScript objects, not worksheet values. |
| excel | call_batch | This uses native C bulk registry IDs and caller-owned pointer arrays. Office.js cannot pass native C addresses; the wasm column interface uses its separate registry and memory layout. |
| excel | call_batch_stats | This uses native C bulk registry IDs and caller-owned pointer arrays plus mutable statistics structs. Office.js cannot pass native C addresses; the wasm column interface uses its separate registry and memory layout. |
| excel | erf_complex | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `erf_complex`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
| excel | erfc_complex | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `erfc_complex`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
| excel | erfi_complex | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `erfi_complex`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
| excel | faddeeva_w | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `faddeeva_w`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
| excel | fermi_dirac | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `fermi_dirac`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
| excel | fermi_dirac_half | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `fermi_dirac_half`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
| excel | fermi_dirac_minus_half | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `fermi_dirac_minus_half`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
| excel | fermi_dirac_propagate | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `fermi_dirac_propagate`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
| excel | fermi_dirac_three_halves | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `fermi_dirac_three_halves`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
| excel | fermi_dirac_u | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `fermi_dirac_u`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
| excel | function_arity | This queries the native C bulk registry (47 entries). Office.js can access only the wasm registry (105 entries with different IDs); that registry cannot supply the C registry metadata. |
| excel | function_count | This queries the native C bulk registry (47 entries). Office.js can access only the wasm registry (105 entries with different IDs); that registry cannot supply the C registry metadata. |
| excel | function_id | This queries the native C bulk registry (47 entries). Office.js can access only the wasm registry (105 entries with different IDs); that registry cannot supply the C registry metadata. |
| excel | function_name | This queries the native C bulk registry (47 entries). Office.js can access only the wasm registry (105 entries with different IDs); that registry cannot supply the C registry metadata. |
| excel | hyp1f1 | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `hyp1f1`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
| excel | hyp1f1_regularized | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `hyp1f1_regularized`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
| excel | hyp1f1_u | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `hyp1f1_u`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
| excel | hyp2f1 | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `hyp2f1`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
| excel | hyp2f1_regularized | The Office.js runtime loads the wasm ABI, whose numbered dispatcher has no entry for `hyp2f1_regularized`. The browser cannot call the native C ABI; exposing this operation requires a Rust wasm dispatch change, excluded from this task. |
