package Math::RiceMath::Special;
## no critic (ErrorHandling::RequireCarping) -- Preserve structured C exception objects.
use 5.020;
use strict;
use warnings;
use Carp           qw(carp);
use Exporter       qw(import);
use Scalar::Util   qw(blessed looks_like_number);
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::Special::FFI;
our $VERSION = 'v0.1.2';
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
    [ 'erf',                       'rm_special_erf',                   [qw(x)] ],
    [ 'erfc',                      'rm_special_erfc',                  [qw(x)] ],
    [ 'erfcx',                     'rm_special_erfcx',                 [qw(x)] ],
    [ 'dawson',                    'rm_special_dawson',                [qw(x)] ],
    [ 'erfi',                      'rm_special_erfi',                  [qw(x)] ],
    [ 'ln_erfc',                   'rm_special_ln_erfc',               [qw(x)] ],
    [ 'normal_cdf',                'rm_special_normal_cdf',            [qw(x)] ],
    [ 'ln_normal_cdf',             'rm_special_ln_normal_cdf',         [qw(x)] ],
    [ 'erf_inv',                   'rm_special_erf_inv',               [qw(p)] ],
    [ 'erfc_inv',                  'rm_special_erfc_inv',              [qw(q)] ],
    [ 'normal_quantile',           'rm_special_normal_quantile',       [qw(p)] ],
    [ 'normal_quantile_upper',     'rm_special_normal_quantile_upper', [qw(q)] ],
    [ 'ln_normal_quantile',        'rm_special_ln_normal_quantile',    [qw(ln_p)] ],
    [ 'gamma',                     'rm_special_gamma',                 [qw(x)] ],
    [ 'ln_gamma',                  'rm_special_ln_gamma',              [qw(x)] ],
    [ 'gamma_sign',                'rm_special_gamma_sign',            [qw(x)] ],
    [ 'beta',                      'rm_special_beta',                  [qw(a b)] ],
    [ 'ln_beta',                   'rm_special_ln_beta',               [qw(a b)] ],
    [ 'gamma_ratio',               'rm_special_gamma_ratio',           [qw(a b)] ],
    [ 'pochhammer',                'rm_special_pochhammer',            [qw(x n)] ],
    [ 'binomial',                  'rm_special_binomial',              [qw(n k)] ],
    [ 'ln_binomial',               'rm_special_ln_binomial',           [qw(n k)] ],
    [ 'ln_pochhammer',             'rm_special_ln_pochhammer',         [qw(x n)] ],
    [ 'beta_inc',                  'rm_special_beta_inc',              [qw(a b x)] ],
    [ 'beta_inc_c',                'rm_special_beta_inc_c',            [qw(a b x)] ],
    [ 'student_t_cdf',             'rm_special_student_t_cdf',         [qw(df t)] ],
    [ 'f_cdf',                     'rm_special_f_cdf',                 [qw(d1 d2 x)] ],
    [ 'f_sf',                      'rm_special_f_sf',                  [qw(d1 d2 x)] ],
    [ 'binomial_cdf',              'rm_special_binomial_cdf',          [qw(k n p)] ],
    [ 'beta_inc_inv',              'rm_special_beta_inc_inv',          [qw(a b p)] ],
    [ 'expint_en',                 'rm_special_expint_en',   [qw(n x)], [ 'uint32', undef ] ],
    [ 'expint_e1',                 'rm_special_expint_e1',   [qw(x)] ],
    [ 'gamma_p',                   'rm_special_gamma_p',     [qw(a x)] ],
    [ 'gamma_q',                   'rm_special_gamma_q',     [qw(a x)] ],
    [ 'gamma_p_inv',               'rm_special_gamma_p_inv', [qw(a p)] ],
    [ 'gamma_q_inv',               'rm_special_gamma_q_inv', [qw(a q)] ],
    [ 'digamma',                   'rm_special_digamma',     [qw(x)] ],
    [ 'trigamma',                  'rm_special_trigamma',    [qw(x)] ],
    [ 'polygamma',                 'rm_special_polygamma',   [qw(n x)], [ 'uint32', undef ] ],
    [ 'hurwitz_zeta',              'rm_special_hurwitz_zeta',              [qw(s q)] ],
    [ 'zeta',                      'rm_special_zeta',                      [qw(s)] ],
    [ 'zetac',                     'rm_special_zetac',                     [qw(s)] ],
    [ 'dilog',                     'rm_special_dilog',                     [qw(x)] ],
    [ 'dirichlet_eta',             'rm_special_dirichlet_eta',             [qw(s)] ],
    [ 'struve_h0',                 'rm_special_struve_h0',                 [qw(x)] ],
    [ 'struve_h1',                 'rm_special_struve_h1',                 [qw(x)] ],
    [ 'struve_l0',                 'rm_special_struve_l0',                 [qw(x)] ],
    [ 'struve_l1',                 'rm_special_struve_l1',                 [qw(x)] ],
    [ 'hyp1f1',                    'rm_special_hyp1f1',                    [qw(a b x)] ],
    [ 'hyp1f1_regularized',        'rm_special_hyp1f1_regularized',        [qw(a b x)] ],
    [ 'hyperu',                    'rm_special_hyperu',                    [qw(a b x)] ],
    [ 'hyp2f1',                    'rm_special_hyp2f1',                    [qw(a b c x)] ],
    [ 'hyp2f1_regularized',        'rm_special_hyp2f1_regularized',        [qw(a b c x)] ],
    [ 'polylog',                   'rm_special_polylog',                   [qw(s x)] ],
    [ 'fermi_dirac',               'rm_special_fermi_dirac',               [qw(s x)] ],
    [ 'fermi_dirac_minus_half',    'rm_special_fermi_dirac_minus_half',    [qw(x)] ],
    [ 'fermi_dirac_half',          'rm_special_fermi_dirac_half',          [qw(x)] ],
    [ 'fermi_dirac_three_halves',  'rm_special_fermi_dirac_three_halves',  [qw(x)] ],
    [ 'bose_einstein',             'rm_special_bose_einstein',             [qw(s x)] ],
    [ 'chi2_cdf',                  'rm_special_chi2_cdf',                  [qw(x k)] ],
    [ 'chi2_sf',                   'rm_special_chi2_sf',                   [qw(x k)] ],
    [ 'chi_square_quantile',       'rm_special_chi_square_quantile',       [qw(p k)] ],
    [ 'chi_square_quantile_upper', 'rm_special_chi_square_quantile_upper', [qw(q k)] ],
    [ 'poisson_cdf',               'rm_special_poisson_cdf',               [qw(k mean)] ],
    [ 'poisson_sf',                'rm_special_poisson_sf',                [qw(k mean)] ],
    [ 'student_t_sf',              'rm_special_student_t_sf',              [qw(t df)] ],
    [ 'student_t_ppf',             'rm_special_student_t_ppf',             [qw(p df)] ],
    [   'student_t_two_sided_quantile', 'rm_special_student_t_two_sided_quantile',
        [qw(confidence df)]
    ],
    [ 'gamma_dist_cdf',      'rm_special_gamma_dist_cdf',      [qw(x shape scale)] ],
    [ 'gamma_dist_sf',       'rm_special_gamma_dist_sf',       [qw(x shape scale)] ],
    [ 'gamma_dist_quantile', 'rm_special_gamma_dist_quantile', [qw(p shape scale)] ],
    [ 'f_quantile',          'rm_special_f_quantile',          [qw(p d1 d2)] ],
    [ 'f_quantile_upper',    'rm_special_f_quantile_upper',    [qw(q d1 d2)] ],
    [ 'binomial_sf',         'rm_special_binomial_sf',         [qw(k n p)] ],
    [ 'neg_binomial_cdf',    'rm_special_neg_binomial_cdf',    [qw(k r p)] ],

    [ 'log_integral_offset',      'rm_special_log_integral_offset',      [qw(x)] ],
    [ 'riemann_siegel_theta',     'rm_special_riemann_siegel_theta',     [qw(t)] ],
    [ 'sin_integral',             'rm_special_sin_integral',             [qw(x)] ],
    [ 'sin_integral_si',          'rm_special_sin_integral_si',          [qw(x)] ],
    [ 'sinh_integral',            'rm_special_sinh_integral',            [qw(x)] ],
    [ 'trig_integral_f',          'rm_special_trig_integral_f',          [qw(x)] ],
    [ 'trig_integral_g',          'rm_special_trig_integral_g',          [qw(x)] ],
    [ 'voigt_profile',            'rm_special_voigt_profile',            [qw(x sigma gamma)] ],
    [ 'voigt_profile_dx',         'rm_special_voigt_profile_dx',         [qw(x sigma gamma)] ],
    [ 'voigt_profile_dsigma',     'rm_special_voigt_profile_dsigma',     [qw(x sigma gamma)] ],
    [ 'voigt_profile_dgamma',     'rm_special_voigt_profile_dgamma',     [qw(x sigma gamma)] ],
    [ 'wright_omega',             'rm_special_wright_omega',             [qw(x)] ],
    [ 'wright_omega_prime',       'rm_special_wright_omega_prime',       [qw(x)] ],
    [ 'zeta_zero',                'rm_special_zeta_zero',                [qw(n)], ['uint32'] ],
    [ 'stieltjes_gamma',          'rm_special_stieltjes_gamma',          [qw(k)], ['uint32'] ],
    [ 'cos_integral',             'rm_special_cos_integral',             [qw(x)] ],
    [ 'cos_integral_cin',         'rm_special_cos_integral_cin',         [qw(x)] ],
    [ 'cosh_integral',            'rm_special_cosh_integral',            [qw(x)] ],
    [ 'expint_ei',                'rm_special_expint_ei',                [qw(x)] ],
    [ 'expint_ei_scaled',         'rm_special_expint_ei_scaled',         [qw(x)] ],
    [ 'expint_ein',               'rm_special_expint_ein',               [qw(x)] ],
    [ 'log_integral',             'rm_special_log_integral',             [qw(x)] ],
    [ 'fresnel_c',                'rm_special_fresnel_c',                [qw(x)] ],
    [ 'fresnel_s',                'rm_special_fresnel_s',                [qw(x)] ],
    [ 'fresnel_f',                'rm_special_fresnel_f',                [qw(x)] ],
    [ 'fresnel_g',                'rm_special_fresnel_g',                [qw(x)] ],
    [ 'lambert_w0',               'rm_special_lambert_w0',               [qw(x)] ],
    [ 'lambert_wm1',              'rm_special_lambert_wm1',              [qw(x)] ],
    [ 'lambert_w0_prime',         'rm_special_lambert_w0_prime',         [qw(x)] ],
    [ 'lambert_wm1_prime',        'rm_special_lambert_wm1_prime',        [qw(x)] ],
    [ 'lambert_w0_branch',        'rm_special_lambert_w0_branch',        [qw(p)] ],
    [ 'lambert_wm1_branch',       'rm_special_lambert_wm1_branch',       [qw(p)] ],
    [ 'lambert_w0_prime_branch',  'rm_special_lambert_w0_prime_branch',  [qw(p)] ],
    [ 'lambert_wm1_prime_branch', 'rm_special_lambert_wm1_prime_branch', [qw(p)] ],
    [ 'hardy_z',                  'rm_special_hardy_z',                  [qw(t)] ],
    [ 'gram_point',               'rm_special_gram_point',               [qw(n)], ['sint32'] ],
    [ 'bessel_in',                'rm_special_bessel_in',  [qw(n x)], [ 'sint32', undef ] ],
    [ 'bessel_ine',               'rm_special_bessel_ine', [qw(n x)], [ 'sint32', undef ] ],
    [ 'bessel_jn',                'rm_special_bessel_jn',  [qw(n x)], [ 'sint32', undef ] ],
    [ 'bessel_kn',                'rm_special_bessel_kn',  [qw(n x)], [ 'sint32', undef ] ],
    [ 'bessel_kne',               'rm_special_bessel_kne', [qw(n x)], [ 'sint32', undef ] ],
    [ 'bessel_yn',                'rm_special_bessel_yn',  [qw(n x)], [ 'sint32', undef ] ],

    # Airy and Bessel functions: the C library has no uncertain form for them.
    [ 'airy_ai',            'rm_special_airy_ai',            [qw(x)] ],
    [ 'airy_aip',           'rm_special_airy_aip',           [qw(x)] ],
    [ 'airy_bi',            'rm_special_airy_bi',            [qw(x)] ],
    [ 'airy_bip',           'rm_special_airy_bip',           [qw(x)] ],
    [ 'airy_aie',           'rm_special_airy_aie',           [qw(x)] ],
    [ 'airy_aipe',          'rm_special_airy_aipe',          [qw(x)] ],
    [ 'airy_bie',           'rm_special_airy_bie',           [qw(x)] ],
    [ 'airy_bipe',          'rm_special_airy_bipe',          [qw(x)] ],
    [ 'bessel_j0',          'rm_special_bessel_j0',          [qw(x)] ],
    [ 'bessel_j1',          'rm_special_bessel_j1',          [qw(x)] ],
    [ 'bessel_y0',          'rm_special_bessel_y0',          [qw(x)] ],
    [ 'bessel_y1',          'rm_special_bessel_y1',          [qw(x)] ],
    [ 'bessel_i0',          'rm_special_bessel_i0',          [qw(x)] ],
    [ 'bessel_i1',          'rm_special_bessel_i1',          [qw(x)] ],
    [ 'bessel_i0e',         'rm_special_bessel_i0e',         [qw(x)] ],
    [ 'bessel_i1e',         'rm_special_bessel_i1e',         [qw(x)] ],
    [ 'bessel_k0',          'rm_special_bessel_k0',          [qw(x)] ],
    [ 'bessel_k1',          'rm_special_bessel_k1',          [qw(x)] ],
    [ 'bessel_k0e',         'rm_special_bessel_k0e',         [qw(x)] ],
    [ 'bessel_k1e',         'rm_special_bessel_k1e',         [qw(x)] ],
    [ 'spherical_bessel_j', 'rm_special_spherical_bessel_j', [qw(n x)], [ 'uint32', undef ] ],
    [ 'spherical_bessel_y', 'rm_special_spherical_bessel_y', [qw(n x)], [ 'uint32', undef ] ],
);

# Functions that return a list: C<airy> and C<airy_scaled> give four values, C<*_fill> and C<*_zeros> give C<len> values.
my @list_functions = (
    [ 'airy',           'rm_special_airy',           'airy' ],
    [ 'airy_scaled',    'rm_special_airy_scaled',    'airy' ],
    [ 'airy_ai_zeros',  'rm_special_airy_ai_zeros',  'zeros' ],
    [ 'airy_aip_zeros', 'rm_special_airy_aip_zeros', 'zeros' ],
    [ 'airy_bi_zeros',  'rm_special_airy_bi_zeros',  'zeros' ],
    [ 'airy_bip_zeros', 'rm_special_airy_bip_zeros', 'zeros' ],
    [ 'bessel_j_fill',  'rm_special_bessel_j_fill',  'fill' ],
    [ 'bessel_y_fill',  'rm_special_bessel_y_fill',  'fill' ],
    [ 'bessel_i_fill',  'rm_special_bessel_i_fill',  'fill' ],
    [ 'bessel_ie_fill', 'rm_special_bessel_ie_fill', 'fill' ],
    [ 'bessel_k_fill',  'rm_special_bessel_k_fill',  'fill' ],
    [ 'bessel_ke_fill', 'rm_special_bessel_ke_fill', 'fill' ],
);

my %no_propagate
    = map { $_->[0] => 1 } grep { $_->[0] =~ /\A(?:airy|bessel|spherical_bessel)/xms } @functions;

