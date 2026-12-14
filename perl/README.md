# Math::RiceMath::Special

Calculate real gamma, beta, error, probability, zeta, and related functions.
Each function has a double form and a float form with the `_f32` suffix.
The module uses FFI::Platypus 2.00 or later and Perl 5.20 or later.

Get the C library archive for your system from
[GitHub Releases](https://github.com/ricemath/ricemath-special/releases).
Extract the archive. Set `RICEMATH_SPECIAL_LIB` to the full shared library path.
Use `.so` on Linux, `.dylib` on macOS, or `.dll` on Windows.

Install the Perl distribution when it is available on CPAN:

```sh
cpanm Math::RiceMath::Special
```

For example, on Linux:

```sh
export RICEMATH_SPECIAL_LIB=/absolute/path/libricemath_special_capi.so
perl -MMath::RiceMath::Special=erf,gamma -E 'say erf(0); say gamma(1)'
```

The example prints `0` and `1`.
The loader also checks optional Alien::RiceMath, installed share directories,
optional FFI::CheckLib, system paths, and a repository release build.
A missing explicit override raises `LibraryNotFound`.

See the [Perl guide](https://github.com/ricemath/ricemath-special/blob/HEAD/docs/perl.md).
This distribution is licensed under MIT OR Apache-2.0. See `LICENSE`.
