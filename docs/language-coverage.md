# Language coverage

Each language folder of this library offers the functions of the C header. A function that a
language does not have, and that cannot be there, has a row in the table below with the technical
reason. A function that is not written yet is in `tools/language_gaps/LANGUAGE.txt` (one file for each language), and the list only
becomes shorter.

| language | function | reason |
| --- | --- | --- |
| csharp | summary_merge | the name is BulkStatistics.Merge; with summary-only objects it joins their summaries |
| excel | bulk_stats_merge | The C API requires caller-owned mutable statistics structs with pointer fields and opaque accumulator state. Office.js worksheet cells carry only values, not persistent mutable records or wasm-memory handles, so these structs cannot be passed between worksheet calls. |
| excel | call_batch_stats | The C API requires caller-owned mutable statistics structs with pointer fields and opaque accumulator state. Office.js worksheet cells carry only values, not persistent mutable records or wasm-memory handles, so these structs cannot be passed between worksheet calls. |
| go | dirichlet_character_info | the name is NewDirichletCharacter with DirichletCharacter.IsPrincipal, IsEven, Order and Conductor |
| go | dirichlet_character_value | the name is DirichletValue |
| go | summary_merge | the name is specialcgo.Statistics.Merge; with summary-only objects it joins their summaries |
| java | summary_merge | the name is BulkStatistics.merge; with summary-only objects it joins their summaries |
