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
    $path = _in_directories( \@names, @directories, @{$standard} );
    return $path if defined $path;

    $path = _in_directories( \@names, File::Spec->catdir( $root, qw(target release) ) );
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

Math::RiceMath::Special - Real special functions through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::Special qw(erf gamma_f32);
    my $value = erf(0.5);

=head1 DESCRIPTION

Functions return scalars. C<_f32> uses float inputs and results. Each call owns
its detail. Set C<RICEMATH_SPECIAL_LIB> to the shared library file.
Discovery checks this override first, then optional Alien::RiceMath, installed
C<auto/share/dist/Math-RiceMath-Special> directories, optional FFI::CheckLib,
system library paths, and the repository C<target/release> directory.
Linux uses C<.so>, macOS uses C<.dylib>, and Windows uses C<.dll>.
An empty override permits discovery. A missing explicit override throws immediately.
Get prebuilt C archives from
L<https://github.com/ricemath/ricemath-special/releases>.
Nothing is exported by default.

=head1 FUNCTIONS

    erf(x), erf_f32(x); erfc(x), erfc_f32(x); erfcx(x), erfcx_f32(x); dawson(x), dawson_f32(x)
    erfi(x), erfi_f32(x); ln_erfc(x), ln_erfc_f32(x); normal_cdf(x), normal_cdf_f32(x)
    ln_normal_cdf(x), ln_normal_cdf_f32(x); erf_inv(p), erf_inv_f32(p); erfc_inv(q), erfc_inv_f32(q)
    normal_quantile(p), normal_quantile_f32(p)
    normal_quantile_upper(q), normal_quantile_upper_f32(q)
    ln_normal_quantile(ln_p), ln_normal_quantile_f32(ln_p); gamma(x), gamma_f32(x)
    ln_gamma(x), ln_gamma_f32(x); gamma_sign(x), gamma_sign_f32(x); beta(a, b), beta_f32(a, b)
    ln_beta(a, b), ln_beta_f32(a, b); gamma_ratio(a, b), gamma_ratio_f32(a, b)
    pochhammer(x, n), pochhammer_f32(x, n); binomial(n, k), binomial_f32(n, k)
    ln_binomial(n, k), ln_binomial_f32(n, k); ln_pochhammer(x, n), ln_pochhammer_f32(x, n)

    beta_inc(a, b, x), beta_inc_f32(a, b, x)
    beta_inc_c(a, b, x), beta_inc_c_f32(a, b, x)
    student_t_cdf(df, t), student_t_cdf_f32(df, t)
    f_cdf(d1, d2, x), f_cdf_f32(d1, d2, x)
    f_sf(d1, d2, x), f_sf_f32(d1, d2, x)
    binomial_cdf(k, n, p), binomial_cdf_f32(k, n, p)
    beta_inc_inv(a, b, p), beta_inc_inv_f32(a, b, p)
    expint_en(n, x), expint_en_f32(n, x)
    expint_e1(x), expint_e1_f32(x)
    gamma_p(a, x), gamma_p_f32(a, x)
    gamma_q(a, x), gamma_q_f32(a, x)
    gamma_p_inv(a, p), gamma_p_inv_f32(a, p)
    gamma_q_inv(a, q), gamma_q_inv_f32(a, q)
    digamma(x), digamma_f32(x)
    trigamma(x), trigamma_f32(x)
    polygamma(n, x), polygamma_f32(n, x)
    hurwitz_zeta(s, q), hurwitz_zeta_f32(s, q)
    zeta(s), zeta_f32(s)
    zetac(s), zetac_f32(s)
    dilog(x), dilog_f32(x)
    dirichlet_eta(s), dirichlet_eta_f32(s)

Order C<n> in C<expint_en> and C<polygamma> is an unsigned 32-bit integer
in both precisions; other arguments use the selected floating point type.

=head1 ERRORS

Failures throw L<Math::RiceMath::Special::Error> subclasses. InvalidInput marks
nonfinite or out-of-domain inputs; NoValue marks poles and overflow;
NoConvergence marks iteration limits. NullPointer, Panic and UnknownError
represent C boundary failures. LibraryNotFound names the override and fallback.
Objects expose status, kind, kind_name, field, reason, position and any numeric
fields marked present by C. Stringification gives the message.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
