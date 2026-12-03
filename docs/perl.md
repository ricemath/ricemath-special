# Perl (`perl/`, `Math::RiceMath::Special`)

## Status

Parts 1 to 5 are done: the module, errors, fixture replay, and this document with a checked example.
The dist is not on CPAN and is not published. It builds with `make dist` only.

## Why this route

The module uses FFI::Platypus over the Rust C library. It has no numerical code of its own, so every
result has the same bits as the Rust core. Users need a built shared library but no C compiler when
that library is supplied.

## Setup

Build the shared library from the repository root, then run Perl with the module path:

```sh
cargo build --release -p ricemath-special-capi
perl -Iperl/lib perl/examples/example.pl
```

The module needs Perl 5.20 and FFI::Platypus 2.00. By default it loads the library from `target/release/`.
To choose another file, set `RICEMATH_SPECIAL_LIB` before loading the module.

## API

Import the names you need: `use Math::RiceMath::Special qw(erf gamma);`. Each function takes plain
numbers and returns one number. Every function has an `f64` form (the name) and an `f32` form
(the name with the suffix `_f32`). A call with a wrong argument count throws `InvalidInput`.

| Function | f32 form | Arguments |
| --- | --- | --- |
| `erf` | `erf_f32` | `x` |
| `erfc` | `erfc_f32` | `x` |
| `erfcx` | `erfcx_f32` | `x` |
| `dawson` | `dawson_f32` | `x` |
| `erfi` | `erfi_f32` | `x` |
| `ln_erfc` | `ln_erfc_f32` | `x` |
| `normal_cdf` | `normal_cdf_f32` | `x` |
| `ln_normal_cdf` | `ln_normal_cdf_f32` | `x` |
| `erf_inv` | `erf_inv_f32` | `p` |
| `erfc_inv` | `erfc_inv_f32` | `q` |
| `normal_quantile` | `normal_quantile_f32` | `p` |
| `normal_quantile_upper` | `normal_quantile_upper_f32` | `q` |
| `ln_normal_quantile` | `ln_normal_quantile_f32` | `ln_p` |
| `gamma` | `gamma_f32` | `x` |
| `ln_gamma` | `ln_gamma_f32` | `x` |
| `gamma_sign` | `gamma_sign_f32` | `x` |
| `beta` | `beta_f32` | `a`, `b` |
| `ln_beta` | `ln_beta_f32` | `a`, `b` |
| `gamma_ratio` | `gamma_ratio_f32` | `a`, `b` |
| `pochhammer` | `pochhammer_f32` | `x`, `n` |
| `binomial` | `binomial_f32` | `n`, `k` |
| `ln_binomial` | `ln_binomial_f32` | `n`, `k` |
| `ln_pochhammer` | `ln_pochhammer_f32` | `x`, `n` |
| `beta_inc` | `beta_inc_f32` | `a`, `b`, `x` |
| `beta_inc_c` | `beta_inc_c_f32` | `a`, `b`, `x` |
| `student_t_cdf` | `student_t_cdf_f32` | `df`, `t` |
| `f_cdf` | `f_cdf_f32` | `d1`, `d2`, `x` |
| `f_sf` | `f_sf_f32` | `d1`, `d2`, `x` |
| `binomial_cdf` | `binomial_cdf_f32` | `k`, `n`, `p` |
| `beta_inc_inv` | `beta_inc_inv_f32` | `a`, `b`, `p` |
| `expint_en` | `expint_en_f32` | `n` (unsigned integer), `x` |
| `expint_e1` | `expint_e1_f32` | `x` |
| `gamma_p` | `gamma_p_f32` | `a`, `x` |
| `gamma_q` | `gamma_q_f32` | `a`, `x` |
| `gamma_p_inv` | `gamma_p_inv_f32` | `a`, `p` |
| `gamma_q_inv` | `gamma_q_inv_f32` | `a`, `q` |
| `digamma` | `digamma_f32` | `x` |
| `trigamma` | `trigamma_f32` | `x` |
| `polygamma` | `polygamma_f32` | `n` (unsigned integer), `x` |
| `hurwitz_zeta` | `hurwitz_zeta_f32` | `s`, `q` |
| `zeta` | `zeta_f32` | `s` |
| `zetac` | `zetac_f32` | `s` |
| `dilog` | `dilog_f32` | `x` |
| `dirichlet_eta` | `dirichlet_eta_f32` | `s` |

The domain of each function is in [c-api.md](c-api.md).

## Errors

A failed call throws an object of a subclass of `Math::RiceMath::Special::Error`: `InvalidInput` for a
nonfinite or out-of-domain input, `NoValue` for a pole or overflow, `NoConvergence` for an iteration
limit, and `NullPointer`, `Panic` or `UnknownError` for a failure at the C boundary. `LibraryNotFound`
is thrown when the shared library cannot be loaded. Test the class with `->isa`. The object has the
methods `status`, `kind`, `kind_name`, `field`, `reason`, `position` and the numeric fields that C
marked present. In string context it gives the message.

## Lint and tests

The gate runs these steps on `perl/`: `perl -c` on every file, `podchecker` on every module,
`perlcritic` at severity 3 with `perl/.perlcriticrc`, `perltidy` with `perl/.perltidyrc` (no change
allowed), and `prove -r perl/t`. A lint exception needs a named policy and a reason:

```perl
## no critic (Policy::Name) -- reason
```

`perl/t/20-docs.t` runs the example and compares its output with this document.
`perl/t/21-dist.t` builds the dist in a temporary copy with `perl Makefile.PL`, `make distcheck` and
`make dist`.

## Example

```perl
#!/usr/bin/perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::Special qw(erf gamma beta_inc student_t_cdf zeta erf_inv);

# Five typical calls of different functions, with fixed output.
printf "erf(0.5) = %.10f\n",            erf(0.5);
printf "gamma(5) = %.10f\n",            gamma(5);
printf "beta_inc(2, 3, 0.4) = %.10f\n", beta_inc( 2, 3, 0.4 );
printf "student_t_cdf(1, 1) = %.10f\n", student_t_cdf( 1, 1 );
printf "zeta(2) = %.10f\n",             zeta(2);

# An input outside the domain throws an object that tells the reason.
my $ok  = eval { erf_inv(2); 1 };
my $err = $@;
if ( !$ok && ref $err && $err->isa('Math::RiceMath::Special::Error::InvalidInput') ) {
    say 'caught: ',    ref $err;
    say 'kind_name: ', $err->kind_name;
}
```

<!-- expected output of perl/examples/example.pl -->

```text
erf(0.5) = 0.5204998778
gamma(5) = 24.0000000000
beta_inc(2, 3, 0.4) = 0.5248000000
student_t_cdf(1, 1) = 0.7500000000
zeta(2) = 1.6449340668
caught: Math::RiceMath::Special::Error::InvalidInput
kind_name: invalid_input
```
