# WebAssembly module and JavaScript wrapper

The `wasm/` crate exposes all 21 core functions through a numbered C ABI in f64 and f32, without imports or host callbacks.
Each module instance serves one thread, allocates its argument and result lists, and traps on a Rust panic.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports for all 21 functions | done |
| 2 | JavaScript wrapper wasm/js/ with types | planned |
| 3 | Gate step: build, types check, fixture replay under Node with equal bits | planned |
| 4 | Document, Node example, README | planned |

## Module ABI

All addresses are u32 byte offsets in the exported linear memory; strings are UTF-8 with a zero terminator.

| Export | Arguments | Return |
|---|---|---|
| `rm_special_wasm_args` | count: u32 | Address of count zeroed f64 arguments |
| `rm_special_wasm_call` | function: u32 | i32 status; f64 calculation |
| `rm_special_wasm_call_f32` | function: u32 | i32 status; arguments rounded to f32, result widened to f64 |
| `rm_special_wasm_result_ptr` | none | Address of f64 results |
| `rm_special_wasm_result_len` | none | u32 count: one on success, zero on error |
| `rm_special_wasm_detail_ptr` | none | Address of the last call's error detail |
| `rm_special_wasm_function_count` | none | 21 |
| `rm_special_wasm_function_name` | function: u32 | Address of name; zero for an unknown number |
| `rm_special_wasm_kind_name` | code: i32 | Address of error kind name |
| `rm_special_wasm_version` | none | Address of core version string |

Call `args(count)`, write the arguments as f64 at its address, then call `call(function)` or `call_f32(function)`.
On status zero, read `result_len()` f64 values at `result_ptr()`; otherwise read `detail_ptr()`.
Argument storage remains valid until the next `args`; results and detail describe the last call.
Memory growth can invalidate host memory views: refresh views after allocating or calling.

Status is zero on success; core failures use `kind + 256 * (position + 1)`, with zero-based argument positions.
Without a named argument the status is just the kind. Code 100 (`bad_call`) means an unknown function number or wrong argument count.
Other kind names are those of the [C ABI](c-api.md#codes).

The detail is 208 bytes: `code` (i32) at 0, `set` (u32) at 4, `expected`, `found`, `index` (u64) at 8, 16, 24,
`expected_value`, `found_value` (f64) at 32, 40, `field` at 48 (32 bytes), and `reason` at 80 (128 bytes).
Both text fields are zero-terminated; `set` and all numeric fields except `code` are zero. Success zeros the entire detail.
A bad call has an empty field and its explanation in reason; core errors preserve the core field and reason.

| Number | Function | Arguments |
|---|---|---|
| 0 | beta | a, b |
| 1 | beta_inc | a, b, x |
| 2 | beta_inc_inv | a, b, p |
| 3 | dawson | x |
| 4 | digamma | x |
| 5 | erf | x |
| 6 | erf_inv | p |
| 7 | erfc | x |
| 8 | erfc_inv | q |
| 9 | erfcx | x |
| 10 | gamma | x |
| 11 | gamma_p | a, x |
| 12 | gamma_p_inv | a, p |
| 13 | gamma_q | a, x |
| 14 | gamma_q_inv | a, q |
| 15 | gamma_ratio | a, b |
| 16 | gamma_sign | x |
| 17 | ln_beta | a, b |
| 18 | ln_gamma | x |
| 19 | pochhammer | x, n |
| 20 | trigamma | x |
