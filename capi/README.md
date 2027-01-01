# C library

See [the C API page](../docs/c-api.md) for builds, errors and the complete API.

## Number types

Use the plain name for `double`, the `_f32` ending for `float`, `_i64` for
`int64_t`, and `_ratio` for `rm_ratio { int64_t num; int64_t den; }` inputs.
An `int32_t` fits in `_i64` without loss. C silently converts `int64_t` to
`double`, even above 2^53, so `_i64` checks that conversion before the calculation.
An integer that double cannot hold exactly gives an input error. A ratio is
reduced first, accepts either denominator sign, and is rounded once to double;
a denominator of zero gives an input error. An integer written as a ratio gets
the same check. The indexed ratio results are currently rounded doubles, with
the same output layout as the plain function; no indexed C result is an exact ratio.
A result outside the range of float gives an error in the `_f32` form.

The ratio form of `gamma` is `rm_special_gamma_as_ratio`; the existing
`rm_special_gamma_ratio(a, b)` still computes Gamma(a)/Gamma(b).

For example, each call below returns status 0 and writes 24 to its output:

```c
float single;
double integer, ratio;
rm_special_gamma_f32(5.0f, &single, NULL);               /* single = 24 */
rm_special_gamma_i64(INT64_C(5), &integer, NULL);         /* integer = 24 */
rm_special_gamma_as_ratio((rm_ratio){5, 1}, &ratio, NULL); /* ratio = 24 */
```

The following forms are absent from the current binding. These reasons also
appear in [the generated exception list](../docs/c-number-form-exceptions.md).

| Function | Reason |
| --- | --- |
| `airy_ai_zeros` | ratio and i64: no real number |
| `airy_aip_zeros` | ratio and i64: no real number |
| `airy_bi_zeros` | ratio and i64: no real number |
| `airy_bip_zeros` | ratio and i64: no real number |
| `bessel_j_fill` | ratio and i64: uncertain: to do; ratio and integer: the tool test code for a native f32 function with an output slice does not compile |
| `bessel_y_fill` | ratio and i64: uncertain: to do; ratio and integer: the tool test code for a native f32 function with an output slice does not compile |
| `bessel_i_fill` | ratio and i64: uncertain: to do; ratio and integer: the tool test code for a native f32 function with an output slice does not compile |
| `bessel_ie_fill` | ratio and i64: uncertain: to do; ratio and integer: the tool test code for a native f32 function with an output slice does not compile |
| `bessel_k_fill` | ratio and i64: uncertain: to do; ratio and integer: the tool test code for a native f32 function with an output slice does not compile |
| `bessel_ke_fill` | ratio and i64: uncertain: to do; ratio and integer: the tool test code for a native f32 function with an output slice does not compile |
| `bessel_j_zero` | ratio and i64: no real parameter |
| `bessel_y_zero` | ratio and i64: no real parameter |
| `bessel_j_prime_zero` | ratio and i64: no real parameter |
| `bessel_j_zeros` | ratio and i64: no real number |
| `status_code` | the present C binding has no plain export |
| `function_info` | the present C binding has no plain export |
| `function_id` | ratio and i64: no real number |
| `call_batch` | ratio and i64: slices of values, no single real number; the f32 form is call_batch_f32 and call_batch_stats_f32; ratio and integer: slices have no exact number |
| `call_batch_stats` | ratio and i64: slices of values, no single real number; the f32 form is call_batch_f32 and call_batch_stats_f32; ratio and integer: slices have no exact number |
| `logsumexp` | ratio and i64: converting input lists or structures requires storage that this binding does not allocate |
| `logsumexp_weighted` | ratio and i64: converting input lists or structures requires storage that this binding does not allocate |
| `gram_point` | ratio and i64: no real parameter |
| `zeta_zero` | ratio and i64: no real parameter |
| `stieltjes_gamma` | ratio and i64: no real parameter |
| `dirichlet_l` | ratio and i64: generated form cannot name the DirichletCharacter parameter; uncertain: to do |
