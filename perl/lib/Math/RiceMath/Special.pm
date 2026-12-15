package Math::RiceMath::Special;
## no critic (ErrorHandling::RequireCarping) -- Preserve structured C exception objects.
use 5.020;
use strict;
use warnings;
use Exporter       qw(import);
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::Special::FFI;
our $VERSION = 'v0.1.1';
our @EXPORT_OK;

# Discovery is separate from loading so it needs no installed native library.
sub _library_names {
    my ($platform) = @_;
    return qw(ricemath_special_capi.dll libricemath_special_capi.dll)
        if $platform eq 'MSWin32';
    return ('libricemath_special_capi.dylib') if $platform eq 'darwin';
    return ('libricemath_special_capi.so');
}

sub _first_file {
    my @paths = @_;
    for my $path (@paths) {
        return $path if defined $path && -f $path;
    }
    return;
}

sub _in_directories {
    my ( $names, @directories ) = @_;
    for my $directory (@directories) {
        next if !defined $directory || ref $directory || $directory eq q{};
        my $path = _first_file( map { File::Spec->catfile( $directory, $_ ) } @{$names} );
        return $path if defined $path;
    }
    return;
}

## no critic (Subroutines::ProhibitUnusedPrivateSubroutines) -- The FFI loader calls this internal discovery entry point.
sub _library_path {
    my ( $platform, $root, $standard ) = @_;
    $platform //= $^O;
    $standard //= [qw(/usr/local/lib /usr/lib /opt/homebrew/lib)];
    $root     //= File::Spec->rel2abs( File::Spec->catdir( dirname(__FILE__), qw(.. .. .. ..) ) );
    my @names    = _library_names($platform);
    my $override = $ENV{RICEMATH_SPECIAL_LIB};
    if ( defined $override && $override ne q{} ) {
        return $override if -f $override;
        _library_missing( $override, @names );
    }

    my @alien = eval { require Alien::RiceMath; Alien::RiceMath->dynamic_libs; };
    my $path  = _first_file(@alien);
    return $path if defined $path;

    $path = _in_directories( \@names,
        map { File::Spec->catdir( $_, qw(auto share dist Math-RiceMath-Special) ) }
        grep { !ref $_ } @INC );
    return $path if defined $path;

    my @checked = eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => 'ricemath_special_capi' );
    };
    $path = _first_file(@checked);
    return $path if defined $path;

    my @variables   = $platform eq 'MSWin32' ? ('PATH') : qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH);
    my $separator   = $platform eq 'MSWin32' ? qr/;/xms : qr/:/xms;
    my @directories = map { split $separator, $ENV{$_} // q{} } @variables;
    $path = _in_directories( \@names, @directories, @{$standard},
        File::Spec->catdir( $root, qw(target release) ) );
    return $path if defined $path;
    _library_missing( '(unset)', @names );
    return;
}

sub _library_missing {
    my ( $override, @names ) = @_;
    Math::RiceMath::Special::Error::LibraryNotFound->throw(
              message => "C library not found: RICEMATH_SPECIAL_LIB=$override; tried "
            . join( ', ', @names )
            . '; get prebuilt archives at https://github.com/ricemath/ricemath-special/releases' );
    return;
}

my @functions = (
    [ 'erf',                   'rm_special_erf',                   [qw(x)] ],
    [ 'erfc',                  'rm_special_erfc',                  [qw(x)] ],
    [ 'erfcx',                 'rm_special_erfcx',                 [qw(x)] ],
    [ 'dawson',                'rm_special_dawson',                [qw(x)] ],
    [ 'erfi',                  'rm_special_erfi',                  [qw(x)] ],
    [ 'ln_erfc',               'rm_special_ln_erfc',               [qw(x)] ],
    [ 'normal_cdf',            'rm_special_normal_cdf',            [qw(x)] ],
    [ 'ln_normal_cdf',         'rm_special_ln_normal_cdf',         [qw(x)] ],
    [ 'erf_inv',               'rm_special_erf_inv',               [qw(p)] ],
    [ 'erfc_inv',              'rm_special_erfc_inv',              [qw(q)] ],
    [ 'normal_quantile',       'rm_special_normal_quantile',       [qw(p)] ],
    [ 'normal_quantile_upper', 'rm_special_normal_quantile_upper', [qw(q)] ],
    [ 'ln_normal_quantile',    'rm_special_ln_normal_quantile',    [qw(ln_p)] ],
    [ 'gamma',                 'rm_special_gamma',                 [qw(x)] ],
    [ 'ln_gamma',              'rm_special_ln_gamma',              [qw(x)] ],
    [ 'gamma_sign',            'rm_special_gamma_sign',            [qw(x)] ],
    [ 'beta',                  'rm_special_beta',                  [qw(a b)] ],
    [ 'ln_beta',               'rm_special_ln_beta',               [qw(a b)] ],
    [ 'gamma_ratio',           'rm_special_gamma_ratio',           [qw(a b)] ],
    [ 'pochhammer',            'rm_special_pochhammer',            [qw(x n)] ],
    [ 'binomial',              'rm_special_binomial',              [qw(n k)] ],
    [ 'ln_binomial',           'rm_special_ln_binomial',           [qw(n k)] ],
    [ 'ln_pochhammer',         'rm_special_ln_pochhammer',         [qw(x n)] ],
    [ 'beta_inc',              'rm_special_beta_inc',              [qw(a b x)] ],
    [ 'beta_inc_c',            'rm_special_beta_inc_c',            [qw(a b x)] ],
    [ 'student_t_cdf',         'rm_special_student_t_cdf',         [qw(df t)] ],
    [ 'f_cdf',                 'rm_special_f_cdf',                 [qw(d1 d2 x)] ],
    [ 'f_sf',                  'rm_special_f_sf',                  [qw(d1 d2 x)] ],
    [ 'binomial_cdf',          'rm_special_binomial_cdf',          [qw(k n p)] ],
    [ 'beta_inc_inv',          'rm_special_beta_inc_inv',          [qw(a b p)] ],
    [ 'expint_en',             'rm_special_expint_en',             [qw(n x)], [ 'uint32', undef ] ],
    [ 'expint_e1',             'rm_special_expint_e1',             [qw(x)] ],
    [ 'gamma_p',               'rm_special_gamma_p',               [qw(a x)] ],
    [ 'gamma_q',               'rm_special_gamma_q',               [qw(a x)] ],
    [ 'gamma_p_inv',           'rm_special_gamma_p_inv',           [qw(a p)] ],
    [ 'gamma_q_inv',           'rm_special_gamma_q_inv',           [qw(a q)] ],
    [ 'digamma',               'rm_special_digamma',               [qw(x)] ],
    [ 'trigamma',              'rm_special_trigamma',              [qw(x)] ],
    [ 'polygamma',             'rm_special_polygamma',             [qw(n x)], [ 'uint32', undef ] ],
    [ 'hurwitz_zeta',          'rm_special_hurwitz_zeta',          [qw(s q)] ],
    [ 'zeta',                  'rm_special_zeta',                  [qw(s)] ],
    [ 'zetac',                 'rm_special_zetac',                 [qw(s)] ],
    [ 'dilog',                 'rm_special_dilog',                 [qw(x)] ],
    [ 'dirichlet_eta',         'rm_special_dirichlet_eta',         [qw(s)] ],
);

