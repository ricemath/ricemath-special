package Math::RiceMath::Special::Complex;
use 5.020;
use strict;
use warnings;
use Carp         qw(croak);
use Exporter     qw(import);
use Scalar::Util qw(looks_like_number);
use Math::RiceMath::Special;
use Math::RiceMath::Special::FFI;
use Math::RiceMath::Special::Error;
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(erf_complex erfc_complex erfi_complex dirichlet_l
    dirichlet_character_value dirichlet_character_info erf_complex_f32 erfc_complex_f32
    erfi_complex_f32 dirichlet_l_f32 dirichlet_character_value_f32
    faddeeva_w hurwitz_zeta_complex faddeeva_w_f32 hurwitz_zeta_complex_f32
    zeta_complex zeta_complex_f32);

sub _call {
    my ( $name, $types, $given, $output ) = @_;
    croak "$name requires " . scalar @{$types} . ' arguments' if @{$given} != @{$types};
    for my $i ( 0 .. $#{$types} ) {
        my $value = $given->[$i];
        croak "$name requires plain numbers"
            if ref $value || !looks_like_number( $value // q{} );
        croak "$name requires unsigned 32-bit integers"
            if $types->[$i] eq 'uint32'
            && ( $value != int $value || $value < 0 || $value > 4_294_967_295 );
    }
    my $ffi      = Math::RiceMath::Special::FFI::instance();
    my $count    = $output eq 'uint32' ? 4 : 2;
    my $function = $ffi->function( "rm_special_$name",
        [ @{$types}, "$output\[$count\]", 'detail' ], 'sint32' );
    my @out    = (0) x $count;
    my $detail = Math::RiceMath::Special::FFI::Detail->new;
    my $status = $function->call( @{$given}, \@out, $detail );
    croak( Math::RiceMath::Special::Error->from_detail($detail) ) if $status;
    return @out;
}

sub erf_complex {
    my @given = @_;
    return _call( 'erf_complex', [qw(double double)], \@given, 'double' );
}

sub erfc_complex {
    my @given = @_;
    return _call( 'erfc_complex', [qw(double double)], \@given, 'double' );
}

sub erfi_complex {
    my @given = @_;
    return _call( 'erfi_complex', [qw(double double)], \@given, 'double' );
}

sub dirichlet_l {
    my @given = @_;
    return _call( 'dirichlet_l', [qw(double double uint32 uint32)], \@given, 'double' );
}

sub dirichlet_character_value {
    my @given = @_;
    return _call( 'dirichlet_character_value', [qw(uint32 uint32 uint32)], \@given, 'double' );
}

sub dirichlet_character_info {
    my @given = @_;
    return _call( 'dirichlet_character_info', [qw(uint32 uint32)], \@given, 'uint32' );
}

sub erf_complex_f32 {
    my @given = @_;
    return _call( 'erf_complex_f32', [qw(float float)], \@given, 'float' );
}

sub erfc_complex_f32 {
    my @given = @_;
    return _call( 'erfc_complex_f32', [qw(float float)], \@given, 'float' );
}

sub erfi_complex_f32 {
    my @given = @_;
    return _call( 'erfi_complex_f32', [qw(float float)], \@given, 'float' );
}

sub dirichlet_l_f32 {
    my @given = @_;
    return _call( 'dirichlet_l_f32', [qw(float float uint32 uint32)], \@given, 'float' );
}

sub dirichlet_character_value_f32 {
    my @given = @_;
    return _call( 'dirichlet_character_value_f32', [qw(uint32 uint32 uint32)], \@given, 'float' );
}

sub faddeeva_w {
    my @given = @_;
    return _call( 'faddeeva_w', [qw(double double)], \@given, 'double' );
}

sub hurwitz_zeta_complex {
    my @given = @_;
    return _call( 'hurwitz_zeta_complex', [qw(double double double)], \@given, 'double' );
}

sub faddeeva_w_f32 {
    my @given = @_;
    return _call( 'faddeeva_w_f32', [qw(float float)], \@given, 'float' );
}

sub hurwitz_zeta_complex_f32 {
    my @given = @_;
    return _call( 'hurwitz_zeta_complex_f32', [qw(float float float)], \@given, 'float' );
}

sub zeta_complex {
    my @given = @_;
    return _call( 'zeta_complex', [qw(double double)], \@given, 'double' );
}

sub zeta_complex_f32 {
    my @given = @_;
    return _call( 'zeta_complex_f32', [qw(float float)], \@given, 'float' );
}

1;
__END__
=head1 NAME

Math::RiceMath::Special::Complex - Complex error functions and Dirichlet characters

=head1 SYNOPSIS

    use Math::RiceMath::Special::Complex qw(erf_complex dirichlet_character_info);
    my ($re, $im) = erf_complex(1, 0.5);
    my ($principal, $even, $order, $conductor) = dirichlet_character_info(3, 2);

=head1 FUNCTIONS

C<erf_complex(re, im)>, C<erfc_complex(re, im)> and C<erfi_complex(re, im)>
return a list of the real and imaginary parts.

C<dirichlet_l(re, im, q, n)> returns the Dirichlet L function of the complex
argument and Conrey character (q, n). C<dirichlet_character_value(q, n, m)>
returns the character at m. Both return (real, imaginary).

C<faddeeva_w(re, im)> returns the Faddeeva function of the complex argument and
C<hurwitz_zeta_complex(re, im, a)> returns the Hurwitz zeta function of the complex
argument with real shift a. Both return (real, imaginary).

C<zeta_complex(re, im)> returns the Riemann zeta function as (real, imaginary).

C<dirichlet_character_info(q, n)> returns (principal, even, order, conductor).
The character arguments q, n and m must be unsigned 32-bit integers.

All functions except character info have C<_f32> forms with the same signature
and result shape. Numeric errors throw L<Math::RiceMath::Special::Error>;
invalid Perl argument shapes throw a diagnostic before calling C.

=head1 LICENSE

MIT OR Apache-2.0.

=cut
