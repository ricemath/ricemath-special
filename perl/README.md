# Math::RiceMath::Special

Calculate real gamma, beta, error, probability, zeta, and related functions. Requires FFI::Platypus 2.00 and Perl 5.20 or later.
Get the C library archive for your system from [GitHub Releases](https://github.com/ricemath/ricemath-special/releases).
Extract the archive. Set `RICEMATH_SPECIAL_LIB` to the full shared library path (`.so`, `.dylib`, or `.dll`).
Install the Perl distribution from CPAN (version 0.1.2 and later):

```sh
cpanm Math::RiceMath::Special
export RICEMATH_SPECIAL_LIB=/absolute/path/libricemath_special_capi.so
perl -MMath::RiceMath::Special=erf,gamma -E 'say erf(0); say gamma(1)'
```

See the [Perl guide](https://github.com/ricemath/ricemath-special/blob/HEAD/docs/perl.md). This distribution is licensed under MIT OR Apache-2.0. See `LICENSE`.

Not in this language yet: the Bessel functions of real order (`bessel_j_nu`, `bessel_y_nu`, `bessel_i_nu`, `bessel_k_nu`, `bessel_i_nu_scaled`, `bessel_k_nu_scaled`, `bessel_jy_nu`, `bessel_ik_nu`) and the Bessel zeros (`bessel_j_zero`, `bessel_y_zero`, `bessel_j_prime_zero`, `bessel_j_zeros`). The C library, C# and Java have them. This language has no wrapper for them yet, because the pair results and the two-integer calls need their own code and tests here. See docs/pages/functions.md.
