# MATLAB and Octave

The `ricemath.special` package calls the C library through one MEX gateway.
See [the language guide](../docs/matlab.md) for installation, signatures, examples,
error handling, and replay tests.

The scalar wrappers take real arrays and return one numerical value per input.
The following C exports have technical exclusions already checked by
[the package coverage test](tests/test_coverage.m):

- `bessel_ik_nu` and `bessel_jy_nu` return pairs. Use the separate I/K and J/Y wrappers.
- `bessel_j_zeros` needs an integer order and an output length together; the fill/zero
  gateway cannot pass that signature. Use `bessel_j_zero` for individual zeros.
- `dirichlet_character_info` returns four values.
- `dirichlet_character_value`, `dirichlet_l`, `erf_complex`, `erfc_complex`,
  `erfi_complex`, `faddeeva_w`, `hurwitz_zeta_complex`, and `zeta_complex` return
  complex values, outside the real scalar gateway's result form.
- `ln_hyp1f1` returns a logarithm and a sign.
- `sin_cos_integral` returns a pair. Use `sin_integral` and `cos_integral` separately.
- `function_count` and `function_name` are registry metadata used internally by
  the bulk-call gateway for `call_array`, without separate namespace wrappers.
- `summary_merge` needs opaque C summary handles, which the package does not expose.
  Use `bulk_stats_merge` to merge the package statistics.

Each exclusion has a row in [the shared coverage table](../docs/language-coverage.md).
These are limits of this package's gateway, not limits of MATLAB's numerical types.
The regression in [test_language_gaps.m](tests/test_language_gaps.m) checks every row
and verifies that these 17 names are absent from the generated MATLAB gap list.