$no_propagate{$_} = 1
    for (
    qw(cos_integral_cin fresnel_f fresnel_g hardy_z gram_point
    riemann_siegel_theta sin_integral_si stieltjes_gamma trig_integral_f trig_integral_g
    voigt_profile voigt_profile_dx voigt_profile_dsigma voigt_profile_dgamma
    wright_omega wright_omega_prime zeta_zero),
    map {
        ( "lambert_$_", "lambert_${_}_prime", "lambert_${_}_branch", "lambert_${_}_prime_branch" )
    } qw(w0 wm1)
    );

# Measured calls: reached only after the plain path found a reference argument.
my %exact_count = ( binomial_cdf => 2, expint_en => 1, polygamma => 1 );

sub _invalid {
    my ( $field, $reason ) = @_;
    return Math::RiceMath::Special::Error::InvalidInput->throw(
        status    => 1,
        kind      => 1,
        kind_name => 'invalid_input',
        field     => $field,
        reason    => $reason,
        message   => "invalid_input: $field $reason",
    );
}

sub _record {
    my ($argument) = @_;
    return ( $argument, 0 ) if !ref $argument;
    my $class = blessed $argument;
    if (( defined $class && $class =~ /Uncertain/xms )
        || ( ref $argument eq 'HASH'
            && ( exists $argument->{gradient} || exists $argument->{correlation} ) )
        )
    {
        _invalid( 'value',
            'a RiceMath Uncertain object would lose its correlations; pass { value => ..., std_dev => ... }'
        );
    }
    if (   ref $argument ne 'HASH'
        || !looks_like_number( $argument->{value} // q{} )
        || !defined $argument->{std_dev} )
    {
        _invalid( 'value', 'expected a number or a { value => ..., std_dev => ... } record' );
    }
    return ( $argument->{value}, $argument->{std_dev} );
}

sub _measured {    ## no critic (Subroutines::ProhibitManyArgs) -- Internal call from the generated public function.
    my ( $public, $symbol, $suffix, $type, $arguments, $types, $given ) = @_;
    require FFI::Platypus::Buffer;
    my $base = $public;
    $base =~ s/_f32\z//xms;
    my $exact = $exact_count{$base} // 0;
    my $code  = $type eq 'float' ? 'f' : 'd';
    my @names = @{$arguments};
    my ( @values, @deviations );

    for my $k ( 0 .. $#names ) {
        my ( $value, $deviation ) = _record( $given->[$k] );
        if (   !looks_like_number($deviation)
            || $deviation != $deviation
            || $deviation < 0
            || $deviation == 9**9**9 )
        {
            _invalid( 'std_dev', "$names[$k] must be finite and at least 0" );
        }
        _invalid( 'std_dev', "$names[$k] must be 0 for this input" )
            if $k < $exact && $deviation != 0;
        push @values,     $value;
        push @deviations, $deviation;
    }
    my @leading       = @values[ 0 .. $exact - 1 ];
    my @measured      = $exact ? @values[ $exact .. $#values ]     : @values;
    my @spread        = $exact ? @deviations[ $exact .. $#values ] : @deviations;
    my @mnames        = $exact ? @names[ $exact .. $#names ]       : @names;
    my $count         = scalar @measured;
    my $input         = pack( "${code}*", map { ( $measured[$_], $spread[$_] ) } 0 .. $#measured );
    my $out           = pack( "${code}${code}l", 0, 0, 0 );
    my $gradient      = pack( "${code}*", (0) x $count );
    my @leading_types = map { $_ // $type } @{ $types // [] };
    @leading_types = ($type) x $exact if !@leading_types;
    my $function
        = Math::RiceMath::Special::FFI::instance()->function( $symbol . '_propagate' . $suffix,
        [ @leading_types[ 0 .. $exact - 1 ], ('opaque') x 4, 'detail' ], 'sint32' );
    my $detail             = Math::RiceMath::Special::FFI::Detail->new;
    my ($input_pointer)    = FFI::Platypus::Buffer::scalar_to_buffer($input);
    my ($out_pointer)      = FFI::Platypus::Buffer::scalar_to_buffer($out);
    my ($gradient_pointer) = FFI::Platypus::Buffer::scalar_to_buffer($gradient);
    my $status = $function->call( @leading, $input_pointer, undef, $out_pointer, $gradient_pointer,
        $detail );
    die Math::RiceMath::Special::Error->from_detail($detail) if $status;
    my ( $result, $std_dev, $note ) = unpack "${code}${code}l", $out;

    if ( ( $note & 255 ) == 1 ) {
        my $input_name = $mnames[ ( $note >> 8 ) - 1 ] // q{};
        carp "near_limit: $input_name ($public)";
    }
    my @slope = unpack "${code}*", $gradient;
    return {
        value       => $result,
        std_dev     => $std_dev,
        gradient    => [ ( (0) x $exact ), @slope ],
        unavailable => {},
    };
}

sub _check_index {
    my ( $name, $field, $value ) = @_;
    return if $name ne 'zeta_zero' && $name ne 'stieltjes_gamma';
    _invalid( $field, 'must be an unsigned 32-bit integer' )
        if !looks_like_number( $value // q{} )
        || $value != int $value
        || $value < 0
        || $value > 4_294_967_295;
    return;
}

for my $row (@functions) {
    my ( $name, $symbol, $arguments, $types ) = @{$row};
    for my $precision ( [ q{}, 'double' ], [ '_f32', 'float' ] ) {
        my ( $suffix, $type ) = @{$precision};
        my $function;
        my $public = $name . $suffix;
        push @EXPORT_OK, $public;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Table install.
        *{$public} = sub {
            if ( @_ != @{$arguments} ) {
                Math::RiceMath::Special::Error::InvalidInput->throw(
                    message => "$public requires " . scalar @{$arguments} . ' arguments' );
            }
            for my $argument (@_) {
                if ( ref $argument ) {
                    _invalid( 'value', "$public has no uncertain form" ) if $no_propagate{$name};
                    return _measured( $public, $symbol, $suffix, $type, $arguments, $types, \@_ );
                }
            }
            _check_index( $name, $arguments->[0], $_[0] );
            if ( $types && $types->[0] eq 'sint32' ) {
                _invalid( 'n', 'must be a signed 32-bit integer' )
                    if !looks_like_number( $_[0] // q{} )
                    || $_[0] != int $_[0]
                    || $_[0] < -2_147_483_648
                    || $_[0] > 2_147_483_647;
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

# Pair functions write two separate output values.
sub _install_pairs {
    for my $name (qw(fresnel sin_cos_integral)) {
        for my $precision ( [ q{}, 'double' ], [ '_f32', 'float' ] ) {
            my ( $suffix, $type ) = @{$precision};
            my $public = $name . $suffix;
            my $function;
            push @EXPORT_OK, $public;
            no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Table install.
            *{$public} = sub {
                Math::RiceMath::Special::Error::InvalidInput->throw(
                    message => "$public requires 1 arguments" )
                    if @_ != 1;
                _invalid( 'value', "$public has no uncertain form" ) if ref $_[0];
                $function
                    //= Math::RiceMath::Special::FFI::instance()->function( 'rm_special_' . $public,
                    [ $type, "$type*", "$type*", 'detail' ], 'sint32' );
                my ( $c, $s ) = ( 0, 0 );
                my $detail = Math::RiceMath::Special::FFI::Detail->new;
                my $status = $function->call( $_[0], \$s, \$c, $detail );
                die Math::RiceMath::Special::Error->from_detail($detail) if $status;
                return $name eq 'fresnel' ? ( $c, $s ) : ( $s, $c );
            };
        }

    }

    return;
}
_install_pairs();

sub _list_check {
    my ( $public, $kind, $count, $args ) = @_;
    if ( @{$args} != $count ) {
        Math::RiceMath::Special::Error::InvalidInput->throw(
            message => "$public requires $count arguments" );
    }
    for my $argument ( @{$args} ) {
        _invalid( 'value', "$public has no uncertain form" ) if ref $argument;
    }
    return 4 if $kind eq 'airy';
    my $length = $args->[-1];
    if ( !looks_like_number($length) || $length != int $length || $length < 0 ) {
        _invalid( 'len', 'expected a whole number of 0 or more' );
    }
    return $length;
}

sub _list_function {
    my ( $public, $symbol, $suffix, $type, $kind ) = @_;
    my $count = $kind eq 'fill'  ? 2   : 1;
    my $code  = $type eq 'float' ? 'f' : 'd';
    my $function;
    return sub {
        my $length  = _list_check( $public, $kind, $count, \@_ );
        my @leading = $kind eq 'zeros' ? () : ( $_[0] );
        my @types   = $kind eq 'zeros' ? () : ($type);
        $function //= Math::RiceMath::Special::FFI::instance()->function( $symbol . $suffix,
            [ @types, 'opaque', ( $kind eq 'airy' ? () : ('uint64') ), 'detail' ], 'sint32' );
        require FFI::Platypus::Buffer;
        my $out       = pack( "${code}*", (0) x $length );
        my ($pointer) = FFI::Platypus::Buffer::scalar_to_buffer($out);
        my $detail    = Math::RiceMath::Special::FFI::Detail->new;
        my $status
            = $function->call( @leading, $pointer, ( $kind eq 'airy' ? () : ($length) ), $detail );
        die Math::RiceMath::Special::Error->from_detail($detail) if $status;
        return unpack "${code}*", $out;
    };
}

sub _install_list_function {
    my ($row) = @_;
    my ( $name, $symbol, $kind ) = @{$row};
    for my $precision ( [ q{}, 'double' ], [ '_f32', 'float' ] ) {
        my ( $suffix, $type ) = @{$precision};
        my $public = $name . $suffix;
        push @EXPORT_OK, $public;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Table install.
        *{$public} = _list_function( $public, $symbol, $suffix, $type, $kind );
    }
    return;
}

_install_list_function($_) for @list_functions;
1;
__END__


=head1 NAME

Math::RiceMath::Special - Real special functions for science and statistics

=head1 VERSION

Version v0.1.2.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Special qw(gamma erf);
    printf "gamma(4.5) = %.10g; erf(0.5) = %.10g\n", gamma(4.5), erf(0.5);

=head1 DESCRIPTION

Real gamma, beta, error, probability, exponential integral, zeta, and dilogarithm functions. Calls the verified Rust core through the C shared library C<ricemath-special-capi> via L<FFI::Platypus>. Get binaries from L<https://github.com/ricemath/ricemath-special/releases> or set C<RICEMATH_SPECIAL_LIB>.

=head1 INSTALLATION

Install the prebuilt C shared library from L<https://github.com/ricemath/ricemath-special/releases>. Set C<RICEMATH_SPECIAL_LIB> to its file path. Then run C<cpanm Math::RiceMath::Special>. Requires Perl 5.20 or later and FFI::Platypus 2.00 or later.

=head1 EXPORTS

Nothing is exported by default. Import names from C<@EXPORT_OK>: C<use Math::RiceMath::Special qw(gamma erf_f32);>.

=head1 FUNCTIONS

Each call returns one Perl numeric scalar. Base names use double precision. For single precision, append C<_f32> to the name in each call and example. Both forms have the same domains and errors. All inputs and results have no unit. Logarithms are natural. Wrong argument counts throw C<InvalidInput>. Error names below are subclasses of L<Math::RiceMath::Special::Error>. See L</ERRORS> for library and C boundary failures.

=head2 beta

Gives the beta function. It tells you how two shapes C<a> and C<b> combine. Use it as the scale factor of the beta distribution. Call: C<my $result = beta($a, $b);> Inputs: C<a>: It must be finite and greater than 0. C<b>: It must be finite and greater than 0. Result: One number. It has no unit. The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b). Errors: C<InvalidInput>: C<a> or C<b> is not finite or not above 0. C<NoValue>: The result is larger than the biggest number of the type. Example: C<printf "%.10g\n", beta(2, 3);>

=head2 beta_f32

Single precision form of L</beta>. C<my $result = beta_f32($a, $b);> Same domains and errors. C<printf "%.10g\n", beta_f32(2, 3);> C<beta_f32($x)>.

=head2 ln_beta

Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store. Call: C<my $result = ln_beta($a, $b);> Inputs: C<a>: It must be finite and greater than 0. C<b>: It must be finite and greater than 0. Result: One number. It has no unit. The value of ln(beta(a, b)). Errors: C<InvalidInput>: C<a> or C<b> is not finite or not above 0. C<NoValue>: The result is not finite in the type. Example: C<printf "%.10g\n", ln_beta(2, 3);>

=head2 ln_beta_f32

Single precision form of L</ln_beta>. C<my $result = ln_beta_f32($a, $b);> Same domains and errors. C<printf "%.10g\n", ln_beta_f32(2, 3);> C<ln_beta_f32($x)>.

=head2 beta_inc_inv

Answers this question: which C<x> gives C<beta_inc(a, b, x) = p>? Use it to find a limit for a given chance. Call: C<my $result = beta_inc_inv($a, $b, $p);> Inputs: C<a>: It must be finite and greater than 0. C<b>: It must be finite and greater than 0. C<p>: It must be finite and from 0 to 1. Do not use percent. Result: One number. It has no unit. The C<x> from 0 to 1 with C<beta_inc(a, b, x) = p>. It is 0 for C<p = 0> and 1 for C<p = 1>. Errors: C<InvalidInput>: C<a>, C<b> or C<p> is not valid. C<NoConvergence>: The solver does not converge. C<NoValue>: A step has no finite value. Example: C<printf "%.10g\n", beta_inc_inv(2, 3, 0.5248);>

=head2 beta_inc_inv_f32

Single precision form of L</beta_inc_inv>. C<my $result = beta_inc_inv_f32($a, $b, $p);> Same domains and errors. C<printf "%.10g\n", beta_inc_inv_f32(2, 3, 0.5248);> C<beta_inc_inv_f32($x)>.

=head2 erf

Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems. Call: C<my $result = erf($x);> Inputs: C<x>: It must be finite. Result: One number. It has no unit. A value from -1 to 1. It is 0 at C<x = 0>. Errors: C<InvalidInput>: C<x> is not finite. Example: C<printf "%.10g\n", erf(0.5);>

=head2 erf_f32

Single precision form of L</erf>. C<my $result = erf_f32($x);> Same domains and errors. C<printf "%.10g\n", erf_f32(0.5);> C<erf_f32($x)>.

=head2 erfc

Gives 1 minus the error function. Use it when C<x> is large and you need the small tail value with full accuracy. A direct C<1 - erf(x)> would lose all digits. Call: C<my $result = erfc($x);> Inputs: C<x>: It must be finite. Result: One number. It has no unit. A value from 0 to 2. Errors: C<InvalidInput>: C<x> is not finite. Example: C<printf "%.10g\n", erfc(0.5);>

=head2 erfc_f32

Single precision form of L</erfc>. C<my $result = erfc_f32($x);> Same domains and errors. C<printf "%.10g\n", erfc_f32(0.5);> C<erfc_f32($x)>.

=head2 erf_inv

Answers this question: which C<x> gives C<erf(x) = p>? Use it to turn a chance into a distance from the mean. Call: C<my $result = erf_inv($p);> Inputs: C<p>: It must be finite and from -1 to 1. Result: One number. It has no unit. The C<x> with C<erf(x) = p>. Errors: C<InvalidInput>: C<p> is not finite or is outside -1 to 1. C<NoValue>: C<p> is -1 or 1. C<NoConvergence>: The solver does not stop within 100 steps. Example: C<printf "%.10g\n", erf_inv(0.5);>

=head2 erf_inv_f32

Single precision form of L</erf_inv>. C<my $result = erf_inv_f32($p);> Same domains and errors. C<printf "%.10g\n", erf_inv_f32(0.5);> C<erf_inv_f32($x)>.

=head2 erfc_inv

Answers this question: which C<x> gives C<erfc(x) = q>? Use it when C<q> is a small tail chance that you know with full accuracy. Call: C<my $result = erfc_inv($q);> Inputs: C<q>: It must be finite and from 0 to 2. Result: One number. It has no unit. The C<x> with C<erfc(x) = q>. Errors: C<InvalidInput>: C<q> is not finite or is outside 0 to 2. C<NoValue>: C<q> is 0 or 2. C<NoConvergence>: The solver does not stop within 100 steps. Example: C<printf "%.10g\n", erfc_inv(0.5);>

=head2 erfc_inv_f32

Single precision form of L</erfc_inv>. C<my $result = erfc_inv_f32($q);> Same domains and errors. C<printf "%.10g\n", erfc_inv_f32(0.5);> C<erfc_inv_f32($x)>.

=head2 normal_quantile

Gives the value C<x> where the standard normal curve has a lower tail of C<p>. Use it to turn a chance into a z-score. Call: C<my $result = normal_quantile($p);> Inputs: C<p>: It must be finite and from 0 to 1. Result: One number. It has no unit. The C<x> with Phi(x) = p. Phi is the standard normal distribution function. Errors: C<InvalidInput>: C<p> is not finite or is outside 0 to 1. C<NoValue>: C<p> is 0 or 1 (the answer is infinite). C<NoConvergence>: The iteration does not converge. Example: C<printf "%.10g\n", normal_quantile(0.975);>

=head2 normal_quantile_f32

Single precision form of L</normal_quantile>. C<my $result = normal_quantile_f32($p);> Same domains and errors. C<printf "%.10g\n", normal_quantile_f32(0.975);> C<normal_quantile_f32($x)>.

=head2 normal_quantile_upper

Gives the value C<x> where the standard normal curve has an upper tail of C<q>. Use it for one-sided limits from a small chance. Call: C<my $result = normal_quantile_upper($q);> Inputs: C<q>: It must be finite and from 0 to 1. Result: One number. It has no unit. The C<x> with 1 - Phi(x) = q. Errors: C<InvalidInput>: C<q> is not finite or is outside 0 to 1. C<NoValue>: C<q> is 0 or 1. C<NoConvergence>: The iteration does not converge. Example: C<printf "%.10g\n", normal_quantile_upper(0.025);>

=head2 normal_quantile_upper_f32

Single precision form of L</normal_quantile_upper>. C<my $result = normal_quantile_upper_f32($q);> Same domains and errors. C<printf "%.10g\n", normal_quantile_upper_f32(0.025);> C<normal_quantile_upper_f32($x)>.

=head2 ln_normal_quantile

Gives the value C<x> where the natural logarithm of the lower tail of the standard normal curve is C<ln_p>. Use it when the chance is too small to store. Call: C<my $result = ln_normal_quantile($ln_p);> Inputs: C<ln_p>: It must be finite and not positive. Result: One number. It has no unit. The C<x> with ln(Phi(x)) = ln_p. Errors: C<InvalidInput>: C<ln_p> is not finite or is positive. C<NoValue>: C<ln_p> is 0. C<NoConvergence>: The iteration does not converge. Example: C<printf "%.10g\n", ln_normal_quantile(-0.05);>

=head2 ln_normal_quantile_f32

Single precision form of L</ln_normal_quantile>. C<my $result = ln_normal_quantile_f32($ln_p);> Same domains and errors. C<printf "%.10g\n", ln_normal_quantile_f32(-0.05);> C<ln_normal_quantile_f32($x)>.

=head2 erfcx

Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when C<erfc(x)> is too small to store but you still need a number. Call: C<my $result = erfcx($x);> Inputs: C<x>: It must be finite. Result: One number. It has no unit. A positive value. It is 1 at C<x = 0>. Errors: C<InvalidInput>: C<x> is not finite. C<NoValue>: The result is larger than the biggest number of the type, for a very negative C<x>. C<NoConvergence>: The continued fraction does not converge. Example: C<printf "%.10g\n", erfcx(2);>

=head2 erfcx_f32

Single precision form of L</erfcx>. C<my $result = erfcx_f32($x);> Same domains and errors. C<printf "%.10g\n", erfcx_f32(2);> C<erfcx_f32($x)>.

=head2 dawson

Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function. Call: C<my $result = dawson($x);> Inputs: C<x>: It must be finite. Result: One number. It has no unit. The value of Dawson's integral. It is odd: the result for C<-x> is the negative of the result for C<x>. Errors: C<InvalidInput>: C<x> is not finite. Example: C<printf "%.10g\n", dawson(1);>

=head2 dawson_f32

Single precision form of L</dawson>. C<my $result = dawson_f32($x);> Same domains and errors. C<printf "%.10g\n", dawson_f32(1);> C<dawson_f32($x)>.

=head2 erfi

Gives the imaginary error function, erfi(x) = 2 exp(x^2) Dawson(x) / sqrt(pi). It grows fast with C<x>. Call: C<my $result = erfi($x);> Inputs: C<x>: It must be finite. Result: One number. It has no unit. The value of erfi at C<x>. Errors: C<InvalidInput>: C<x> is not finite. C<NoValue>: The result is larger than the biggest number of the type. Example: C<printf "%.10g\n", erfi(1);>

=head2 erfi_f32

Single precision form of L</erfi>. C<my $result = erfi_f32($x);> Same domains and errors. C<printf "%.10g\n", erfi_f32(1);> C<erfi_f32($x)>.

=head2 ln_erfc

Gives the natural logarithm of erfc(x). It keeps the answer exact for large C<x>, where erfc is too small to store. Call: C<my $result = ln_erfc($x);> Inputs: C<x>: It must not be NaN and not minus infinity. Result: One number. It has no unit. The value of ln(erfc(x)). Errors: C<InvalidInput>: C<x> is NaN or minus infinity. C<NoValue>: C<x> is plus infinity or the result overflows. C<NoConvergence>: The iteration does not converge. Example: C<printf "%.10g\n", ln_erfc(3);>

=head2 ln_erfc_f32

Single precision form of L</ln_erfc>. C<my $result = ln_erfc_f32($x);> Same domains and errors. C<printf "%.10g\n", ln_erfc_f32(3);> C<ln_erfc_f32($x)>.

=head2 normal_cdf

Gives the chance that a standard normal random value is at most C<x>. Use it for z-score tests. Call: C<my $result = normal_cdf($x);> Inputs: C<x>: It must be finite. Result: One number. It has no unit. A value from 0 to 1: Phi(x) = erfc(-x / sqrt(2)) / 2. Errors: C<InvalidInput>: C<x> is not finite. C<NoConvergence>: The iteration does not converge. Example: C<printf "%.10g\n", normal_cdf(1.96);>

=head2 normal_cdf_f32

Single precision form of L</normal_cdf>. C<my $result = normal_cdf_f32($x);> Same domains and errors. C<printf "%.10g\n", normal_cdf_f32(1.96);> C<normal_cdf_f32($x)>.

=head2 ln_normal_cdf

Gives the natural logarithm of the standard normal distribution function. Use it when the chance is too small to store. Call: C<my $result = ln_normal_cdf($x);> Inputs: C<x>: It must be finite. Result: One number. It has no unit. The value of ln(Phi(x)). Errors: C<InvalidInput>: C<x> is not finite. C<NoValue>: The result overflows. C<NoConvergence>: The iteration does not converge. Example: C<printf "%.10g\n", ln_normal_cdf(-10);>

=head2 ln_normal_cdf_f32

Single precision form of L</ln_normal_cdf>. C<my $result = ln_normal_cdf_f32($x);> Same domains and errors. C<printf "%.10g\n", ln_normal_cdf_f32(-10);> C<ln_normal_cdf_f32($x)>.

=head2 gamma

Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number. Call: C<my $result = gamma($x);> Inputs: C<x>: It must be finite (not NaN and not infinite). Result: One number. It has no unit. The value of gamma at C<x>. It is negative for some negative C<x>. Errors: C<InvalidInput>: C<x> is not finite. C<NoValue>: C<x> is 0 or a negative whole number. Example: C<printf "%.10g\n", gamma(5);>

=head2 gamma_f32

Single precision form of L</gamma>. C<my $result = gamma_f32($x);> Same domains and errors. C<printf "%.10g\n", gamma_f32(5);> C<gamma_f32($x)>.

=head2 ln_gamma

Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for C<x> of 1000. Call: C<my $result = ln_gamma($x);> Inputs: C<x>: It must be finite. Result: One number. It has no unit. The value of ln(|gamma(x)|). Use C<gamma_sign> to get the sign. Errors: C<InvalidInput>: C<x> is not finite. C<NoValue>: C<x> is 0 or a negative whole number. Example: C<printf "%.10g\n", ln_gamma(1000);>

=head2 ln_gamma_f32

Single precision form of L</ln_gamma>. C<my $result = ln_gamma_f32($x);> Same domains and errors. C<printf "%.10g\n", ln_gamma_f32(1000);> C<ln_gamma_f32($x)>.

=head2 gamma_sign

Tells you if gamma is positive or negative at a point. Use it with C<ln_gamma> when you need the full signed value. Call: C<my $result = gamma_sign($x);> Inputs: C<x>: It must be finite. Result: One number. It has no unit. C<1> if gamma(x) is positive, C<-1> if it is negative. Errors: C<InvalidInput>: C<x> is not finite. C<NoValue>: C<x> is 0 or a negative whole number. Example: C<printf "%.10g\n", gamma_sign(-1.5);>

=head2 gamma_sign_f32

Single precision form of L</gamma_sign>. C<my $result = gamma_sign_f32($x);> Same domains and errors. C<printf "%.10g\n", gamma_sign_f32(-1.5);> C<gamma_sign_f32($x)>.

=head2 gamma_p_inv

Answers this question: which C<x> gives C<gamma_p(a, x) = p>? Use it to find a limit for a given chance. Call: C<my $result = gamma_p_inv($a, $p);> Inputs: C<a>: It must be finite and greater than 0. C<p>: It must be finite and from 0 to 1. Result: One number. It has no unit. The C<x> with C<gamma_p(a, x) = p>. It is 0 when C<p> is 0. Errors: C<InvalidInput>: C<a> or C<p> is not valid. C<NoConvergence>: C<p> is exactly 1 (no value, because the answer is infinite). The solver does not converge. Example: C<printf "%.10g\n", gamma_p_inv(2, 0.5);>

=head2 gamma_p_inv_f32

Single precision form of L</gamma_p_inv>. C<my $result = gamma_p_inv_f32($a, $p);> Same domains and errors. C<printf "%.10g\n", gamma_p_inv_f32(2, 0.5);> C<gamma_p_inv_f32($x)>.

=head2 gamma_q_inv

Answers this question: which C<x> gives C<gamma_q(a, x) = q>? Use it when you know the small upper tail chance, for example a p-value, and need the limit. Call: C<my $result = gamma_q_inv($a, $q);> Inputs: C<a>: It must be finite and greater than 0. C<q>: It must be finite and from 0 to 1. Result: One number. It has no unit. The C<x> with C<gamma_q(a, x) = q>. It is 0 when C<q> is 1. Errors: C<InvalidInput>: C<a> or C<q> is not valid. C<NoConvergence>: C<q> is exactly 0 (no value, because the answer is infinite). The solver does not converge. Example: C<printf "%.10g\n", gamma_q_inv(2, 0.99);>

=head2 gamma_q_inv_f32

Single precision form of L</gamma_q_inv>. C<my $result = gamma_q_inv_f32($a, $q);> Same domains and errors. C<printf "%.10g\n", gamma_q_inv_f32(2, 0.99);> C<gamma_q_inv_f32($x)>.

=head2 gamma_ratio

Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when C<a> and C<b> are large and close to each other. Call: C<my $result = gamma_ratio($a, $b);> Inputs: C<a>: It must be finite and greater than 0. C<b>: It must be finite and greater than 0. Result: One number. It has no unit. The value of gamma(a) / gamma(b). Errors: C<InvalidInput>: C<a> or C<b> is not finite or not above 0. C<NoValue>: The result is larger than the biggest number of the type. Example: C<printf "%.10g\n", gamma_ratio(10.5, 10);>

=head2 gamma_ratio_f32

Single precision form of L</gamma_ratio>. C<my $result = gamma_ratio_f32($a, $b);> Same domains and errors. C<printf "%.10g\n", gamma_ratio_f32(10.5, 10);> C<gamma_ratio_f32($x)>.

=head2 pochhammer

Gives the rising product x times (x + 1) times (x + 2) and so on, for C<n> factors. Use it in series and in counting formulas. The count C<n> does not need to be a whole number. Call: C<my $result = pochhammer($x, $n);> Inputs: C<x>: It must be finite and greater than 0. C<n>: It must be finite and at least 0. Result: One number. It has no unit. The value of gamma(x + n) / gamma(x). Errors: C<InvalidInput>: C<x> is not finite or not above 0. C<InvalidInput>: C<n> is not finite or below 0. C<NoValue>: The result is larger than the biggest number of the type. Example: C<printf "%.10g\n", pochhammer(3, 4);>

=head2 pochhammer_f32

Single precision form of L</pochhammer>. C<my $result = pochhammer_f32($x, $n);> Same domains and errors. C<printf "%.10g\n", pochhammer_f32(3, 4);> C<pochhammer_f32($x)>.

=head2 binomial

Gives the binomial coefficient: the number of ways to choose C<k> items from C<n>. It also works for numbers that are not whole. Call: C<my $result = binomial($n, $k);> Inputs: C<n>: It must be finite and greater than -1. C<k>: It must be finite and greater than -1, and n - k must be greater than -1. Result: One number. It has no unit. The value of C(n, k). Errors: C<InvalidInput>: C<n> or C<k> is not finite or is out of range. C<NoValue>: The result is larger than the biggest number of the type. Example: C<printf "%.10g\n", binomial(5, 2);>

=head2 binomial_f32

Single precision form of L</binomial>. C<my $result = binomial_f32($n, $k);> Same domains and errors. C<printf "%.10g\n", binomial_f32(5, 2);> C<binomial_f32($x)>.

=head2 ln_binomial

Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too big to store. Call: C<my $result = ln_binomial($n, $k);> Inputs: C<n>: It must be finite and greater than -1. C<k>: It must be finite and greater than -1, and n - k must be greater than -1. Result: One number. It has no unit. The value of ln C(n, k). It is exactly 0 at the ends. Errors: C<InvalidInput>: C<n> or C<k> is not finite or is out of range. C<NoValue>: The result is not finite. Example: C<printf "%.10g\n", ln_binomial(50, 25);>

=head2 ln_binomial_f32

Single precision form of L</ln_binomial>. C<my $result = ln_binomial_f32($n, $k);> Same domains and errors. C<printf "%.10g\n", ln_binomial_f32(50, 25);> C<ln_binomial_f32($x)>.

=head2 ln_pochhammer

Gives the natural logarithm of the rising factorial (x)_n. Use it when (x)_n is too big to store. Call: C<my $result = ln_pochhammer($x, $n);> Inputs: C<x>: It must be finite and greater than 0. C<n>: It must be finite and not negative. It need not be whole. Result: One number. It has no unit. The value of ln Gamma(x + n) - ln Gamma(x). It is 0 for C<n> = 0. Errors: C<InvalidInput>: C<x> or C<n> is not valid. C<NoValue>: The result is not finite. Example: C<printf "%.10g\n", ln_pochhammer(3, 4);>

=head2 ln_pochhammer_f32

Single precision form of L</ln_pochhammer>. C<my $result = ln_pochhammer_f32($x, $n);> Same domains and errors. C<printf "%.10g\n", ln_pochhammer_f32(3, 4);> C<ln_pochhammer_f32($x)>.

=head2 beta_inc

Gives the chance that a beta-distributed random value is at most C<x>. Use it for rates and fractions, and for the t, F and binomial tests. Call: C<my $result = beta_inc($a, $b, $x);> Inputs: C<a>: It must be finite and greater than 0. C<b>: It must be finite and greater than 0. C<x>: It must be finite and from 0 to 1. Result: One number. It has no unit. A value from 0 to 1 (the regularized incomplete beta function). It is 0 at C<x = 0> and 1 at C<x = 1>. Errors: C<InvalidInput>: C<a>, C<b> or C<x> is not valid. C<NoConvergence>: The continued fraction does not converge. C<NoValue>: The result is not finite. Example: C<printf "%.10g\n", beta_inc(2, 3, 0.4);>

=head2 beta_inc_f32

Single precision form of L</beta_inc>. C<my $result = beta_inc_f32($a, $b, $x);> Same domains and errors. C<printf "%.10g\n", beta_inc_f32(2, 3, 0.4);> C<beta_inc_f32($x)>.

=head2 beta_inc_c

Gives the upper tail of the beta distribution: the chance that a beta-distributed value is above C<x>. It preserves small tail values. Call: C<my $result = beta_inc_c($a, $b, $x);> Inputs: C<a>: It must be finite and greater than 0. C<b>: It must be finite and greater than 0. C<x>: It must be finite and from 0 to 1. Result: One number. It has no unit. A value from 0 to 1: 1 - beta_inc(a, b, x). Errors: C<InvalidInput>: C<a>, C<b> or C<x> is not valid. C<NoConvergence>: The continued fraction does not converge. C<NoValue>: The result is not finite. Example: C<printf "%.10g\n", beta_inc_c(2, 3, 0.4);>

=head2 beta_inc_c_f32

Single precision form of L</beta_inc_c>. C<my $result = beta_inc_c_f32($a, $b, $x);> Same domains and errors. C<printf "%.10g\n", beta_inc_c_f32(2, 3, 0.4);> C<beta_inc_c_f32($x)>.

=head2 student_t_cdf

Gives the chance that a Student t random value is at most C<t>. Use it for t-tests. Call: C<my $result = student_t_cdf($df, $t);> Inputs: C<df>: It must be finite and greater than 0. C<t>: It must be finite. Result: One number. It has no unit. A value from 0 to 1. Errors: C<InvalidInput>: C<df> or C<t> is not valid. C<NoConvergence>: The beta function does not converge. C<NoValue>: The result is not finite. Example: C<printf "%.10g\n", student_t_cdf(10, 2.228);>

=head2 student_t_cdf_f32

Single precision form of L</student_t_cdf>. C<my $result = student_t_cdf_f32($df, $t);> Same domains and errors. C<printf "%.10g\n", student_t_cdf_f32(10, 2.228);> C<student_t_cdf_f32($x)>.

=head2 f_cdf

Gives the chance that an F random value is at most C<x>. Use it for F-tests (analysis of variance). Call: C<my $result = f_cdf($d1, $d2, $x);> Inputs: C<d1>: It must be finite and greater than 0. C<d2>: It must be finite and greater than 0. C<x>: It must be finite and not negative. Result: One number. It has no unit. A value from 0 to 1. Errors: C<InvalidInput>: C<d1>, C<d2> or C<x> is not valid. C<NoConvergence>: The beta function does not converge. C<NoValue>: The result is not finite. Example: C<printf "%.10g\n", f_cdf(3, 10, 3.71);>

=head2 f_cdf_f32

Single precision form of L</f_cdf>. C<my $result = f_cdf_f32($d1, $d2, $x);> Same domains and errors. C<printf "%.10g\n", f_cdf_f32(3, 10, 3.71);> C<f_cdf_f32($x)>.

=head2 f_sf

Gives the chance that an F random value is above C<x>. It is the p-value of an F-test and it preserves small tail values. Call: C<my $result = f_sf($d1, $d2, $x);> Inputs: C<d1>: It must be finite and greater than 0. C<d2>: It must be finite and greater than 0. C<x>: It must be finite and not negative. Result: One number. It has no unit. A value from 0 to 1: 1 - f_cdf(d1, d2, x). Errors: C<InvalidInput>: C<d1>, C<d2> or C<x> is not valid. C<NoConvergence>: The beta function does not converge. C<NoValue>: The result is not finite. Example: C<printf "%.10g\n", f_sf(3, 10, 3.71);>

=head2 f_sf_f32

Single precision form of L</f_sf>. C<my $result = f_sf_f32($d1, $d2, $x);> Same domains and errors. C<printf "%.10g\n", f_sf_f32(3, 10, 3.71);> C<f_sf_f32($x)>.

=head2 binomial_cdf

Gives the chance of at most C<k> successes in C<n> tries, when each try succeeds with chance C<p>. Call: C<my $result = binomial_cdf($k, $n, $p);> Inputs: C<k>: It must be a finite whole number. C<n>: It must be a finite whole number, not negative. C<p>: It must be from 0 to 1. Result: One number. It has no unit. A value from 0 to 1. It is 0 below the support and 1 at or above C<n>. Errors: C<InvalidInput>: C<k>, C<n> or C<p> is not valid. C<NoConvergence>: The beta function does not converge. C<NoValue>: The result is not finite. Example: C<printf "%.10g\n", binomial_cdf(3, 10, 0.5);>

=head2 binomial_cdf_f32

Single precision form of L</binomial_cdf>. C<my $result = binomial_cdf_f32($k, $n, $p);> Same domains and errors. C<printf "%.10g\n", binomial_cdf_f32(3, 10, 0.5);> C<binomial_cdf_f32($x)>.

=head2 expint_en

Gives the exponential integral E_n(x): the integral from 1 to infinity of exp(-x t) / t^n. It appears in heat flow and radiation transport. Call: C<my $result = expint_en($n, $x);> Inputs: C<n>: A whole number from 0 to 1000. C<x>: It must be finite and not negative. Result: One number. It has no unit. The value of E_n(x). Errors: C<InvalidInput>: C<n> is more than 1000, or C<x> is not finite or is negative. C<NoValue>: The value has a pole, or the result overflows. C<NoConvergence>: The iteration does not converge. Example: C<printf "%.10g\n", expint_en(2, 1.5);>

=head2 expint_en_f32

Single precision form of L</expint_en>. C<my $result = expint_en_f32($n, $x);> Same domains and errors. C<printf "%.10g\n", expint_en_f32(2, 1.5);> C<expint_en_f32($x)>.

=head2 expint_e1

Gives the exponential integral E_1(x): the integral from C<x> to infinity of exp(-t) / t. Call: C<my $result = expint_e1($x);> Inputs: C<x>: It must be finite and not negative. Result: One number. It has no unit. The value of E_1(x). It is the same as C<expint_en> with C<n> = 1. Errors: C<InvalidInput>: C<x> is not finite or is negative. C<NoValue>: C<x> is 0 (a pole) or the result overflows. C<NoConvergence>: The iteration does not converge. Example: C<printf "%.10g\n", expint_e1(1);>

=head2 expint_e1_f32

Single precision form of L</expint_e1>. C<my $result = expint_e1_f32($x);> Same domains and errors. C<printf "%.10g\n", expint_e1_f32(1);> C<expint_e1_f32($x)>.

=head2 gamma_p

Gives the chance that a gamma-distributed random value is at most C<x>. Use it for waiting times and for the chi-squared test. Call: C<my $result = gamma_p($a, $x);> Inputs: C<a>: It must be finite and greater than 0. C<x>: It must be finite and at least 0. Result: One number. It has no unit. A value from 0 to 1 (the regularized lower incomplete gamma function). Errors: C<InvalidInput>: C<a> is not finite or not above 0. C<InvalidInput>: C<x> is not finite or is negative. C<NoConvergence>: A series or fraction does not converge. C<NoValue>: The tail is not finite. Example: C<printf "%.10g\n", gamma_p(2, 1.5);>

=head2 gamma_p_f32

Single precision form of L</gamma_p>. C<my $result = gamma_p_f32($a, $x);> Same domains and errors. C<printf "%.10g\n", gamma_p_f32(2, 1.5);> C<gamma_p_f32($x)>.

=head2 gamma_q

Gives the chance that a gamma-distributed random value is more than C<x>. Use it when you need the small upper tail with full accuracy, for example a p-value. Call: C<my $result = gamma_q($a, $x);> Inputs: C<a>: It must be finite and greater than 0. C<x>: It must be finite and at least 0. Result: One number. It has no unit. A value from 0 to 1. It is C<1 - gamma_p(a, x)>. Errors: C<InvalidInput>: C<a> is not finite or not above 0. C<InvalidInput>: C<x> is not finite or is negative. C<NoConvergence>: A series or fraction does not converge. C<NoValue>: The tail is not finite. Example: C<printf "%.10g\n", gamma_q(2, 1.5);>

=head2 gamma_q_f32

Single precision form of L</gamma_q>. C<my $result = gamma_q_f32($a, $x);> Same domains and errors. C<printf "%.10g\n", gamma_q_f32(2, 1.5);> C<gamma_q_f32($x)>.

=head2 digamma

Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution. Call: C<my $result = digamma($x);> Inputs: C<x>: It must be finite. Result: One number. It has no unit. The value of digamma at C<x>. Errors: C<InvalidInput>: C<x> is not finite. C<NoValue>: C<x> is 0 or a negative whole number. Example: C<printf "%.10g\n", digamma(1);>

=head2 digamma_f32

Single precision form of L</digamma>. C<my $result = digamma_f32($x);> Same domains and errors. C<printf "%.10g\n", digamma_f32(1);> C<digamma_f32($x)>.

=head2 trigamma

Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model. Call: C<my $result = trigamma($x);> Inputs: C<x>: It must be finite. Result: One number. It has no unit. The value of trigamma at C<x>. It is positive for C<x E<gt> 0>. Errors: C<InvalidInput>: C<x> is not finite. C<NoValue>: C<x> is 0 or a negative whole number. Example: C<printf "%.10g\n", trigamma(1);>

=head2 trigamma_f32

Single precision form of L</trigamma>. C<my $result = trigamma_f32($x);> Same domains and errors. C<printf "%.10g\n", trigamma_f32(1);> C<trigamma_f32($x)>.

=head2 polygamma

Gives the derivative of digamma of order C<n>. Order 0 is digamma and order 1 is trigamma. Call: C<my $result = polygamma($n, $x);> Inputs: C<n>: A whole number from 0 to 64. C<x>: It must be finite. For C<n> above 1 it must be greater than 0. Result: One number. It has no unit. The value of the C<n>-th derivative of digamma at C<x>. Errors: C<InvalidInput>: C<n> is more than 64, or C<x> is not valid. C<NoValue>: C<x> is a pole, or the result overflows. Example: C<printf "%.10g\n", polygamma(2, 1.5);>

=head2 polygamma_f32

Single precision form of L</polygamma>. C<my $result = polygamma_f32($n, $x);> Same domains and errors. C<printf "%.10g\n", polygamma_f32(2, 1.5);> C<polygamma_f32($x)>.

=head2 hurwitz_zeta

Gives the Hurwitz zeta function: the sum of (q + k) to the power -s, for k = 0, 1, 2 and so on. Call: C<my $result = hurwitz_zeta($s, $q);> Inputs: C<s>: It must be finite and greater than 1. C<q>: It must be finite and greater than 0. Result: One number. It has no unit. The value of the sum. Errors: C<InvalidInput>: C<s> or C<q> is not valid. C<NoValue>: The result overflows. Example: C<printf "%.10g\n", hurwitz_zeta(2, 1.5);>

=head2 hurwitz_zeta_f32

Single precision form of L</hurwitz_zeta>. C<my $result = hurwitz_zeta_f32($s, $q);> Same domains and errors. C<printf "%.10g\n", hurwitz_zeta_f32(2, 1.5);> C<hurwitz_zeta_f32($x)>.

=head2 zeta

Gives the Riemann zeta function: the sum of k to the power -s for k = 1, 2, 3 and so on, continued to all real C<s>. Call: C<my $result = zeta($s);> Inputs: C<s>: It must be finite and not equal to 1. Result: One number. It has no unit. The value of zeta at C<s>. Errors: C<InvalidInput>: C<s> is not finite. C<NoValue>: C<s> is 1 (a pole) or the result overflows. Example: C<printf "%.10g\n", zeta(2);>

=head2 zeta_f32

Single precision form of L</zeta>. C<my $result = zeta_f32($s);> Same domains and errors. C<printf "%.10g\n", zeta_f32(2);> C<zeta_f32($x)>.

=head2 Functions not offered in Perl

C<ln_hyp1f1> gives two values (ln|M| and the sign of M) through a buffer of two numbers. This binding has no buffer call for it, so it is not offered here; use C<hyp1f1>, or the C library. The measured (uncertainty) forms of the functions of this part are not offered either.

=head2 hyp1f1

Gives Kummer's function M(a, b, x). Call: C<my $result = hyp1f1($a, $b, $x);> Inputs: C<a>, C<b>, C<x>: finite numbers with no unit; the guaranteed region is in the note of the Rust function. Result: One number. It has no unit. Errors: C<InvalidInput>: an input is outside its region. C<NoValue>: the library cannot reach the stated accuracy at this point (the reason is "not supported") or the result overflows.

=head2 hyp1f1_f32

Single precision form of L</hyp1f1>. C<my $result = hyp1f1_f32($a, $b, $x);> Same domains and errors. C<hyp1f1_f32($x)>.

=head2 hyp1f1_regularized

Gives Kummer's function divided by Gamma(b). Call: C<my $result = hyp1f1_regularized($a, $b, $x);> Inputs: C<a>, C<b>, C<x>: finite numbers with no unit; the guaranteed region is in the note of the Rust function. Result: One number. It has no unit. Errors: C<InvalidInput>: an input is outside its region. C<NoValue>: the library cannot reach the stated accuracy at this point (the reason is "not supported") or the result overflows.

=head2 hyp1f1_regularized_f32

Single precision form of L</hyp1f1_regularized>. C<my $result = hyp1f1_regularized_f32($a, $b, $x);> Same domains and errors. C<hyp1f1_regularized_f32($x)>.

=head2 hyperu

Gives Tricomi's function U(a, b, x). Call: C<my $result = hyperu($a, $b, $x);> Inputs: C<a>, C<b>, C<x>: finite numbers with no unit; the guaranteed region is in the note of the Rust function. Result: One number. It has no unit. Errors: C<InvalidInput>: an input is outside its region. C<NoValue>: the library cannot reach the stated accuracy at this point (the reason is "not supported") or the result overflows.

=head2 hyperu_f32

Single precision form of L</hyperu>. C<my $result = hyperu_f32($a, $b, $x);> Same domains and errors. C<hyperu_f32($x)>.

=head2 hyp2f1

Gives the Gauss hypergeometric function F(a, b; c; x). Call: C<my $result = hyp2f1($a, $b, $c, $x);> Inputs: C<a>, C<b>, C<c>, C<x>: finite numbers with no unit; the guaranteed region is in the note of the Rust function. Result: One number. It has no unit. Errors: C<InvalidInput>: an input is outside its region. C<NoValue>: the library cannot reach the stated accuracy at this point (the reason is "not supported") or the result overflows.

=head2 hyp2f1_f32

Single precision form of L</hyp2f1>. C<my $result = hyp2f1_f32($a, $b, $c, $x);> Same domains and errors. C<hyp2f1_f32($x)>.

=head2 hyp2f1_regularized

Gives the Gauss hypergeometric function divided by Gamma(c). Call: C<my $result = hyp2f1_regularized($a, $b, $c, $x);> Inputs: C<a>, C<b>, C<c>, C<x>: finite numbers with no unit; the guaranteed region is in the note of the Rust function. Result: One number. It has no unit. Errors: C<InvalidInput>: an input is outside its region. C<NoValue>: the library cannot reach the stated accuracy at this point (the reason is "not supported") or the result overflows.

=head2 hyp2f1_regularized_f32

Single precision form of L</hyp2f1_regularized>. C<my $result = hyp2f1_regularized_f32($a, $b, $c, $x);> Same domains and errors. C<hyp2f1_regularized_f32($x)>.

=head2 polylog

Gives the polylogarithm Li_s(x). Call: C<my $result = polylog($s, $x);> Inputs: C<s>, C<x>: finite numbers with no unit; the guaranteed region is in the note of the Rust function. Result: One number. It has no unit. Errors: C<InvalidInput>: an input is outside its region. C<NoValue>: the library cannot reach the stated accuracy at this point (the reason is "not supported") or the result overflows.

=head2 polylog_f32

Single precision form of L</polylog>. C<my $result = polylog_f32($s, $x);> Same domains and errors. C<polylog_f32($x)>.

=head2 fermi_dirac

Gives the Fermi-Dirac integral F_s(x), with the factor 1/Gamma(s+1). Call: C<my $result = fermi_dirac($s, $x);> Inputs: C<s>, C<x>: finite numbers with no unit; the guaranteed region is in the note of the Rust function. Result: One number. It has no unit. Errors: C<InvalidInput>: an input is outside its region. C<NoValue>: the library cannot reach the stated accuracy at this point (the reason is "not supported") or the result overflows.

=head2 fermi_dirac_f32

Single precision form of L</fermi_dirac>. C<my $result = fermi_dirac_f32($s, $x);> Same domains and errors. C<fermi_dirac_f32($x)>.

=head2 fermi_dirac_minus_half

Gives the Fermi-Dirac integral of order -1/2. Call: C<my $result = fermi_dirac_minus_half($x);> Inputs: C<x>: finite numbers with no unit; the guaranteed region is in the note of the Rust function. Result: One number. It has no unit. Errors: C<InvalidInput>: an input is outside its region. C<NoValue>: the library cannot reach the stated accuracy at this point (the reason is "not supported") or the result overflows.

=head2 fermi_dirac_minus_half_f32

Single precision form of L</fermi_dirac_minus_half>. C<my $result = fermi_dirac_minus_half_f32($x);> Same domains and errors. C<fermi_dirac_minus_half_f32($x)>.

=head2 fermi_dirac_half

Gives the Fermi-Dirac integral of order 1/2. Call: C<my $result = fermi_dirac_half($x);> Inputs: C<x>: finite numbers with no unit; the guaranteed region is in the note of the Rust function. Result: One number. It has no unit. Errors: C<InvalidInput>: an input is outside its region. C<NoValue>: the library cannot reach the stated accuracy at this point (the reason is "not supported") or the result overflows.

=head2 fermi_dirac_half_f32

Single precision form of L</fermi_dirac_half>. C<my $result = fermi_dirac_half_f32($x);> Same domains and errors. C<fermi_dirac_half_f32($x)>.

=head2 fermi_dirac_three_halves

Gives the Fermi-Dirac integral of order 3/2. Call: C<my $result = fermi_dirac_three_halves($x);> Inputs: C<x>: finite numbers with no unit; the guaranteed region is in the note of the Rust function. Result: One number. It has no unit. Errors: C<InvalidInput>: an input is outside its region. C<NoValue>: the library cannot reach the stated accuracy at this point (the reason is "not supported") or the result overflows.

=head2 fermi_dirac_three_halves_f32

Single precision form of L</fermi_dirac_three_halves>. C<my $result = fermi_dirac_three_halves_f32($x);> Same domains and errors. C<fermi_dirac_three_halves_f32($x)>.

=head2 bose_einstein

Gives the Bose-Einstein integral G_s(x). Call: C<my $result = bose_einstein($s, $x);> Inputs: C<s>, C<x>: finite numbers with no unit; the guaranteed region is in the note of the Rust function. Result: One number. It has no unit. Errors: C<InvalidInput>: an input is outside its region. C<NoValue>: the library cannot reach the stated accuracy at this point (the reason is "not supported") or the result overflows.

=head2 bose_einstein_f32

Single precision form of L</bose_einstein>. C<my $result = bose_einstein_f32($s, $x);> Same domains and errors. C<bose_einstein_f32($x)>.

=head2 zetac

Gives zeta(s) - 1. It preserves small values for large C<s>. Call: C<my $result = zetac($s);> Inputs: C<s>: It must be finite and not equal to 1. Result: One number. It has no unit. The value of zeta(s) - 1. Errors: C<InvalidInput>: C<s> is not finite. C<NoValue>: C<s> is 1 (a pole) or the result overflows. Example: C<printf "%.10g\n", zetac(2);>

=head2 zetac_f32

Single precision form of L</zetac>. C<my $result = zetac_f32($s);> Same domains and errors. C<printf "%.10g\n", zetac_f32(2);> C<zetac_f32($x)>.

=head2 dilog

Gives the dilogarithm Li_2(x): the integral of -ln(1 - t) / t from 0 to C<x>. Call: C<my $result = dilog($x);> Inputs: C<x>: It must be finite and not greater than 1. Result: One number. It has no unit. The value of Li_2(x). Errors: C<InvalidInput>: C<x> is not finite or is greater than 1. C<NoValue>: The result overflows. Example: C<printf "%.10g\n", dilog(0.5);>

=head2 dilog_f32

Single precision form of L</dilog>. C<my $result = dilog_f32($x);> Same domains and errors. C<printf "%.10g\n", dilog_f32(0.5);> C<dilog_f32($x)>.

=head2 dirichlet_eta

Gives the Dirichlet eta function: the alternating sum of k to the power -s. It equals (1 - 2^(1 - s)) zeta(s). Call: C<my $result = dirichlet_eta($s);> Inputs: C<s>: It must be finite. Result: One number. It has no unit. The value of eta at C<s>. At C<s> = 1 it is ln(2). Errors: C<InvalidInput>: C<s> is not finite. C<NoValue>: The factor or the result overflows. Example: C<printf "%.10g\n", dirichlet_eta(2);>

=head2 dirichlet_eta_f32

Single precision form of L</dirichlet_eta>. C<my $result = dirichlet_eta_f32($s);> Same domains and errors. C<printf "%.10g\n", dirichlet_eta_f32(2);> C<dirichlet_eta_f32($x)>.

=head2 struve_h0

The Struve function H0, odd in C<x>. Call: C<my $result = struve_h0($x);> C<x> must be finite, else C<InvalidInput>. Example: C<printf "%.10g\n", struve_h0(0);>

=head2 struve_h0_f32

Single precision form of L</struve_h0>. C<my $result = struve_h0_f32($x);> Same domains and errors. C<struve_h0_f32($x)>.

=head2 struve_h1

The Struve function H1, even in C<x>. Call: C<my $result = struve_h1($x);> C<x> must be finite, else C<InvalidInput>. Example: C<printf "%.10g\n", struve_h1(0);>

=head2 struve_h1_f32

Single precision form of L</struve_h1>. C<my $result = struve_h1_f32($x);> Same domains and errors. C<struve_h1_f32($x)>.

=head2 struve_l0

The modified Struve function L0, odd in C<x>. Overflow is C<NoValue>. Call: C<my $result = struve_l0($x);> C<x> must be finite, else C<InvalidInput>. Example: C<printf "%.10g\n", struve_l0(0);>

=head2 struve_l0_f32

Single precision form of L</struve_l0>. C<my $result = struve_l0_f32($x);> Same domains and errors. C<struve_l0_f32($x)>.

=head2 struve_l1

The modified Struve function L1, even in C<x>. Overflow is C<NoValue>. Call: C<my $result = struve_l1($x);> C<x> must be finite, else C<InvalidInput>. Example: C<printf "%.10g\n", struve_l1(0);>

=head2 struve_l1_f32

Single precision form of L</struve_l1>. C<my $result = struve_l1_f32($x);> Same domains and errors. C<struve_l1_f32($x)>.

=head2 airy_ai

Gives the function C<airy_ai> of the Airy or Bessel family at C<x>. Call: C<my $result = airy_ai($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", airy_ai(1);>

=head2 airy_ai_f32

Single precision form of L</airy_ai>. C<my $result = airy_ai_f32($x);> Same domains and errors. C<printf "%.10g\n", airy_ai_f32(1);> C<airy_ai_f32($x)>.

=head2 airy_aip

Gives the function C<airy_aip> of the Airy or Bessel family at C<x>. Call: C<my $result = airy_aip($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", airy_aip(1);>

=head2 airy_aip_f32

Single precision form of L</airy_aip>. C<my $result = airy_aip_f32($x);> Same domains and errors. C<printf "%.10g\n", airy_aip_f32(1);> C<airy_aip_f32($x)>.

=head2 airy_bi

Gives the function C<airy_bi> of the Airy or Bessel family at C<x>. Call: C<my $result = airy_bi($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", airy_bi(1);>

=head2 airy_bi_f32

Single precision form of L</airy_bi>. C<my $result = airy_bi_f32($x);> Same domains and errors. C<printf "%.10g\n", airy_bi_f32(1);> C<airy_bi_f32($x)>.

=head2 airy_bip

Gives the function C<airy_bip> of the Airy or Bessel family at C<x>. Call: C<my $result = airy_bip($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", airy_bip(1);>

=head2 airy_bip_f32

Single precision form of L</airy_bip>. C<my $result = airy_bip_f32($x);> Same domains and errors. C<printf "%.10g\n", airy_bip_f32(1);> C<airy_bip_f32($x)>.

=head2 airy_aie

Gives the function C<airy_aie> of the Airy or Bessel family at C<x>. Call: C<my $result = airy_aie($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", airy_aie(1);>

=head2 airy_aie_f32

Single precision form of L</airy_aie>. C<my $result = airy_aie_f32($x);> Same domains and errors. C<printf "%.10g\n", airy_aie_f32(1);> C<airy_aie_f32($x)>.

=head2 airy_aipe

Gives the function C<airy_aipe> of the Airy or Bessel family at C<x>. Call: C<my $result = airy_aipe($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", airy_aipe(1);>

=head2 airy_aipe_f32

Single precision form of L</airy_aipe>. C<my $result = airy_aipe_f32($x);> Same domains and errors. C<printf "%.10g\n", airy_aipe_f32(1);> C<airy_aipe_f32($x)>.

=head2 airy_bie

Gives the function C<airy_bie> of the Airy or Bessel family at C<x>. Call: C<my $result = airy_bie($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", airy_bie(1);>

=head2 airy_bie_f32

Single precision form of L</airy_bie>. C<my $result = airy_bie_f32($x);> Same domains and errors. C<printf "%.10g\n", airy_bie_f32(1);> C<airy_bie_f32($x)>.

=head2 airy_bipe

Gives the function C<airy_bipe> of the Airy or Bessel family at C<x>. Call: C<my $result = airy_bipe($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", airy_bipe(1);>

=head2 airy_bipe_f32

Single precision form of L</airy_bipe>. C<my $result = airy_bipe_f32($x);> Same domains and errors. C<printf "%.10g\n", airy_bipe_f32(1);> C<airy_bipe_f32($x)>.

=head2 airy

Gives Ai, Ai', Bi and Bi' at C<x>. Call: C<my ($ai, $aip, $bi, $bip) = airy($x);> Inputs: C<x>: a finite number. Result: A list of four numbers with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", airy(1);>

=head2 airy_f32

Single precision form of L</airy>. C<my ($ai, $aip, $bi, $bip) = airy_f32($x);> Same domains and errors. C<printf "%.10g\n", airy_f32(1);> C<airy_f32($x)>.

=head2 airy_scaled

Gives Ai, Ai', Bi and Bi' at C<x> in scaled form. Call: C<my ($ai, $aip, $bi, $bip) = airy_scaled($x);> Inputs: C<x>: a finite number. Result: A list of four numbers with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", airy_scaled(1);>

=head2 airy_scaled_f32

Single precision form of L</airy_scaled>. C<my ($ai, $aip, $bi, $bip) = airy_scaled_f32($x);> Same domains and errors. C<printf "%.10g\n", airy_scaled_f32(1);> C<airy_scaled_f32($x)>.

=head2 airy_ai_zeros

Gives the first C<len> zeros of Ai on the negative axis, in order from 0. Call: C<my @zeros = airy_ai_zeros($len);> Inputs: C<len>: a whole number of 0 or more. Result: A list of C<len> numbers with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", airy_ai_zeros(3);>

=head2 airy_ai_zeros_f32

Single precision form of L</airy_ai_zeros>. C<my @zeros = airy_ai_zeros_f32($len);> Same domains and errors. C<printf "%.10g\n", airy_ai_zeros_f32(3);> C<airy_ai_zeros_f32($x)>.

=head2 airy_aip_zeros

Gives the first C<len> zeros of Ai' on the negative axis, in order from 0. Call: C<my @zeros = airy_aip_zeros($len);> Inputs: C<len>: a whole number of 0 or more. Result: A list of C<len> numbers with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", airy_aip_zeros(3);>

=head2 airy_aip_zeros_f32

Single precision form of L</airy_aip_zeros>. C<my @zeros = airy_aip_zeros_f32($len);> Same domains and errors. C<printf "%.10g\n", airy_aip_zeros_f32(3);> C<airy_aip_zeros_f32($x)>.

=head2 airy_bi_zeros

Gives the first C<len> zeros of Bi on the negative axis, in order from 0. Call: C<my @zeros = airy_bi_zeros($len);> Inputs: C<len>: a whole number of 0 or more. Result: A list of C<len> numbers with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", airy_bi_zeros(3);>

=head2 airy_bi_zeros_f32

Single precision form of L</airy_bi_zeros>. C<my @zeros = airy_bi_zeros_f32($len);> Same domains and errors. C<printf "%.10g\n", airy_bi_zeros_f32(3);> C<airy_bi_zeros_f32($x)>.

=head2 airy_bip_zeros

Gives the first C<len> zeros of Bi' on the negative axis, in order from 0. Call: C<my @zeros = airy_bip_zeros($len);> Inputs: C<len>: a whole number of 0 or more. Result: A list of C<len> numbers with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", airy_bip_zeros(3);>

=head2 airy_bip_zeros_f32

Single precision form of L</airy_bip_zeros>. C<my @zeros = airy_bip_zeros_f32($len);> Same domains and errors. C<printf "%.10g\n", airy_bip_zeros_f32(3);> C<airy_bip_zeros_f32($x)>.

=head2 spherical_bessel_j

Gives the spherical Bessel function j of whole order C<n>. Call: C<my $result = spherical_bessel_j($n, $x);> Inputs: C<n>: a whole number of 0 or more. C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", spherical_bessel_j(1, 1);>

=head2 spherical_bessel_j_f32

Single precision form of L</spherical_bessel_j>. C<my $result = spherical_bessel_j_f32($n, $x);> Same domains and errors. C<printf "%.10g\n", spherical_bessel_j_f32(1, 1);> C<spherical_bessel_j_f32($x)>.

=head2 spherical_bessel_y

Gives the spherical Bessel function y of whole order C<n>. Call: C<my $result = spherical_bessel_y($n, $x);> Inputs: C<n>: a whole number of 0 or more. C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", spherical_bessel_y(1, 1);>

=head2 spherical_bessel_y_f32

Single precision form of L</spherical_bessel_y>. C<my $result = spherical_bessel_y_f32($n, $x);> Same domains and errors. C<printf "%.10g\n", spherical_bessel_y_f32(1, 1);> C<spherical_bessel_y_f32($x)>.

=head2 bessel_j_fill

Gives the orders 0 to C<len - 1> of one Bessel family at one C<x>. Call: C<my @values = bessel_j_fill($x, $len);> Inputs: C<x>: a finite number. C<len>: a whole number of 0 or more. Result: A list of C<len> numbers with no unit. Element C<n> is the function of order C<n>. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_j_fill(0.5, 3);>

=head2 bessel_j_fill_f32

Single precision form of L</bessel_j_fill>. C<my @values = bessel_j_fill_f32($x, $len);> Same domains and errors. C<printf "%.10g\n", bessel_j_fill_f32(0.5, 3);> C<bessel_j_fill_f32($x)>.

=head2 bessel_y_fill

Gives the orders 0 to C<len - 1> of one Bessel family at one C<x>. Call: C<my @values = bessel_y_fill($x, $len);> Inputs: C<x>: a finite number. C<len>: a whole number of 0 or more. Result: A list of C<len> numbers with no unit. Element C<n> is the function of order C<n>. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_y_fill(0.5, 3);>

=head2 bessel_y_fill_f32

Single precision form of L</bessel_y_fill>. C<my @values = bessel_y_fill_f32($x, $len);> Same domains and errors. C<printf "%.10g\n", bessel_y_fill_f32(0.5, 3);> C<bessel_y_fill_f32($x)>.

=head2 bessel_i_fill

Gives the orders 0 to C<len - 1> of one Bessel family at one C<x>. Call: C<my @values = bessel_i_fill($x, $len);> Inputs: C<x>: a finite number. C<len>: a whole number of 0 or more. Result: A list of C<len> numbers with no unit. Element C<n> is the function of order C<n>. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_i_fill(0.5, 3);>

=head2 bessel_i_fill_f32

Single precision form of L</bessel_i_fill>. C<my @values = bessel_i_fill_f32($x, $len);> Same domains and errors. C<printf "%.10g\n", bessel_i_fill_f32(0.5, 3);> C<bessel_i_fill_f32($x)>.

=head2 bessel_ie_fill

Gives the orders 0 to C<len - 1> of one Bessel family at one C<x>. Call: C<my @values = bessel_ie_fill($x, $len);> Inputs: C<x>: a finite number. C<len>: a whole number of 0 or more. Result: A list of C<len> numbers with no unit. Element C<n> is the function of order C<n>. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_ie_fill(0.5, 3);>

=head2 bessel_ie_fill_f32

Single precision form of L</bessel_ie_fill>. C<my @values = bessel_ie_fill_f32($x, $len);> Same domains and errors. C<printf "%.10g\n", bessel_ie_fill_f32(0.5, 3);> C<bessel_ie_fill_f32($x)>.

=head2 bessel_k_fill

Gives the orders 0 to C<len - 1> of one Bessel family at one C<x>. Call: C<my @values = bessel_k_fill($x, $len);> Inputs: C<x>: a finite number. C<len>: a whole number of 0 or more. Result: A list of C<len> numbers with no unit. Element C<n> is the function of order C<n>. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_k_fill(0.5, 3);>

=head2 bessel_k_fill_f32

Single precision form of L</bessel_k_fill>. C<my @values = bessel_k_fill_f32($x, $len);> Same domains and errors. C<printf "%.10g\n", bessel_k_fill_f32(0.5, 3);> C<bessel_k_fill_f32($x)>.

=head2 bessel_ke_fill

Gives the orders 0 to C<len - 1> of one Bessel family at one C<x>. Call: C<my @values = bessel_ke_fill($x, $len);> Inputs: C<x>: a finite number. C<len>: a whole number of 0 or more. Result: A list of C<len> numbers with no unit. Element C<n> is the function of order C<n>. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_ke_fill(0.5, 3);>

=head2 bessel_ke_fill_f32

Single precision form of L</bessel_ke_fill>. C<my @values = bessel_ke_fill_f32($x, $len);> Same domains and errors. C<printf "%.10g\n", bessel_ke_fill_f32(0.5, 3);> C<bessel_ke_fill_f32($x)>.

=head2 bessel_j0

Gives the function C<bessel_j0> of the Airy or Bessel family at C<x>. Call: C<my $result = bessel_j0($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_j0(1);>

=head2 bessel_j0_f32

Single precision form of L</bessel_j0>. C<my $result = bessel_j0_f32($x);> Same domains and errors. C<printf "%.10g\n", bessel_j0_f32(1);> C<bessel_j0_f32($x)>.

=head2 bessel_j1

Gives the function C<bessel_j1> of the Airy or Bessel family at C<x>. Call: C<my $result = bessel_j1($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_j1(1);>

=head2 bessel_j1_f32

Single precision form of L</bessel_j1>. C<my $result = bessel_j1_f32($x);> Same domains and errors. C<printf "%.10g\n", bessel_j1_f32(1);> C<bessel_j1_f32($x)>.

=head2 bessel_y0

Gives the function C<bessel_y0> of the Airy or Bessel family at C<x>. Call: C<my $result = bessel_y0($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_y0(1);>

=head2 bessel_y0_f32

Single precision form of L</bessel_y0>. C<my $result = bessel_y0_f32($x);> Same domains and errors. C<printf "%.10g\n", bessel_y0_f32(1);> C<bessel_y0_f32($x)>.

=head2 bessel_y1

Gives the function C<bessel_y1> of the Airy or Bessel family at C<x>. Call: C<my $result = bessel_y1($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_y1(1);>

=head2 bessel_y1_f32

Single precision form of L</bessel_y1>. C<my $result = bessel_y1_f32($x);> Same domains and errors. C<printf "%.10g\n", bessel_y1_f32(1);> C<bessel_y1_f32($x)>.

=head2 bessel_i0

Gives the function C<bessel_i0> of the Airy or Bessel family at C<x>. Call: C<my $result = bessel_i0($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_i0(1);>

=head2 bessel_i0_f32

Single precision form of L</bessel_i0>. C<my $result = bessel_i0_f32($x);> Same domains and errors. C<printf "%.10g\n", bessel_i0_f32(1);> C<bessel_i0_f32($x)>.

=head2 bessel_i1

Gives the function C<bessel_i1> of the Airy or Bessel family at C<x>. Call: C<my $result = bessel_i1($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_i1(1);>

=head2 bessel_i1_f32

Single precision form of L</bessel_i1>. C<my $result = bessel_i1_f32($x);> Same domains and errors. C<printf "%.10g\n", bessel_i1_f32(1);> C<bessel_i1_f32($x)>.

=head2 bessel_i0e

Gives the function C<bessel_i0e> of the Airy or Bessel family at C<x>. Call: C<my $result = bessel_i0e($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_i0e(1);>

=head2 bessel_i0e_f32

Single precision form of L</bessel_i0e>. C<my $result = bessel_i0e_f32($x);> Same domains and errors. C<printf "%.10g\n", bessel_i0e_f32(1);> C<bessel_i0e_f32($x)>.

=head2 bessel_i1e

Gives the function C<bessel_i1e> of the Airy or Bessel family at C<x>. Call: C<my $result = bessel_i1e($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_i1e(1);>

=head2 bessel_i1e_f32

Single precision form of L</bessel_i1e>. C<my $result = bessel_i1e_f32($x);> Same domains and errors. C<printf "%.10g\n", bessel_i1e_f32(1);> C<bessel_i1e_f32($x)>.

=head2 bessel_k0

Gives the function C<bessel_k0> of the Airy or Bessel family at C<x>. Call: C<my $result = bessel_k0($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_k0(1);>

=head2 bessel_k0_f32

Single precision form of L</bessel_k0>. C<my $result = bessel_k0_f32($x);> Same domains and errors. C<printf "%.10g\n", bessel_k0_f32(1);> C<bessel_k0_f32($x)>.

=head2 bessel_k1

Gives the function C<bessel_k1> of the Airy or Bessel family at C<x>. Call: C<my $result = bessel_k1($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_k1(1);>

=head2 bessel_k1_f32

Single precision form of L</bessel_k1>. C<my $result = bessel_k1_f32($x);> Same domains and errors. C<printf "%.10g\n", bessel_k1_f32(1);> C<bessel_k1_f32($x)>.

=head2 bessel_k0e

Gives the function C<bessel_k0e> of the Airy or Bessel family at C<x>. Call: C<my $result = bessel_k0e($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_k0e(1);>

=head2 bessel_k0e_f32

Single precision form of L</bessel_k0e>. C<my $result = bessel_k0e_f32($x);> Same domains and errors. C<printf "%.10g\n", bessel_k0e_f32(1);> C<bessel_k0e_f32($x)>.

=head2 bessel_k1e

Gives the function C<bessel_k1e> of the Airy or Bessel family at C<x>. Call: C<my $result = bessel_k1e($x);> Inputs: C<x>: a finite number. Result: One number with no unit. Errors: C<InvalidInput>: an input is not valid, or a record with C<std_dev> is passed (these functions have no uncertain form). C<NoValue>: the result is too large. Example: C<printf "%.10g\n", bessel_k1e(1);>

=head2 bessel_k1e_f32

Single precision form of L</bessel_k1e>. C<my $result = bessel_k1e_f32($x);> Same domains and errors. C<printf "%.10g\n", bessel_k1e_f32(1);> C<bessel_k1e_f32($x)>.

=head2 chi2_cdf

Chance that a chi-square value with C<k> degrees of freedom is at most C<x>. Call: C<my $result = chi2_cdf($x, $k);> Inputs: C<x>: value, no unit, finite and at least 0. C<k>: degrees of freedom, no unit, finite and greater than 0. Result: A real number; for a chance, from 0 to 1. Errors: C<InvalidInput>: an input is not valid; the error names the argument. C<NoValue>: the result is not finite. Example: C<printf "%.10g\n", chi2_cdf(2.0, 2.0);>

=head2 chi2_cdf_f32

Single precision form of L</chi2_cdf>. C<my $result = chi2_cdf_f32($x, $k);> Same domains and errors. C<printf "%.10g\n", chi2_cdf_f32(2.0, 2.0);> C<chi2_cdf_f32($x)>.

=head2 chi2_sf

Chance that a chi-square value is above C<x>: the p-value of a chi-square test. Call: C<my $result = chi2_sf($x, $k);> Inputs: C<x>: value, no unit, finite and at least 0. C<k>: degrees of freedom, finite and greater than 0. Result: A real number; for a chance, from 0 to 1. Errors: C<InvalidInput>: an input is not valid; the error names the argument. C<NoValue>: the result is not finite. Example: C<printf "%.10g\n", chi2_sf(100.0, 3.0);>

=head2 chi2_sf_f32

Single precision form of L</chi2_sf>. C<my $result = chi2_sf_f32($x, $k);> Same domains and errors. C<printf "%.10g\n", chi2_sf_f32(100.0, 3.0);> C<chi2_sf_f32($x)>.

=head2 chi_square_quantile

The C<x> where the chi-square chance of at most C<x> is C<p>. Call: C<my $result = chi_square_quantile($p, $k);> Inputs: C<p>: chance from 0 to 1. C<k>: degrees of freedom, finite and greater than 0. Result: A real number; for a chance, from 0 to 1. Errors: C<InvalidInput>: an input is not valid; the error names the argument. C<NoValue>: the result is not finite. Example: C<printf "%.10g\n", chi_square_quantile(0.95, 9.0);>

=head2 chi_square_quantile_f32

Single precision form of L</chi_square_quantile>. C<my $result = chi_square_quantile_f32($p, $k);> Same domains and errors. C<printf "%.10g\n", chi_square_quantile_f32(0.95, 9.0);> C<chi_square_quantile_f32($x)>.

=head2 chi_square_quantile_upper

The C<x> where the chi-square chance of more than C<x> is C<q>: a critical value from a p-value. Call: C<my $result = chi_square_quantile_upper($q, $k);> Inputs: C<q>: upper-tail chance from 0 to 1. C<k>: degrees of freedom, finite and greater than 0. Result: A real number; for a chance, from 0 to 1. Errors: C<InvalidInput>: an input is not valid; the error names the argument. C<NoValue>: the result is not finite. Example: C<printf "%.10g\n", chi_square_quantile_upper(0.05, 9.0);>

=head2 chi_square_quantile_upper_f32

Single precision form of L</chi_square_quantile_upper>. C<my $result = chi_square_quantile_upper_f32($q, $k);> Same domains and errors. C<printf "%.10g\n", chi_square_quantile_upper_f32(0.05, 9.0);> C<chi_square_quantile_upper_f32($x)>.

=head2 poisson_cdf

Chance of at most C<k> events when C<mean> events are expected. Call: C<my $result = poisson_cdf($k, $mean);> Inputs: C<k>: whole number of events, 0 or more. C<mean>: expected count, finite and at least 0. Result: A real number; for a chance, from 0 to 1. Errors: C<InvalidInput>: an input is not valid; the error names the argument. C<NoValue>: the result is not finite. Example: C<printf "%.10g\n", poisson_cdf(3.0, 2.5);>

=head2 poisson_cdf_f32

Single precision form of L</poisson_cdf>. C<my $result = poisson_cdf_f32($k, $mean);> Same domains and errors. C<printf "%.10g\n", poisson_cdf_f32(3.0, 2.5);> C<poisson_cdf_f32($x)>.

=head2 poisson_sf

Chance of more than C<k> events when C<mean> events are expected. Call: C<my $result = poisson_sf($k, $mean);> Inputs: As C<poisson_cdf>. Result: A real number; for a chance, from 0 to 1. Errors: C<InvalidInput>: an input is not valid; the error names the argument. C<NoValue>: the result is not finite. Example: C<printf "%.10g\n", poisson_sf(3.0, 2.5);>

=head2 poisson_sf_f32

Single precision form of L</poisson_sf>. C<my $result = poisson_sf_f32($k, $mean);> Same domains and errors. C<printf "%.10g\n", poisson_sf_f32(3.0, 2.5);> C<poisson_sf_f32($x)>.

=head2 student_t_sf

Chance that a Student t value is above C<t>. Call: C<my $result = student_t_sf($t, $df);> Inputs: C<t>: finite, no unit. C<df>: degrees of freedom, finite and greater than 0. Result: A real number; for a chance, from 0 to 1. Errors: C<InvalidInput>: an input is not valid; the error names the argument. C<NoValue>: the result is not finite. Example: C<printf "%.10g\n", student_t_sf(0.0, 5.0);>

=head2 student_t_sf_f32

Single precision form of L</student_t_sf>. C<my $result = student_t_sf_f32($t, $df);> Same domains and errors. C<printf "%.10g\n", student_t_sf_f32(0.0, 5.0);> C<student_t_sf_f32($x)>.

=head2 student_t_ppf

The C<t> where the chance of at most C<t> is C<p> (the Student t quantile; C<student_t_quantile> of the task text). Call: C<my $result = student_t_ppf($p, $df);> Inputs: C<p>: chance, greater than 0 and less than 1. C<df>: finite and greater than 0. Result: A real number; for a chance, from 0 to 1. Errors: C<InvalidInput>: an input is not valid; the error names the argument. C<NoValue>: the result is not finite. Example: C<printf "%.10g\n", student_t_ppf(0.975, 326.0);>

=head2 student_t_ppf_f32

Single precision form of L</student_t_ppf>. C<my $result = student_t_ppf_f32($p, $df);> Same domains and errors. C<printf "%.10g\n", student_t_ppf_f32(0.975, 326.0);> C<student_t_ppf_f32($x)>.

=head2 student_t_two_sided_quantile

Critical value of a two-sided Student t interval. Call: C<my $result = student_t_two_sided_quantile($confidence, $df);> Inputs: C<confidence>: from 0 to 1. C<df>: finite and greater than 0. Result: A real number; for a chance, from 0 to 1. Errors: C<InvalidInput>: an input is not valid; the error names the argument. C<NoValue>: the result is not finite. Example: C<printf "%.10g\n", student_t_two_sided_quantile(0.95, 326.0);>

=head2 student_t_two_sided_quantile_f32

Single precision form of L</student_t_two_sided_quantile>. C<my $result = student_t_two_sided_quantile_f32($confidence, $df);> Same domains and errors. C<printf "%.10g\n", student_t_two_sided_quantile_f32(0.95, 326.0);> C<student_t_two_sided_quantile_f32($x)>.

=head2 gamma_dist_cdf

Chance that a gamma value is at most C<x>. Call: C<my $result = gamma_dist_cdf($x, $shape, $scale);> Inputs: C<x>: value in the unit of C<scale>, finite and at least 0. C<shape> and C<scale>: finite and greater than 0. Result: A real number; for a chance, from 0 to 1. Errors: C<InvalidInput>: an input is not valid; the error names the argument. C<NoValue>: the result is not finite. Example: C<printf "%.10g\n", gamma_dist_cdf(4.0, 2.0, 3.0);>

=head2 gamma_dist_cdf_f32

Single precision form of L</gamma_dist_cdf>. C<my $result = gamma_dist_cdf_f32($x, $shape, $scale);> Same domains and errors. C<printf "%.10g\n", gamma_dist_cdf_f32(4.0, 2.0, 3.0);> C<gamma_dist_cdf_f32($x)>.

=head2 gamma_dist_sf

Chance that a gamma value is above C<x>. Call: C<my $result = gamma_dist_sf($x, $shape, $scale);> Inputs: As C<gamma_dist_cdf>. Result: A real number; for a chance, from 0 to 1. Errors: C<InvalidInput>: an input is not valid; the error names the argument. C<NoValue>: the result is not finite. Example: C<printf "%.10g\n", gamma_dist_sf(4.0, 2.0, 3.0);>

=head2 gamma_dist_sf_f32

Single precision form of L</gamma_dist_sf>. C<my $result = gamma_dist_sf_f32($x, $shape, $scale);> Same domains and errors. C<printf "%.10g\n", gamma_dist_sf_f32(4.0, 2.0, 3.0);> C<gamma_dist_sf_f32($x)>.

=head2 gamma_dist_quantile

The C<x> where the gamma chance of at most C<x> is C<p>. Call: C<my $result = gamma_dist_quantile($p, $shape, $scale);> Inputs: C<p>: chance from 0 to 1. C<shape> and C<scale>: finite and greater than 0; the result has the unit of C<scale>. Result: A real number; for a chance, from 0 to 1. Errors: C<InvalidInput>: an input is not valid; the error names the argument. C<NoValue>: the result is not finite. Example: C<printf "%.10g\n", gamma_dist_quantile(0.3849400110633042, 2.0, 3.0);>

=head2 gamma_dist_quantile_f32

Single precision form of L</gamma_dist_quantile>. C<my $result = gamma_dist_quantile_f32($p, $shape, $scale);> Same domains and errors. C<printf "%.10g\n", gamma_dist_quantile_f32(0.3849400110633042, 2.0, 3.0);> C<gamma_dist_quantile_f32($x)>.

=head2 f_quantile

The C<x> where the F chance of at most C<x> is C<p>. Call: C<my $result = f_quantile($p, $d1, $d2);> Inputs: C<p>: from 0 to 1. C<d1>, C<d2>: degrees of freedom, finite and greater than 0. Result: A real number; for a chance, from 0 to 1. Errors: C<InvalidInput>: an input is not valid; the error names the argument. C<NoValue>: the result is not finite. Example: C<printf "%.10g\n", f_quantile(0.95, 2.0, 12.0);>

=head2 f_quantile_f32

Single precision form of L</f_quantile>. C<my $result = f_quantile_f32($p, $d1, $d2);> Same domains and errors. C<printf "%.10g\n", f_quantile_f32(0.95, 2.0, 12.0);> C<f_quantile_f32($x)>.

=head2 f_quantile_upper

The C<x> where the F chance of more than C<x> is C<q> (an F critical value). Call: C<my $result = f_quantile_upper($q, $d1, $d2);> Inputs: C<q>: from 0 to 1. C<d1>, C<d2>: finite and greater than 0. Result: A real number; for a chance, from 0 to 1. Errors: C<InvalidInput>: an input is not valid; the error names the argument. C<NoValue>: the result is not finite. Example: C<printf "%.10g\n", f_quantile_upper(0.05, 2.0, 12.0);>

=head2 f_quantile_upper_f32

Single precision form of L</f_quantile_upper>. C<my $result = f_quantile_upper_f32($q, $d1, $d2);> Same domains and errors. C<printf "%.10g\n", f_quantile_upper_f32(0.05, 2.0, 12.0);> C<f_quantile_upper_f32($x)>.

=head2 binomial_sf

Chance of more than C<k> successes in C<n> trials. Call: C<my $result = binomial_sf($k, $n, $p);> Inputs: C<k>, C<n>: whole numbers, C<n> at least 0. C<p>: success chance from 0 to 1. Result: A real number; for a chance, from 0 to 1. Errors: C<InvalidInput>: an input is not valid; the error names the argument. C<NoValue>: the result is not finite. Example: C<printf "%.10g\n", binomial_sf(7.0, 10.0, 0.5);>

=head2 binomial_sf_f32

Single precision form of L</binomial_sf>. C<my $result = binomial_sf_f32($k, $n, $p);> Same domains and errors. C<printf "%.10g\n", binomial_sf_f32(7.0, 10.0, 0.5);> C<binomial_sf_f32($x)>.

=head2 neg_binomial_cdf

Chance of at most C<k> failures before the C<r>-th success. Call: C<my $result = neg_binomial_cdf($k, $r, $p);> Inputs: C<k>: whole number, 0 or more. C<r>: finite and greater than 0. C<p>: success chance from 0 to 1. Result: A real number; for a chance, from 0 to 1. Errors: C<InvalidInput>: an input is not valid; the error names the argument. C<NoValue>: the result is not finite. Example: C<printf "%.10g\n", neg_binomial_cdf(2.0, 3.0, 0.5);>

=head2 neg_binomial_cdf_f32

Single precision form of L</neg_binomial_cdf>. C<my $result = neg_binomial_cdf_f32($k, $r, $p);> Same domains and errors. C<printf "%.10g\n", neg_binomial_cdf_f32(2.0, 3.0, 0.5);> C<neg_binomial_cdf_f32($x)>.

=head2 cos_integral

C<cos_integral($x)> calls the corresponding C function and returns one number. C<x> is a number. A C<{ value =E<gt> ..., std_dev =E<gt> ... }> input propagates its deviation and returns a record with value, std_dev and gradient. Domain and numeric failures throw the structured C error.

=head2 cos_integral_f32

C<cos_integral_f32($x)> uses single precision with the same inputs, result shape and errors.

=head2 cos_integral_cin

C<cos_integral_cin($x)> calls the corresponding C function and returns one number. C<x> is a number. Domain and numeric failures throw the structured C error.

=head2 cos_integral_cin_f32

C<cos_integral_cin_f32($x)> uses single precision with the same inputs, result shape and errors.

=head2 cosh_integral

C<cosh_integral($x)> calls the corresponding C function and returns one number. C<x> is a number. A C<{ value =E<gt> ..., std_dev =E<gt> ... }> input propagates its deviation and returns a record with value, std_dev and gradient. Domain and numeric failures throw the structured C error.

=head2 cosh_integral_f32

C<cosh_integral_f32($x)> uses single precision with the same inputs, result shape and errors.

=head2 expint_ei

C<expint_ei($x)> calls the corresponding C function and returns one number. C<x> is a number. A C<{ value =E<gt> ..., std_dev =E<gt> ... }> input propagates its deviation and returns a record with value, std_dev and gradient. Domain and numeric failures throw the structured C error.

=head2 expint_ei_f32

C<expint_ei_f32($x)> uses single precision with the same inputs, result shape and errors.

=head2 expint_ei_scaled

C<expint_ei_scaled($x)> calls the corresponding C function and returns one number. C<x> is a number. A C<{ value =E<gt> ..., std_dev =E<gt> ... }> input propagates its deviation and returns a record with value, std_dev and gradient. Domain and numeric failures throw the structured C error.

=head2 expint_ei_scaled_f32

C<expint_ei_scaled_f32($x)> uses single precision with the same inputs, result shape and errors.

=head2 expint_ein

C<expint_ein($x)> calls the corresponding C function and returns one number. C<x> is a number. A C<{ value =E<gt> ..., std_dev =E<gt> ... }> input propagates its deviation and returns a record with value, std_dev and gradient. Domain and numeric failures throw the structured C error.

=head2 expint_ein_f32

C<expint_ein_f32($x)> uses single precision with the same inputs, result shape and errors.

=head2 bessel_in

C<bessel_in($n, $x)> calls the corresponding C function and returns one number. C<n> is a signed 32-bit integer; C<x> is a plain number. Domain and numeric failures throw the structured C error.

=head2 bessel_in_f32

C<bessel_in_f32($n, $x)> uses single precision with the same inputs, result shape and errors.

=head2 bessel_ine

C<bessel_ine($n, $x)> calls the corresponding C function and returns one number. C<n> is a signed 32-bit integer; C<x> is a plain number. Domain and numeric failures throw the structured C error.

=head2 bessel_ine_f32

C<bessel_ine_f32($n, $x)> uses single precision with the same inputs, result shape and errors.

=head2 bessel_jn

C<bessel_jn($n, $x)> calls the corresponding C function and returns one number. C<n> is a signed 32-bit integer; C<x> is a plain number. Domain and numeric failures throw the structured C error.

=head2 bessel_jn_f32

C<bessel_jn_f32($n, $x)> uses single precision with the same inputs, result shape and errors.

=head2 bessel_kn

C<bessel_kn($n, $x)> calls the corresponding C function and returns one number. C<n> is a signed 32-bit integer; C<x> is a plain number. Domain and numeric failures throw the structured C error.

=head2 bessel_kn_f32

C<bessel_kn_f32($n, $x)> uses single precision with the same inputs, result shape and errors.

=head2 bessel_kne

C<bessel_kne($n, $x)> calls the corresponding C function and returns one number. C<n> is a signed 32-bit integer; C<x> is a plain number. Domain and numeric failures throw the structured C error.

=head2 bessel_kne_f32

C<bessel_kne_f32($n, $x)> uses single precision with the same inputs, result shape and errors.

=head2 bessel_yn

C<bessel_yn($n, $x)> calls the corresponding C function and returns one number. C<n> is a signed 32-bit integer; C<x> is a plain number. Domain and numeric failures throw the structured C error.

=head2 bessel_yn_f32

C<bessel_yn_f32($n, $x)> uses single precision with the same inputs, result shape and errors.

=head2 log_integral_offset

C<log_integral_offset($x)> returns the C library result as a number. Measured records return value, standard deviation and gradient. See the C library for the domain and errors.

=head2 log_integral_offset_f32

Single precision form of L</log_integral_offset> with the same arguments and result shape. C<log_integral_offset_f32($x)>.

=head2 riemann_siegel_theta

C<riemann_siegel_theta($t)> returns the C library result as a number. Inputs must be plain numbers. See the C library for the domain and errors.

=head2 riemann_siegel_theta_f32

Single precision form of L</riemann_siegel_theta> with the same arguments and result shape. C<riemann_siegel_theta_f32($t)>.

=head2 sin_integral

C<sin_integral($x)> returns the C library result as a number. Measured records return value, standard deviation and gradient. See the C library for the domain and errors.

=head2 sin_integral_f32

Single precision form of L</sin_integral> with the same arguments and result shape. C<sin_integral_f32($x)>.

=head2 sin_integral_si

C<sin_integral_si($x)> returns the C library result as a number. Inputs must be plain numbers. See the C library for the domain and errors.

=head2 sin_integral_si_f32

Single precision form of L</sin_integral_si> with the same arguments and result shape. C<sin_integral_si_f32($x)>.

=head2 sinh_integral

C<sinh_integral($x)> returns the C library result as a number. Measured records return value, standard deviation and gradient. See the C library for the domain and errors.

=head2 sinh_integral_f32

Single precision form of L</sinh_integral> with the same arguments and result shape. C<sinh_integral_f32($x)>.

=head2 trig_integral_f

C<trig_integral_f($x)> returns the C library result as a number. Inputs must be plain numbers. See the C library for the domain and errors.

=head2 trig_integral_f_f32

Single precision form of L</trig_integral_f> with the same arguments and result shape. C<trig_integral_f_f32($x)>.

=head2 trig_integral_g

C<trig_integral_g($x)> returns the C library result as a number. Inputs must be plain numbers. See the C library for the domain and errors.

=head2 trig_integral_g_f32

Single precision form of L</trig_integral_g> with the same arguments and result shape. C<trig_integral_g_f32($x)>.

=head2 voigt_profile

C<voigt_profile($x, $sigma, $gamma)> returns the C library result as a number. Inputs must be plain numbers. See the C library for the domain and errors.

=head2 voigt_profile_f32

Single precision form of L</voigt_profile> with the same arguments and result shape. C<voigt_profile_f32($x, $sigma, $gamma)>.

=head2 voigt_profile_dx

C<voigt_profile_dx($x, $sigma, $gamma)> returns the C library result as a number. Inputs must be plain numbers. See the C library for the domain and errors.

=head2 voigt_profile_dx_f32

Single precision form of L</voigt_profile_dx> with the same arguments and result shape. C<voigt_profile_dx_f32($x, $sigma, $gamma)>.

=head2 voigt_profile_dsigma

C<voigt_profile_dsigma($x, $sigma, $gamma)> returns the C library result as a number. Inputs must be plain numbers. See the C library for the domain and errors.

=head2 voigt_profile_dsigma_f32

Single precision form of L</voigt_profile_dsigma> with the same arguments and result shape. C<voigt_profile_dsigma_f32($x, $sigma, $gamma)>.

=head2 voigt_profile_dgamma

C<voigt_profile_dgamma($x, $sigma, $gamma)> returns the C library result as a number. Inputs must be plain numbers. See the C library for the domain and errors.

=head2 voigt_profile_dgamma_f32

Single precision form of L</voigt_profile_dgamma> with the same arguments and result shape. C<voigt_profile_dgamma_f32($x, $sigma, $gamma)>.

=head2 wright_omega

C<wright_omega($x)> returns the C library result as a number. Inputs must be plain numbers. See the C library for the domain and errors.

=head2 wright_omega_f32

Single precision form of L</wright_omega> with the same arguments and result shape. C<wright_omega_f32($x)>.

=head2 wright_omega_prime

C<wright_omega_prime($x)> returns the C library result as a number. Inputs must be plain numbers. See the C library for the domain and errors.

=head2 wright_omega_prime_f32

Single precision form of L</wright_omega_prime> with the same arguments and result shape. C<wright_omega_prime_f32($x)>.

=head2 zeta_zero

C<zeta_zero($n)> returns the C library result as a number. Inputs must be plain numbers. See the C library for the domain and errors.

=head2 zeta_zero_f32

Single precision form of L</zeta_zero> with the same arguments and result shape. C<zeta_zero_f32($n)>.

=head2 stieltjes_gamma

C<stieltjes_gamma($k)> returns the C library result as a number. Inputs must be plain numbers. See the C library for the domain and errors.

=head2 stieltjes_gamma_f32

Single precision form of L</stieltjes_gamma> with the same arguments and result shape. C<stieltjes_gamma_f32($k)>.

=head2 sin_cos_integral

C<sin_cos_integral($x)> returns the list (Si, Ci). Inputs must be plain numbers.

=head2 sin_cos_integral_f32

Single precision form of L</sin_cos_integral>. C<sin_cos_integral_f32($x)>.

=head2 log1pexp

Gives ln(1 + e^x). Use it where the plain formula loses digits. Call: C<my $result = log1pexp($x);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", log1pexp(0.5);>

=head2 log1pexp_f32

Single precision form of L</log1pexp>. C<my $result = log1pexp_f32($x);> Same domains and errors.

=head2 log1mexp

Gives ln(1 - e^x) for x at most 0. Use it where the plain formula loses digits. Call: C<my $result = log1mexp($x);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", log1mexp(0.5);>

=head2 log1mexp_f32

Single precision form of L</log1mexp>. C<my $result = log1mexp_f32($x);> Same domains and errors.

=head2 logaddexp

Gives ln(e^a + e^b). Use it where the plain formula loses digits. Call: C<my $result = logaddexp($a, $b);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", logaddexp(0.5, 0.5);>

=head2 logaddexp_f32

Single precision form of L</logaddexp>. C<my $result = logaddexp_f32($a, $b);> Same domains and errors.

=head2 logsubexp

Gives ln(e^a - e^b) for a at least b. Use it where the plain formula loses digits. Call: C<my $result = logsubexp($a, $b);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", logsubexp(0.5, 0.5);>

=head2 logsubexp_f32

Single precision form of L</logsubexp>. C<my $result = logsubexp_f32($a, $b);> Same domains and errors.

=head2 logit

Gives ln(p / (1 - p)). Use it where the plain formula loses digits. Call: C<my $result = logit($p);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", logit(0.5);>

=head2 logit_f32

Single precision form of L</logit>. C<my $result = logit_f32($p);> Same domains and errors.

=head2 expit

Gives 1 / (1 + e^-x), the logistic function. Use it where the plain formula loses digits. Call: C<my $result = expit($x);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", expit(0.5);>

=head2 expit_f32

Single precision form of L</expit>. C<my $result = expit_f32($x);> Same domains and errors.

=head2 log_expit

Gives ln(expit(x)). Use it where the plain formula loses digits. Call: C<my $result = log_expit($x);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", log_expit(0.5);>

=head2 log_expit_f32

Single precision form of L</log_expit>. C<my $result = log_expit_f32($x);> Same domains and errors.

=head2 xlogy

Gives x ln y, with 0 when x = 0. Use it where the plain formula loses digits. Call: C<my $result = xlogy($x, $y);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", xlogy(0.5, 0.5);>

=head2 xlogy_f32

Single precision form of L</xlogy>. C<my $result = xlogy_f32($x, $y);> Same domains and errors.

=head2 xlog1py

Gives x ln(1 + y), with 0 when x = 0. Use it where the plain formula loses digits. Call: C<my $result = xlog1py($x, $y);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", xlog1py(0.5, 0.5);>

=head2 xlog1py_f32

Single precision form of L</xlog1py>. C<my $result = xlog1py_f32($x, $y);> Same domains and errors.

=head2 entr

Gives -x ln x. Use it where the plain formula loses digits. Call: C<my $result = entr($x);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", entr(0.5);>

=head2 entr_f32

Single precision form of L</entr>. C<my $result = entr_f32($x);> Same domains and errors.

=head2 rel_entr

Gives x ln(x / y). Use it where the plain formula loses digits. Call: C<my $result = rel_entr($x, $y);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", rel_entr(0.5, 0.5);>

=head2 rel_entr_f32

Single precision form of L</rel_entr>. C<my $result = rel_entr_f32($x, $y);> Same domains and errors.

=head2 sinc

Gives sin(x) / x. Use it where the plain formula loses digits. Call: C<my $result = sinc($x);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", sinc(0.5);>

=head2 sinc_f32

Single precision form of L</sinc>. C<my $result = sinc_f32($x);> Same domains and errors.

=head2 sinc_pi

Gives sin(pi x) / (pi x), the NumPy sinc. Use it where the plain formula loses digits. Call: C<my $result = sinc_pi($x);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", sinc_pi(0.5);>

=head2 sinc_pi_f32

Single precision form of L</sinc_pi>. C<my $result = sinc_pi_f32($x);> Same domains and errors.

=head2 cosm1

Gives cos(x) - 1. Use it where the plain formula loses digits. Call: C<my $result = cosm1($x);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", cosm1(0.5);>

=head2 cosm1_f32

Single precision form of L</cosm1>. C<my $result = cosm1_f32($x);> Same domains and errors.

=head2 exprel

Gives (e^x - 1) / x. Use it where the plain formula loses digits. Call: C<my $result = exprel($x);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", exprel(0.5);>

=head2 exprel_f32

Single precision form of L</exprel>. C<my $result = exprel_f32($x);> Same domains and errors.

=head2 powm1

Gives x^y - 1. Use it where the plain formula loses digits. Call: C<my $result = powm1($x, $y);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", powm1(0.5, 0.5);>

=head2 powm1_f32

Single precision form of L</powm1>. C<my $result = powm1_f32($x, $y);> Same domains and errors.

=head2 sqrt1pm1

Gives sqrt(1 + x) - 1. Use it where the plain formula loses digits. Call: C<my $result = sqrt1pm1($x);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", sqrt1pm1(0.5);>

=head2 sqrt1pm1_f32

Single precision form of L</sqrt1pm1>. C<my $result = sqrt1pm1_f32($x);> Same domains and errors.

=head2 log1pmx

Gives ln(1 + x) - x. Use it where the plain formula loses digits. Call: C<my $result = log1pmx($x);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", log1pmx(0.5);>

=head2 log1pmx_f32

Single precision form of L</log1pmx>. C<my $result = log1pmx_f32($x);> Same domains and errors.

=head2 hypot3

Gives sqrt(x^2 + y^2 + z^2). Use it where the plain formula loses digits. Call: C<my $result = hypot3($x, $y, $z);> Inputs: plain numbers, no unit. Result: One number. Errors: C<InvalidInput> when an input is outside the domain; see the user page. Example: C<printf "%.10g\n", hypot3(0.5, 0.5, 0.5);>

=head2 hypot3_f32

Single precision form of L</hypot3>. C<my $result = hypot3_f32($x, $y, $z);> Same domains and errors.

=head2 logsumexp

Gives ln of the sum of e^x over an array, without overflow. Call: C<my $result = logsumexp(\@x);> Inputs: a reference to an array of numbers; an empty array gives negative infinity. Result: One number. Errors: C<InvalidInput> when a value is not a number. Example: C<printf "%.10g\n", logsumexp([0, 0]);>

=head2 logsumexp_f32

Single precision form of L</logsumexp>. C<my $result = logsumexp_f32(\@x);> Same domains and errors.

=head2 logsumexp_weighted

Gives ln|sum(w e^x)| and the sign of the sum. Call: C<my ($value, $sign) = logsumexp_weighted(\@x, \@w);> Inputs: two array references of the same length. Result: a list of two numbers. Errors: C<InvalidInput> when the lengths differ. Example: C<my ($v, $s) = logsumexp_weighted([0, 0], [1, -3]);>

=head2 logsumexp_weighted_f32

Single precision form of L</logsumexp_weighted>. Same domains and errors.

=head1 ERRORS

Failures throw L<Math::RiceMath::Special::Error> objects. Catch them with C<eval>; test the class with C<< $@->isa('Math::RiceMath::Special::Error::InvalidInput') >>. Subclasses are C<Math::RiceMath::Special::Error::InvalidInput> (invalid inputs or argument count), C<Math::RiceMath::Special::Error::NoValue> (poles, infinite endpoints, overflow), C<Math::RiceMath::Special::Error::NoConvergence> (iteration limits), C<Math::RiceMath::Special::Error::NullPointer> (null C output), C<Math::RiceMath::Special::Error::Panic> (Rust panic), C<Math::RiceMath::Special::Error::UnknownError> (unknown C failure), and C<Math::RiceMath::Special::Error::LibraryNotFound> (library discovery failure). Stringification gives the message. Methods C<status>, C<kind>, C<kind_name>, C<field>, C<reason>, and C<position> expose C details. Position is zero based or C<undef>. Numeric accessors C<expected>, C<found>, C<index>, C<expected_value>, and C<found_value> return C<undef> when unset; this library leaves them unset. Perl errors contain only a message. C<throw(%fields)> throws an object; C<from_detail($detail)> builds one.

=head2 log_integral

C<log_integral($x)> calls the corresponding C function and returns one number. C<x> is a number. A C<{ value =E<gt> ..., std_dev =E<gt> ... }> input propagates its deviation and returns a record with value, std_dev and gradient. Domain and numeric failures throw the structured C error.

=head2 log_integral_f32

C<log_integral_f32($x)> uses single precision with the same inputs, result shape and errors.

=head2 fresnel_c

C<fresnel_c($x)> calls the corresponding C function and returns one number. C<x> is a number. A C<{ value =E<gt> ..., std_dev =E<gt> ... }> input propagates its deviation and returns a record with value, std_dev and gradient. Domain and numeric failures throw the structured C error.

=head2 fresnel_c_f32

C<fresnel_c_f32($x)> uses single precision with the same inputs, result shape and errors.

=head2 fresnel_s

C<fresnel_s($x)> calls the corresponding C function and returns one number. C<x> is a number. A C<{ value =E<gt> ..., std_dev =E<gt> ... }> input propagates its deviation and returns a record with value, std_dev and gradient. Domain and numeric failures throw the structured C error.

=head2 fresnel_s_f32

C<fresnel_s_f32($x)> uses single precision with the same inputs, result shape and errors.

=head2 fresnel_f

C<fresnel_f($x)> calls the corresponding C function and returns one number. C<x> is a number. Domain and numeric failures throw the structured C error.

=head2 fresnel_f_f32

C<fresnel_f_f32($x)> uses single precision with the same inputs, result shape and errors.

=head2 fresnel_g

C<fresnel_g($x)> calls the corresponding C function and returns one number. C<x> is a number. Domain and numeric failures throw the structured C error.

=head2 fresnel_g_f32

C<fresnel_g_f32($x)> uses single precision with the same inputs, result shape and errors.

=head2 lambert_w0

C<lambert_w0($x)> calls the corresponding C function and returns one number. C<x> is a number. Domain and numeric failures throw the structured C error.

=head2 lambert_w0_f32

C<lambert_w0_f32($x)> uses single precision with the same inputs, result shape and errors.

=head2 lambert_wm1

C<lambert_wm1($x)> calls the corresponding C function and returns one number. C<x> is a number. Domain and numeric failures throw the structured C error.

=head2 lambert_wm1_f32

C<lambert_wm1_f32($x)> uses single precision with the same inputs, result shape and errors.

=head2 lambert_w0_prime

C<lambert_w0_prime($x)> calls the corresponding C function and returns one number. C<x> is a number. Domain and numeric failures throw the structured C error.

=head2 lambert_w0_prime_f32

C<lambert_w0_prime_f32($x)> uses single precision with the same inputs, result shape and errors.

=head2 lambert_wm1_prime

C<lambert_wm1_prime($x)> calls the corresponding C function and returns one number. C<x> is a number. Domain and numeric failures throw the structured C error.

=head2 lambert_wm1_prime_f32

C<lambert_wm1_prime_f32($x)> uses single precision with the same inputs, result shape and errors.

=head2 lambert_w0_branch

C<lambert_w0_branch($p)> calls the corresponding C function and returns one number. C<p> is a number. Domain and numeric failures throw the structured C error.

=head2 lambert_w0_branch_f32

C<lambert_w0_branch_f32($p)> uses single precision with the same inputs, result shape and errors.

=head2 lambert_wm1_branch

C<lambert_wm1_branch($p)> calls the corresponding C function and returns one number. C<p> is a number. Domain and numeric failures throw the structured C error.

=head2 lambert_wm1_branch_f32

C<lambert_wm1_branch_f32($p)> uses single precision with the same inputs, result shape and errors.

=head2 lambert_w0_prime_branch

C<lambert_w0_prime_branch($p)> calls the corresponding C function and returns one number. C<p> is a number. Domain and numeric failures throw the structured C error.

=head2 lambert_w0_prime_branch_f32

C<lambert_w0_prime_branch_f32($p)> uses single precision with the same inputs, result shape and errors.

=head2 lambert_wm1_prime_branch

C<lambert_wm1_prime_branch($p)> calls the corresponding C function and returns one number. C<p> is a number. Domain and numeric failures throw the structured C error.

=head2 lambert_wm1_prime_branch_f32

C<lambert_wm1_prime_branch_f32($p)> uses single precision with the same inputs, result shape and errors.

=head2 hardy_z

C<hardy_z($t)> calls the corresponding C function and returns one number. C<t> is a number. Domain and numeric failures throw the structured C error.

=head2 hardy_z_f32

C<hardy_z_f32($t)> uses single precision with the same inputs, result shape and errors.

=head2 gram_point

C<gram_point($n)> calls the corresponding C function and returns one number. C<n> is a number. Domain and numeric failures throw the structured C error.

=head2 gram_point_f32

C<gram_point_f32($n)> uses single precision with the same inputs, result shape and errors.

=head2 fresnel

C<fresnel($x)> calls the corresponding C function and returns the list C<($c, $s)> of the two Fresnel integrals. It has no uncertain form. Domain and numeric failures throw the structured C error.

=head2 fresnel_f32

C<fresnel_f32($x)> uses single precision with the same input, result shape and errors.

=head1 NUMBER TYPES AND ACCURACY

Arguments are Perl numbers. Double precision calls pass them as C<double>. Single precision calls convert them to C<float> and calculate in single precision (about 7 digits). Results are Perl numeric scalars. The order C<n> of C<expint_en> and C<polygamma> is an unsigned 32-bit integer in both forms. Supply a whole number within the documented limits. Other integer inputs use the selected floating point type. The wrapper does not validate numeric strings or provide exact integer or string arithmetic. Normal Perl and FFI numeric conversion applies. Do not use a decimal string to preserve precision beyond the selected type. Each result has the same bits as the Rust result for the same converted inputs. The Rust results were compared with high precision reference values. See the accuracy table in L<https://github.com/ricemath/ricemath-special/blob/HEAD/README.md>.

=head1 SEE ALSO

L<Math::RiceMath::Special::Error>, L<Math::RiceMath::Special::FFI>, L<Math::RiceMath>, L<FFI::Platypus>, L<https://github.com/ricemath/ricemath-special/blob/HEAD/docs/perl.md>, L<https://ricemath.com/>.

=head1 SUPPORT

Report problems at L<https://github.com/ricemath/ricemath-special/issues>. See the module page at L<https://metacpan.org/pod/Math::RiceMath::Special>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option. See L<https://justanyone.com>.
