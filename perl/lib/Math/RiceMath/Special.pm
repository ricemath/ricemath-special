package Math::RiceMath::Special;
## no critic (ErrorHandling::RequireCarping) -- Preserve structured C exception objects.
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::Special::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;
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
);
my $ffi = Math::RiceMath::Special::FFI::instance();

for my $row (@functions) {
    my ( $name, $symbol, $arguments ) = @{$row};
    for my $precision ( [ q{}, 'double' ], [ '_f32', 'float' ] ) {
        my ( $suffix, $type ) = @{$precision};
        my $function = $ffi->function( $symbol . $suffix,
            [ ( ($type) x @{$arguments} ), "$type*", 'detail' ], 'sint32' );
        my $public = $name . $suffix;
        push @EXPORT_OK, $public;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-driven public symbols.
        *{$public} = sub {
            if ( @_ != @{$arguments} ) {
                Math::RiceMath::Special::Error::InvalidInput->throw(
                    message => "$public requires " . scalar @{$arguments} . ' arguments' );
            }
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

All functions return a scalar. The C library computes the result in the named
precision; _f32 variants round inputs to float. Each call has its own detail.
Use RICEMATH_SPECIAL_LIB to select a library, or build the repository release
library. Functions are available for optional export; none are exported by default.

=head1 FUNCTIONS

=head2 erf(x), erf_f32(x)

Calls C<rm_special_erf> in double or float precision, respectively.

=head2 erfc(x), erfc_f32(x)

Calls C<rm_special_erfc> in double or float precision, respectively.

=head2 erfcx(x), erfcx_f32(x)

Calls C<rm_special_erfcx> in double or float precision, respectively.

=head2 dawson(x), dawson_f32(x)

Calls C<rm_special_dawson> in double or float precision, respectively.

=head2 erfi(x), erfi_f32(x)

Calls C<rm_special_erfi> in double or float precision, respectively.

=head2 ln_erfc(x), ln_erfc_f32(x)

Calls C<rm_special_ln_erfc> in double or float precision, respectively.

=head2 normal_cdf(x), normal_cdf_f32(x)

Calls C<rm_special_normal_cdf> in double or float precision, respectively.

=head2 ln_normal_cdf(x), ln_normal_cdf_f32(x)

Calls C<rm_special_ln_normal_cdf> in double or float precision, respectively.

=head2 erf_inv(p), erf_inv_f32(p)

Calls C<rm_special_erf_inv> in double or float precision, respectively.

=head2 erfc_inv(q), erfc_inv_f32(q)

Calls C<rm_special_erfc_inv> in double or float precision, respectively.

=head2 normal_quantile(p), normal_quantile_f32(p)

Calls C<rm_special_normal_quantile> in double or float precision, respectively.

=head2 normal_quantile_upper(q), normal_quantile_upper_f32(q)

Calls C<rm_special_normal_quantile_upper> in double or float precision, respectively.

=head2 ln_normal_quantile(ln_p), ln_normal_quantile_f32(ln_p)

Calls C<rm_special_ln_normal_quantile> in double or float precision, respectively.

=head2 gamma(x), gamma_f32(x)

Calls C<rm_special_gamma> in double or float precision, respectively.

=head2 ln_gamma(x), ln_gamma_f32(x)

Calls C<rm_special_ln_gamma> in double or float precision, respectively.

=head2 gamma_sign(x), gamma_sign_f32(x)

Calls C<rm_special_gamma_sign> in double or float precision, respectively.

=head2 beta(a, b), beta_f32(a, b)

Calls C<rm_special_beta> in double or float precision, respectively.

=head2 ln_beta(a, b), ln_beta_f32(a, b)

Calls C<rm_special_ln_beta> in double or float precision, respectively.

=head2 gamma_ratio(a, b), gamma_ratio_f32(a, b)

Calls C<rm_special_gamma_ratio> in double or float precision, respectively.

=head2 pochhammer(x, n), pochhammer_f32(x, n)

Calls C<rm_special_pochhammer> in double or float precision, respectively.

=head2 binomial(n, k), binomial_f32(n, k)

Calls C<rm_special_binomial> in double or float precision, respectively.

=head2 ln_binomial(n, k), ln_binomial_f32(n, k)

Calls C<rm_special_ln_binomial> in double or float precision, respectively.

=head2 ln_pochhammer(x, n), ln_pochhammer_f32(x, n)

Calls C<rm_special_ln_pochhammer> in double or float precision, respectively.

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
