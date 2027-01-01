## COBOL: characters, function lookup and summaries

COBOL calls `dirichlet_character_value` and `dirichlet_character_info`
with `CALL "rm_special_dirichlet_character_value"` and
`CALL "rm_special_dirichlet_character_info"`. Results are two `COMP-2`
fields for the complex value, or four unsigned 32-bit fields for principal,
even, order and conductor. Inputs go by value; results and `RM-DETAIL`
go by reference.

The direct calls `function_count`, `function_id`, `function_name` and
`function_arity` inspect the bulk function table. `call_batch` evaluates
columns through tables of pointers. `summary_init`, `summary_values_get`,
`summary_merge` and `bulk_stats_merge` initialize, inspect and combine
statistics. Each uses the C name with the prefix `rm_special_` in `CALL`.
`RMSUMMARY`, `RMVALUES` and `RMBULK` declare the records; the bulk record
uses the 64-bit C ABI. The [COBOL page](../../cobol/README.md#character-information-function-lookup-and-bulk-summaries)
gives the full CALL forms, field types, pointer rules and errors.

The COBOL replay test uses the generated character and normal-distribution
reference tables, checks every registry name, and compares merged summaries
with a whole-input summary. Statistics are calculated by the C library.