for my $row (@functions) {
    my ( $name, $symbol, $arguments, $types ) = @{$row};
    for my $precision ( [ q{}, 'double' ], [ '_f32', 'float' ] ) {
        my ( $suffix, $type ) = @{$precision};
        my $function;
        my $public = $name . $suffix;
        push @EXPORT_OK, $public;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-driven public symbols.
        *{$public} = sub {
            if ( @_ != @{$arguments} ) {
                Math::RiceMath::Special::Error::InvalidInput->throw(
                    message => "$public requires " . scalar @{$arguments} . ' arguments' );
            }
            $function //= Math::RiceMath::Special::FFI::instance()->function(
                $symbol . $suffix,
                [   ( map { $_ // $type } @{ $types // [ ($type) x @{$arguments} ] } ), "$type*",
                    'detail'
                ],
                'sint32'
            );
            my $detail = Math::RiceMath::Special::FFI::Detail->new;
            my $out    = 0;
            my $status = $function->call( @_, \$out, $detail );
            die Math::RiceMath::Special::Error->from_detail($detail) if $status;
            return $out;
        };
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Special - Real special functions for science and statistics

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Special qw(gamma erf beta);
    printf "gamma(4.5) = %.10g\n", gamma(4.5);
    printf "erf(0.5) = %.10g\n", erf(0.5);
    printf "beta(2, 3) = %.10g\n", beta(2, 3);

=head1 DESCRIPTION

This module calculates real special functions for science and statistics.
It includes gamma and beta functions, error functions, probability tails,
inverse functions, exponential integrals, zeta functions, and the dilogarithm.
It calls the verified Rust core through the C shared library
C<ricemath-special-capi> with L<FFI::Platypus>.
It has no numerical code of its own. Each call owns its error details.

=head1 INSTALLATION

Use Perl 5.20 or later and FFI::Platypus 2.00 or later.
Get a prebuilt C shared library from
L<https://github.com/ricemath/ricemath-special/releases>.
Install the library in a system library path.
Or set C<RICEMATH_SPECIAL_LIB> to its full file path before the first call.
Then install the Perl module:

    cpanm Math::RiceMath::Special

Discovery checks the override first, then optional Alien::RiceMath,
C<auto/share/dist/Math-RiceMath-Special> directories in C<@INC>, optional
FFI::CheckLib, system library paths, and C<target/release> in a checkout.
Linux uses C<.so>, macOS uses C<.dylib>, and Windows uses C<.dll>.
An empty override permits discovery. A missing explicit override throws
C<Math::RiceMath::Special::Error::LibraryNotFound>.
No C compiler is needed when the shared library is supplied.

=head1 EXPORTS

Nothing is exported by default. C<@EXPORT_OK> lists the optional exports.
Import the function names that you need:

    use Math::RiceMath::Special qw(gamma erf_f32);

=head1 FUNCTIONS

Each call returns one Perl numeric scalar. The base names use double precision.
The C<_f32> names calculate in single precision and return that value as a Perl scalar.
All inputs and results have no unit. All logarithms are natural logarithms.
All calls throw C<Math::RiceMath::Special::Error::InvalidInput> for the wrong
argument count. The error names below are subclasses of
L<Math::RiceMath::Special::Error>. See L</ERRORS> for library and C boundary failures.

=head2 beta

Gives the beta function. It tells you how two shapes C<a> and C<b> combine. Use it as the scale factor of the beta distribution. Call: C<my $result = beta($a, $b);>
Inputs: C<a>: It must be finite and greater than 0. C<b>: It must be finite and greater than 0. Result: One number. It has no unit. The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).
Errors: C<InvalidInput>: C<a> or C<b> is not finite or not above 0. C<NoValue>: The result is larger than the biggest number of the type.

    printf "%.10g\n", beta(2, 3);

=head2 beta_f32

Single precision form of L</beta>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = beta_f32($a, $b);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", beta_f32(2, 3);>

=head2 ln_beta

Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store. Call: C<my $result = ln_beta($a, $b);>
Inputs: C<a>: It must be finite and greater than 0. C<b>: It must be finite and greater than 0. Result: One number. It has no unit. The value of ln(beta(a, b)).
Errors: C<InvalidInput>: C<a> or C<b> is not finite or not above 0. C<NoValue>: The result is not finite in the type.

    printf "%.10g\n", ln_beta(2, 3);

=head2 ln_beta_f32

Single precision form of L</ln_beta>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = ln_beta_f32($a, $b);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", ln_beta_f32(2, 3);>

=head2 beta_inc_inv

Answers this question: which C<x> gives C<beta_inc(a, b, x) = p>? Use it to find a limit for a given chance. Call: C<my $result = beta_inc_inv($a, $b, $p);>
Inputs: C<a>: It must be finite and greater than 0. C<b>: It must be finite and greater than 0. C<p>: It must be finite and from 0 to 1. Do not use percent. Result: One number. It has no unit. The C<x> from 0 to 1 with C<beta_inc(a, b, x) = p>. It is 0 for C<p = 0> and 1 for C<p = 1>.
Errors: C<InvalidInput>: C<a>, C<b> or C<p> is not valid. C<NoConvergence>: The solver does not converge. C<NoValue>: A step has no finite value.

    printf "%.10g\n", beta_inc_inv(2, 3, 0.5248);

=head2 beta_inc_inv_f32

Single precision form of L</beta_inc_inv>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = beta_inc_inv_f32($a, $b, $p);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", beta_inc_inv_f32(2, 3, 0.5248);>

=head2 erf

Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems. Call: C<my $result = erf($x);>
Inputs: C<x>: It must be finite. Result: One number. It has no unit. A value from -1 to 1. It is 0 at C<x = 0>.
Errors: C<InvalidInput>: C<x> is not finite.

    printf "%.10g\n", erf(0.5);

=head2 erf_f32

Single precision form of L</erf>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = erf_f32($x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", erf_f32(0.5);>

=head2 erfc

Gives 1 minus the error function. Use it when C<x> is large and you need the small tail value with full accuracy. A direct C<1 - erf(x)> would lose all digits. Call: C<my $result = erfc($x);>
Inputs: C<x>: It must be finite. Result: One number. It has no unit. A value from 0 to 2.
Errors: C<InvalidInput>: C<x> is not finite.

    printf "%.10g\n", erfc(0.5);

=head2 erfc_f32

Single precision form of L</erfc>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = erfc_f32($x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", erfc_f32(0.5);>

=head2 erf_inv

Answers this question: which C<x> gives C<erf(x) = p>? Use it to turn a chance into a distance from the mean. Call: C<my $result = erf_inv($p);>
Inputs: C<p>: It must be finite and from -1 to 1. Result: One number. It has no unit. The C<x> with C<erf(x) = p>.
Errors: C<InvalidInput>: C<p> is not finite or is outside -1 to 1. C<NoValue>: C<p> is -1 or 1. C<NoConvergence>: The solver does not stop within 100 steps.

    printf "%.10g\n", erf_inv(0.5);

=head2 erf_inv_f32

Single precision form of L</erf_inv>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = erf_inv_f32($p);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", erf_inv_f32(0.5);>

=head2 erfc_inv

Answers this question: which C<x> gives C<erfc(x) = q>? Use it when C<q> is a small tail chance that you know with full accuracy. Call: C<my $result = erfc_inv($q);>
Inputs: C<q>: It must be finite and from 0 to 2. Result: One number. It has no unit. The C<x> with C<erfc(x) = q>.
Errors: C<InvalidInput>: C<q> is not finite or is outside 0 to 2. C<NoValue>: C<q> is 0 or 2. C<NoConvergence>: The solver does not stop within 100 steps.

    printf "%.10g\n", erfc_inv(0.5);

=head2 erfc_inv_f32

Single precision form of L</erfc_inv>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = erfc_inv_f32($q);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", erfc_inv_f32(0.5);>

=head2 normal_quantile

Gives the value C<x> where the standard normal curve has a lower tail of C<p>. Use it to turn a chance into a z-score. Call: C<my $result = normal_quantile($p);>
Inputs: C<p>: It must be finite and from 0 to 1. Result: One number. It has no unit. The C<x> with Phi(x) = p. Phi is the standard normal distribution function.
Errors: C<InvalidInput>: C<p> is not finite or is outside 0 to 1. C<NoValue>: C<p> is 0 or 1 (the answer is infinite). C<NoConvergence>: The iteration does not converge.

    printf "%.10g\n", normal_quantile(0.975);

=head2 normal_quantile_f32

Single precision form of L</normal_quantile>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = normal_quantile_f32($p);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", normal_quantile_f32(0.975);>

=head2 normal_quantile_upper

Gives the value C<x> where the standard normal curve has an upper tail of C<q>. Use it for one-sided limits from a small chance. Call: C<my $result = normal_quantile_upper($q);>
Inputs: C<q>: It must be finite and from 0 to 1. Result: One number. It has no unit. The C<x> with 1 - Phi(x) = q.
Errors: C<InvalidInput>: C<q> is not finite or is outside 0 to 1. C<NoValue>: C<q> is 0 or 1. C<NoConvergence>: The iteration does not converge.

    printf "%.10g\n", normal_quantile_upper(0.025);

=head2 normal_quantile_upper_f32

Single precision form of L</normal_quantile_upper>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = normal_quantile_upper_f32($q);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", normal_quantile_upper_f32(0.025);>

=head2 ln_normal_quantile

Gives the value C<x> where the natural logarithm of the lower tail of the standard normal curve is C<ln_p>. Use it when the chance is too small to store. Call: C<my $result = ln_normal_quantile($ln_p);>
Inputs: C<ln_p>: It must be finite and not positive. Result: One number. It has no unit. The C<x> with ln(Phi(x)) = ln_p.
Errors: C<InvalidInput>: C<ln_p> is not finite or is positive. C<NoValue>: C<ln_p> is 0. C<NoConvergence>: The iteration does not converge.

    printf "%.10g\n", ln_normal_quantile(-0.05);

=head2 ln_normal_quantile_f32

Single precision form of L</ln_normal_quantile>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = ln_normal_quantile_f32($ln_p);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", ln_normal_quantile_f32(-0.05);>

=head2 erfcx

Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when C<erfc(x)> is too small to store but you still need a number. Call: C<my $result = erfcx($x);>
Inputs: C<x>: It must be finite. Result: One number. It has no unit. A positive value. It is 1 at C<x = 0>.
Errors: C<InvalidInput>: C<x> is not finite. C<NoValue>: The result is larger than the biggest number of the type, for a very negative C<x>. C<NoConvergence>: The continued fraction does not converge.

    printf "%.10g\n", erfcx(2);

=head2 erfcx_f32

Single precision form of L</erfcx>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = erfcx_f32($x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", erfcx_f32(2);>

=head2 dawson

Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function. Call: C<my $result = dawson($x);>
Inputs: C<x>: It must be finite. Result: One number. It has no unit. The value of Dawson's integral. It is odd: the result for C<-x> is the negative of the result for C<x>.
Errors: C<InvalidInput>: C<x> is not finite.

    printf "%.10g\n", dawson(1);

=head2 dawson_f32

Single precision form of L</dawson>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = dawson_f32($x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", dawson_f32(1);>

=head2 erfi

Gives the imaginary error function, erfi(x) = 2 exp(x^2) Dawson(x) / sqrt(pi). It grows fast with C<x>. Call: C<my $result = erfi($x);>
Inputs: C<x>: It must be finite. Result: One number. It has no unit. The value of erfi at C<x>.
Errors: C<InvalidInput>: C<x> is not finite. C<NoValue>: The result is larger than the biggest number of the type.

    printf "%.10g\n", erfi(1);

=head2 erfi_f32

Single precision form of L</erfi>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = erfi_f32($x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", erfi_f32(1);>

=head2 ln_erfc

Gives the natural logarithm of erfc(x). It keeps the answer exact for large C<x>, where erfc is too small to store. Call: C<my $result = ln_erfc($x);>
Inputs: C<x>: It must not be NaN and not minus infinity. Result: One number. It has no unit. The value of ln(erfc(x)).
Errors: C<InvalidInput>: C<x> is NaN or minus infinity. C<NoValue>: C<x> is plus infinity or the result overflows. C<NoConvergence>: The iteration does not converge.

    printf "%.10g\n", ln_erfc(3);

=head2 ln_erfc_f32

Single precision form of L</ln_erfc>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = ln_erfc_f32($x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", ln_erfc_f32(3);>

=head2 normal_cdf

Gives the chance that a standard normal random value is at most C<x>. Use it for z-score tests. Call: C<my $result = normal_cdf($x);>
Inputs: C<x>: It must be finite. Result: One number. It has no unit. A value from 0 to 1: Phi(x) = erfc(-x / sqrt(2)) / 2.
Errors: C<InvalidInput>: C<x> is not finite. C<NoConvergence>: The iteration does not converge.

    printf "%.10g\n", normal_cdf(1.96);

=head2 normal_cdf_f32

Single precision form of L</normal_cdf>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = normal_cdf_f32($x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", normal_cdf_f32(1.96);>

=head2 ln_normal_cdf

Gives the natural logarithm of the standard normal distribution function. Use it when the chance is too small to store. Call: C<my $result = ln_normal_cdf($x);>
Inputs: C<x>: It must be finite. Result: One number. It has no unit. The value of ln(Phi(x)).
Errors: C<InvalidInput>: C<x> is not finite. C<NoValue>: The result overflows. C<NoConvergence>: The iteration does not converge.

    printf "%.10g\n", ln_normal_cdf(-10);

=head2 ln_normal_cdf_f32

Single precision form of L</ln_normal_cdf>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = ln_normal_cdf_f32($x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", ln_normal_cdf_f32(-10);>

=head2 gamma

Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number. Call: C<my $result = gamma($x);>
Inputs: C<x>: It must be finite (not NaN and not infinite). Result: One number. It has no unit. The value of gamma at C<x>. It is negative for some negative C<x>.
Errors: C<InvalidInput>: C<x> is not finite. C<NoValue>: C<x> is 0 or a negative whole number.

    printf "%.10g\n", gamma(5);

=head2 gamma_f32

Single precision form of L</gamma>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = gamma_f32($x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", gamma_f32(5);>

=head2 ln_gamma

Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for C<x> of 1000. Call: C<my $result = ln_gamma($x);>
Inputs: C<x>: It must be finite. Result: One number. It has no unit. The value of ln(|gamma(x)|). Use C<gamma_sign> to get the sign.
Errors: C<InvalidInput>: C<x> is not finite. C<NoValue>: C<x> is 0 or a negative whole number.

    printf "%.10g\n", ln_gamma(1000);

=head2 ln_gamma_f32

Single precision form of L</ln_gamma>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = ln_gamma_f32($x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", ln_gamma_f32(1000);>

=head2 gamma_sign

Tells you if gamma is positive or negative at a point. Use it with C<ln_gamma> when you need the full signed value. Call: C<my $result = gamma_sign($x);>
Inputs: C<x>: It must be finite. Result: One number. It has no unit. C<1> if gamma(x) is positive, C<-1> if it is negative.
Errors: C<InvalidInput>: C<x> is not finite. C<NoValue>: C<x> is 0 or a negative whole number.

    printf "%.10g\n", gamma_sign(-1.5);

=head2 gamma_sign_f32

Single precision form of L</gamma_sign>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = gamma_sign_f32($x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", gamma_sign_f32(-1.5);>

=head2 gamma_p_inv

Answers this question: which C<x> gives C<gamma_p(a, x) = p>? Use it to find a limit for a given chance. Call: C<my $result = gamma_p_inv($a, $p);>
Inputs: C<a>: It must be finite and greater than 0. C<p>: It must be finite and from 0 to 1. Result: One number. It has no unit. The C<x> with C<gamma_p(a, x) = p>. It is 0 when C<p> is 0.
Errors: C<InvalidInput>: C<a> or C<p> is not valid. C<NoConvergence>: C<p> is exactly 1 (no value, because the answer is infinite). The solver does not converge.

    printf "%.10g\n", gamma_p_inv(2, 0.5);

=head2 gamma_p_inv_f32

Single precision form of L</gamma_p_inv>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = gamma_p_inv_f32($a, $p);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", gamma_p_inv_f32(2, 0.5);>

=head2 gamma_q_inv

Answers this question: which C<x> gives C<gamma_q(a, x) = q>? Use it when you know the small upper tail chance, for example a p-value, and need the limit. Call: C<my $result = gamma_q_inv($a, $q);>
Inputs: C<a>: It must be finite and greater than 0. C<q>: It must be finite and from 0 to 1. Result: One number. It has no unit. The C<x> with C<gamma_q(a, x) = q>. It is 0 when C<q> is 1.
Errors: C<InvalidInput>: C<a> or C<q> is not valid. C<NoConvergence>: C<q> is exactly 0 (no value, because the answer is infinite). The solver does not converge.

    printf "%.10g\n", gamma_q_inv(2, 0.99);

=head2 gamma_q_inv_f32

Single precision form of L</gamma_q_inv>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = gamma_q_inv_f32($a, $q);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", gamma_q_inv_f32(2, 0.99);>

=head2 gamma_ratio

Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when C<a> and C<b> are large and close to each other. Call: C<my $result = gamma_ratio($a, $b);>
Inputs: C<a>: It must be finite and greater than 0. C<b>: It must be finite and greater than 0. Result: One number. It has no unit. The value of gamma(a) / gamma(b).
Errors: C<InvalidInput>: C<a> or C<b> is not finite or not above 0. C<NoValue>: The result is larger than the biggest number of the type.

    printf "%.10g\n", gamma_ratio(10.5, 10);

=head2 gamma_ratio_f32

Single precision form of L</gamma_ratio>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = gamma_ratio_f32($a, $b);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", gamma_ratio_f32(10.5, 10);>

=head2 pochhammer

Gives the rising product x times (x + 1) times (x + 2) and so on, for C<n> factors. Use it in series and in counting formulas. The count C<n> does not need to be a whole number. Call: C<my $result = pochhammer($x, $n);>
Inputs: C<x>: It must be finite and greater than 0. C<n>: It must be finite and at least 0. Result: One number. It has no unit. The value of gamma(x + n) / gamma(x).
Errors: C<InvalidInput>: C<x> is not finite or not above 0. C<InvalidInput>: C<n> is not finite or below 0. C<NoValue>: The result is larger than the biggest number of the type.

    printf "%.10g\n", pochhammer(3, 4);

=head2 pochhammer_f32

Single precision form of L</pochhammer>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = pochhammer_f32($x, $n);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", pochhammer_f32(3, 4);>

=head2 binomial

Gives the binomial coefficient: the number of ways to choose C<k> items from C<n>. It also works for numbers that are not whole. Call: C<my $result = binomial($n, $k);>
Inputs: C<n>: It must be finite and greater than -1. C<k>: It must be finite and greater than -1, and n - k must be greater than -1. Result: One number. It has no unit. The value of C(n, k).
Errors: C<InvalidInput>: C<n> or C<k> is not finite or is out of range. C<NoValue>: The result is larger than the biggest number of the type.

    printf "%.10g\n", binomial(5, 2);

=head2 binomial_f32

Single precision form of L</binomial>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = binomial_f32($n, $k);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", binomial_f32(5, 2);>

=head2 ln_binomial

Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too big to store. Call: C<my $result = ln_binomial($n, $k);>
Inputs: C<n>: It must be finite and greater than -1. C<k>: It must be finite and greater than -1, and n - k must be greater than -1. Result: One number. It has no unit. The value of ln C(n, k). It is exactly 0 at the ends.
Errors: C<InvalidInput>: C<n> or C<k> is not finite or is out of range. C<NoValue>: The result is not finite.

    printf "%.10g\n", ln_binomial(50, 25);

=head2 ln_binomial_f32

Single precision form of L</ln_binomial>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = ln_binomial_f32($n, $k);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", ln_binomial_f32(50, 25);>

=head2 ln_pochhammer

Gives the natural logarithm of the rising factorial (x)_n. Use it when (x)_n is too big to store. Call: C<my $result = ln_pochhammer($x, $n);>
Inputs: C<x>: It must be finite and greater than 0. C<n>: It must be finite and not negative. It need not be whole. Result: One number. It has no unit. The value of ln Gamma(x + n) - ln Gamma(x). It is 0 for C<n> = 0.
Errors: C<InvalidInput>: C<x> or C<n> is not valid. C<NoValue>: The result is not finite.

    printf "%.10g\n", ln_pochhammer(3, 4);

=head2 ln_pochhammer_f32

Single precision form of L</ln_pochhammer>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = ln_pochhammer_f32($x, $n);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", ln_pochhammer_f32(3, 4);>

=head2 beta_inc

Gives the chance that a beta-distributed random value is at most C<x>. Use it for rates and fractions, and for the t, F and binomial tests. Call: C<my $result = beta_inc($a, $b, $x);>
Inputs: C<a>: It must be finite and greater than 0. C<b>: It must be finite and greater than 0. C<x>: It must be finite and from 0 to 1. Result: One number. It has no unit. A value from 0 to 1 (the regularized incomplete beta function). It is 0 at C<x = 0> and 1 at C<x = 1>.
Errors: C<InvalidInput>: C<a>, C<b> or C<x> is not valid. C<NoConvergence>: The continued fraction does not converge. C<NoValue>: The result is not finite.

    printf "%.10g\n", beta_inc(2, 3, 0.4);

=head2 beta_inc_f32

Single precision form of L</beta_inc>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = beta_inc_f32($a, $b, $x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", beta_inc_f32(2, 3, 0.4);>

=head2 beta_inc_c

Gives the upper tail of the beta distribution: the chance that a beta-distributed value is above C<x>. It preserves small tail values. Call: C<my $result = beta_inc_c($a, $b, $x);>
Inputs: C<a>: It must be finite and greater than 0. C<b>: It must be finite and greater than 0. C<x>: It must be finite and from 0 to 1. Result: One number. It has no unit. A value from 0 to 1: 1 - beta_inc(a, b, x).
Errors: C<InvalidInput>: C<a>, C<b> or C<x> is not valid. C<NoConvergence>: The continued fraction does not converge. C<NoValue>: The result is not finite.

    printf "%.10g\n", beta_inc_c(2, 3, 0.4);

=head2 beta_inc_c_f32

Single precision form of L</beta_inc_c>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = beta_inc_c_f32($a, $b, $x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", beta_inc_c_f32(2, 3, 0.4);>

=head2 student_t_cdf

Gives the chance that a Student t random value is at most C<t>. Use it for t-tests. Call: C<my $result = student_t_cdf($df, $t);>
Inputs: C<df>: It must be finite and greater than 0. C<t>: It must be finite. Result: One number. It has no unit. A value from 0 to 1.
Errors: C<InvalidInput>: C<df> or C<t> is not valid. C<NoConvergence>: The beta function does not converge. C<NoValue>: The result is not finite.

    printf "%.10g\n", student_t_cdf(10, 2.228);

=head2 student_t_cdf_f32

Single precision form of L</student_t_cdf>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = student_t_cdf_f32($df, $t);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", student_t_cdf_f32(10, 2.228);>

=head2 f_cdf

Gives the chance that an F random value is at most C<x>. Use it for F-tests (analysis of variance). Call: C<my $result = f_cdf($d1, $d2, $x);>
Inputs: C<d1>: It must be finite and greater than 0. C<d2>: It must be finite and greater than 0. C<x>: It must be finite and not negative. Result: One number. It has no unit. A value from 0 to 1.
Errors: C<InvalidInput>: C<d1>, C<d2> or C<x> is not valid. C<NoConvergence>: The beta function does not converge. C<NoValue>: The result is not finite.

    printf "%.10g\n", f_cdf(3, 10, 3.71);

=head2 f_cdf_f32

Single precision form of L</f_cdf>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = f_cdf_f32($d1, $d2, $x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", f_cdf_f32(3, 10, 3.71);>

=head2 f_sf

Gives the chance that an F random value is above C<x>. It is the p-value of an F-test and it preserves small tail values. Call: C<my $result = f_sf($d1, $d2, $x);>
Inputs: C<d1>: It must be finite and greater than 0. C<d2>: It must be finite and greater than 0. C<x>: It must be finite and not negative. Result: One number. It has no unit. A value from 0 to 1: 1 - f_cdf(d1, d2, x).
Errors: C<InvalidInput>: C<d1>, C<d2> or C<x> is not valid. C<NoConvergence>: The beta function does not converge. C<NoValue>: The result is not finite.

    printf "%.10g\n", f_sf(3, 10, 3.71);

=head2 f_sf_f32

Single precision form of L</f_sf>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = f_sf_f32($d1, $d2, $x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", f_sf_f32(3, 10, 3.71);>

=head2 binomial_cdf

Gives the chance of at most C<k> successes in C<n> tries, when each try succeeds with chance C<p>. Call: C<my $result = binomial_cdf($k, $n, $p);>
Inputs: C<k>: It must be a finite whole number. C<n>: It must be a finite whole number, not negative. C<p>: It must be from 0 to 1. Result: One number. It has no unit. A value from 0 to 1. It is 0 below the support and 1 at or above C<n>.
Errors: C<InvalidInput>: C<k>, C<n> or C<p> is not valid. C<NoConvergence>: The beta function does not converge. C<NoValue>: The result is not finite.

    printf "%.10g\n", binomial_cdf(3, 10, 0.5);

=head2 binomial_cdf_f32

Single precision form of L</binomial_cdf>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = binomial_cdf_f32($k, $n, $p);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", binomial_cdf_f32(3, 10, 0.5);>

=head2 expint_en

Gives the exponential integral E_n(x): the integral from 1 to infinity of exp(-x t) / t^n. It appears in heat flow and radiation transport. Call: C<my $result = expint_en($n, $x);>
Inputs: C<n>: A whole number from 0 to 1000. C<x>: It must be finite and not negative. Result: One number. It has no unit. The value of E_n(x).
Errors: C<InvalidInput>: C<n> is more than 1000, or C<x> is not finite or is negative. C<NoValue>: The value has a pole, or the result overflows. C<NoConvergence>: The iteration does not converge.

    printf "%.10g\n", expint_en(2, 1.5);

=head2 expint_en_f32

Single precision form of L</expint_en>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = expint_en_f32($n, $x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", expint_en_f32(2, 1.5);>

=head2 expint_e1

Gives the exponential integral E_1(x): the integral from C<x> to infinity of exp(-t) / t. Call: C<my $result = expint_e1($x);>
Inputs: C<x>: It must be finite and not negative. Result: One number. It has no unit. The value of E_1(x). It is the same as C<expint_en> with C<n> = 1.
Errors: C<InvalidInput>: C<x> is not finite or is negative. C<NoValue>: C<x> is 0 (a pole) or the result overflows. C<NoConvergence>: The iteration does not converge.

    printf "%.10g\n", expint_e1(1);

=head2 expint_e1_f32

Single precision form of L</expint_e1>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = expint_e1_f32($x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", expint_e1_f32(1);>

=head2 gamma_p

Gives the chance that a gamma-distributed random value is at most C<x>. Use it for waiting times and for the chi-squared test. Call: C<my $result = gamma_p($a, $x);>
Inputs: C<a>: It must be finite and greater than 0. C<x>: It must be finite and at least 0. Result: One number. It has no unit. A value from 0 to 1 (the regularized lower incomplete gamma function).
Errors: C<InvalidInput>: C<a> is not finite or not above 0. C<InvalidInput>: C<x> is not finite or is negative. C<NoConvergence>: A series or fraction does not converge. C<NoValue>: The tail is not finite.

    printf "%.10g\n", gamma_p(2, 1.5);

=head2 gamma_p_f32

Single precision form of L</gamma_p>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = gamma_p_f32($a, $x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", gamma_p_f32(2, 1.5);>

=head2 gamma_q

Gives the chance that a gamma-distributed random value is more than C<x>. Use it when you need the small upper tail with full accuracy, for example a p-value. Call: C<my $result = gamma_q($a, $x);>
Inputs: C<a>: It must be finite and greater than 0. C<x>: It must be finite and at least 0. Result: One number. It has no unit. A value from 0 to 1. It is C<1 - gamma_p(a, x)>.
Errors: C<InvalidInput>: C<a> is not finite or not above 0. C<InvalidInput>: C<x> is not finite or is negative. C<NoConvergence>: A series or fraction does not converge. C<NoValue>: The tail is not finite.

    printf "%.10g\n", gamma_q(2, 1.5);

=head2 gamma_q_f32

Single precision form of L</gamma_q>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = gamma_q_f32($a, $x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", gamma_q_f32(2, 1.5);>

=head2 digamma

Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution. Call: C<my $result = digamma($x);>
Inputs: C<x>: It must be finite. Result: One number. It has no unit. The value of digamma at C<x>.
Errors: C<InvalidInput>: C<x> is not finite. C<NoValue>: C<x> is 0 or a negative whole number.

    printf "%.10g\n", digamma(1);

=head2 digamma_f32

Single precision form of L</digamma>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = digamma_f32($x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", digamma_f32(1);>

=head2 trigamma

Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model. Call: C<my $result = trigamma($x);>
Inputs: C<x>: It must be finite. Result: One number. It has no unit. The value of trigamma at C<x>. It is positive for C<x E<gt> 0>.
Errors: C<InvalidInput>: C<x> is not finite. C<NoValue>: C<x> is 0 or a negative whole number.

    printf "%.10g\n", trigamma(1);

=head2 trigamma_f32

Single precision form of L</trigamma>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = trigamma_f32($x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", trigamma_f32(1);>

=head2 polygamma

Gives the derivative of digamma of order C<n>. Order 0 is digamma and order 1 is trigamma. Call: C<my $result = polygamma($n, $x);>
Inputs: C<n>: A whole number from 0 to 64. C<x>: It must be finite. For C<n> above 1 it must be greater than 0. Result: One number. It has no unit. The value of the C<n>-th derivative of digamma at C<x>.
Errors: C<InvalidInput>: C<n> is more than 64, or C<x> is not valid. C<NoValue>: C<x> is a pole, or the result overflows.

    printf "%.10g\n", polygamma(2, 1.5);

=head2 polygamma_f32

Single precision form of L</polygamma>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = polygamma_f32($n, $x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", polygamma_f32(2, 1.5);>

=head2 hurwitz_zeta

Gives the Hurwitz zeta function: the sum of (q + k) to the power -s, for k = 0, 1, 2 and so on. Call: C<my $result = hurwitz_zeta($s, $q);>
Inputs: C<s>: It must be finite and greater than 1. C<q>: It must be finite and greater than 0. Result: One number. It has no unit. The value of the sum.
Errors: C<InvalidInput>: C<s> or C<q> is not valid. C<NoValue>: The result overflows.

    printf "%.10g\n", hurwitz_zeta(2, 1.5);

=head2 hurwitz_zeta_f32

Single precision form of L</hurwitz_zeta>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = hurwitz_zeta_f32($s, $q);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", hurwitz_zeta_f32(2, 1.5);>

=head2 zeta

Gives the Riemann zeta function: the sum of k to the power -s for k = 1, 2, 3 and so on, continued to all real C<s>. Call: C<my $result = zeta($s);>
Inputs: C<s>: It must be finite and not equal to 1. Result: One number. It has no unit. The value of zeta at C<s>.
Errors: C<InvalidInput>: C<s> is not finite. C<NoValue>: C<s> is 1 (a pole) or the result overflows.

    printf "%.10g\n", zeta(2);

=head2 zeta_f32

Single precision form of L</zeta>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = zeta_f32($s);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", zeta_f32(2);>

=head2 zetac

Gives zeta(s) - 1. It preserves small values for large C<s>. Call: C<my $result = zetac($s);>
Inputs: C<s>: It must be finite and not equal to 1. Result: One number. It has no unit. The value of zeta(s) - 1.
Errors: C<InvalidInput>: C<s> is not finite. C<NoValue>: C<s> is 1 (a pole) or the result overflows.

    printf "%.10g\n", zetac(2);

=head2 zetac_f32

Single precision form of L</zetac>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = zetac_f32($s);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", zetac_f32(2);>

=head2 dilog

Gives the dilogarithm Li_2(x): the integral of -ln(1 - t) / t from 0 to C<x>. Call: C<my $result = dilog($x);>
Inputs: C<x>: It must be finite and not greater than 1. Result: One number. It has no unit. The value of Li_2(x).
Errors: C<InvalidInput>: C<x> is not finite or is greater than 1. C<NoValue>: The result overflows.

    printf "%.10g\n", dilog(0.5);

=head2 dilog_f32

Single precision form of L</dilog>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = dilog_f32($x);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", dilog_f32(0.5);>

=head2 dirichlet_eta

Gives the Dirichlet eta function: the alternating sum of k to the power -s. It equals (1 - 2^(1 - s)) zeta(s). Call: C<my $result = dirichlet_eta($s);>
Inputs: C<s>: It must be finite. Result: One number. It has no unit. The value of eta at C<s>. At C<s> = 1 it is ln(2).
Errors: C<InvalidInput>: C<s> is not finite. C<NoValue>: The factor or the result overflows.

    printf "%.10g\n", dirichlet_eta(2);

=head2 dirichlet_eta_f32

Single precision form of L</dirichlet_eta>. It has the same inputs, limits, result meaning, and errors. Call: C<my $result = dirichlet_eta_f32($s);> It returns a Perl scalar with a single precision value. Example: C<printf "%.10g\n", dirichlet_eta_f32(2);>

=head1 ERRORS

A failed call throws an object from one of these classes:

=over 4

=item C<Math::RiceMath::Special::Error::InvalidInput>

An input is not finite or is outside its domain, or the argument count is wrong.

=item C<Math::RiceMath::Special::Error::NoValue>

The function has a pole, an infinite endpoint result, or an overflow.

=item C<Math::RiceMath::Special::Error::NoConvergence>

An iteration reaches its limit.

=item C<Math::RiceMath::Special::Error::NullPointer>

The C boundary reports a null output pointer.

=item C<Math::RiceMath::Special::Error::Panic>

The C boundary catches a Rust panic.

=item C<Math::RiceMath::Special::Error::UnknownError>

The C boundary reports an unknown failure.

=item C<Math::RiceMath::Special::Error::LibraryNotFound>

Discovery cannot find the shared library. The message names the override and library filenames.

=back

All these classes inherit from L<Math::RiceMath::Special::Error>.
Stringification gives the message. Catch an object with C<eval>:

    my $ok = eval { gamma(0); 1 };
    if (!$ok && ref $@ && $@->isa('Math::RiceMath::Special::Error::NoValue')) {
        print "$@\n";
    }

The methods C<status>, C<kind>, and C<kind_name> give the C status and kind.
C<field> names the core argument. C<reason> describes the failure.
C<position> is the zero based C argument position, or C<undef> if absent.
C<expected>, C<found>, C<index>, C<expected_value>, and C<found_value> expose
numeric fields only when the C detail marks them present.
This C library leaves those numeric fields unset. Their accessors return C<undef>.
Errors made in Perl, such as an argument count error or a missing library,
contain a message only. Their field accessors return C<undef>.
C<throw(%fields)> raises an object. C<from_detail($detail)> builds an object from a C detail.

=head1 NUMBER TYPES AND ACCURACY

Arguments are Perl numbers. Double precision calls pass them as C<double>.
Single precision calls convert them to C<float> and calculate in single precision
(about 7 digits). Results are Perl numeric scalars.
The order C<n> of C<expint_en> and C<polygamma> is an unsigned 32-bit integer
in both forms. Supply a whole number within the documented limits.
Other integer inputs use the selected floating point type.
The wrapper does not validate numeric strings or provide exact integer or string arithmetic.
Normal Perl and FFI numeric conversion applies. Do not use a decimal string to
preserve precision beyond the selected type.

Each result has the same bits as the Rust result for the same converted inputs.
The Rust results were compared with high precision reference values.
See the accuracy table in L<https://github.com/ricemath/ricemath-special/blob/HEAD/README.md>.

=head1 SEE ALSO

L<Math::RiceMath::Special::Error>, L<Math::RiceMath::Special::FFI>,
L<Math::RiceMath>, L<FFI::Platypus>,
L<https://github.com/ricemath/ricemath-special/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>.

=head1 SUPPORT

Report problems at L<https://github.com/ricemath/ricemath-special/issues>.
See the module page at L<https://metacpan.org/pod/Math::RiceMath::Special>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice.
Licensed under MIT OR Apache-2.0, at your option.
See L<https://justanyone.com>.

=cut
