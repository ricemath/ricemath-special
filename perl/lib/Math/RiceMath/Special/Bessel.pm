package Math::RiceMath::Special::Bessel;
## no critic (ErrorHandling::RequireCarping) -- Preserve structured C exception objects.
use 5.020;
use strict;
use warnings;
use Exporter 'import';
use Scalar::Util qw(looks_like_number);
use Math::RiceMath::Special;
use Math::RiceMath::Special::FFI;
use Math::RiceMath::Special::Error;

our $VERSION = 'v0.1.2';
our @EXPORT_OK;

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

# Plain numbers only (no measured form), double and float.
my @single
    = qw(bessel_j_nu bessel_y_nu bessel_i_nu bessel_k_nu bessel_i_nu_scaled bessel_k_nu_scaled);
my @pairs = qw(bessel_jy_nu bessel_ik_nu);
my @zeros = qw(bessel_j_zero bessel_y_zero bessel_j_prime_zero);

sub _plain {
    my ( $public, $count, @given ) = @_;
    if ( @given != $count ) {
        Math::RiceMath::Special::Error::InvalidInput->throw(
            message => "$public requires $count arguments" );
    }
    for my $value (@given) {
        _invalid( 'value', "$public takes plain numbers" )
            if ref $value || !looks_like_number( $value // q{} );
    }
    return;
}

# A whole number for an unsigned 32-bit argument of C.
sub _whole {
    my ( $public, $name, $value ) = @_;
    _invalid( $name, "$public needs a whole number from 0 to 4294967295" )
        if $value != int $value || $value < 0 || $value > 4_294_967_295;
    return $value;
}

sub _install {
    for my $precision ( [ q{}, 'double' ], [ '_f32', 'float' ] ) {
        my ( $suffix, $type ) = @{$precision};
        for my $name ( @single, @pairs, @zeros, 'bessel_j_zeros' ) {
            my $public = $name . $suffix;
            my $symbol = "rm_special_$name$suffix";
            my $function;
            push @EXPORT_OK, $public;
            no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-driven public symbols.
            if ( $name eq 'bessel_j_zeros' ) {
                *{$public} = sub {
                    require FFI::Platypus::Buffer;
                    _plain( $public, 2, @_ );
                    my ( $n, $count ) = @_;
                    _whole( $public, 'n',     $n );
                    _whole( $public, 'count', $count );
                    my $buffer = pack( ( $type eq 'float' ? 'f<' : 'd<' ) . '*', (0) x $count );
                    $buffer .= "\0" x 8;    # a valid address even for a count of 0
                    my ($pointer) = FFI::Platypus::Buffer::scalar_to_buffer($buffer);
                    $function //= Math::RiceMath::Special::FFI::instance()
                        ->function( $symbol, [ 'uint32', 'opaque', 'uint64', 'detail' ], 'sint32' );
                    my $detail = Math::RiceMath::Special::FFI::Detail->new;
                    my $status = $function->call( $n, $pointer, $count, $detail );
                    die Math::RiceMath::Special::Error->from_detail($detail) if $status;
                    return unpack( ( $type eq 'float' ? 'f<' : 'd<' ) . $count, $buffer );
                };
            }
            elsif ( grep { $_ eq $name } @zeros ) {
                *{$public} = sub {
                    _plain( $public, 2, @_ );
                    my ( $n, $k ) = @_;
                    _whole( $public, 'n', $n );
                    _whole( $public, 'k', $k );
                    $function //= Math::RiceMath::Special::FFI::instance()
                        ->function( $symbol, [ 'uint32', 'uint32', "$type*", 'detail' ], 'sint32' );
                    my $detail = Math::RiceMath::Special::FFI::Detail->new;
                    my $out    = 0;
                    my $status = $function->call( $n, $k, \$out, $detail );
                    die Math::RiceMath::Special::Error->from_detail($detail) if $status;
                    return $out;
                };
            }
            elsif ( grep { $_ eq $name } @pairs ) {
                *{$public} = sub {
                    _plain( $public, 2, @_ );
                    $function
                        //= Math::RiceMath::Special::FFI::instance()
                        ->function( $symbol, [ $type, $type, "$type*", "$type*", 'detail' ],
                        'sint32' );
                    my $detail = Math::RiceMath::Special::FFI::Detail->new;
                    my ( $first, $second ) = ( 0, 0 );
                    my $status = $function->call( @_, \$first, \$second, $detail );
                    die Math::RiceMath::Special::Error->from_detail($detail) if $status;
                    return ( $first, $second );
                };
            }
            else {
                *{$public} = sub {
                    _plain( $public, 2, @_ );
                    $function //= Math::RiceMath::Special::FFI::instance()
                        ->function( $symbol, [ $type, $type, "$type*", 'detail' ], 'sint32' );
                    my $detail = Math::RiceMath::Special::FFI::Detail->new;
                    my $out    = 0;
                    my $status = $function->call( @_, \$out, $detail );
                    die Math::RiceMath::Special::Error->from_detail($detail) if $status;
                    return $out;
                };
            }
        }
    }
    return;
}
_install();

1;
__END__

=head1 NAME

Math::RiceMath::Special::Bessel - Bessel functions of real order and Bessel zeros

=head1 SYNOPSIS

    use Math::RiceMath::Special::Bessel qw(bessel_j_nu bessel_j_zero);
    printf "%.10g\n", bessel_j_zero( 0, 1 );
    printf "%.10g\n", bessel_j_nu( 0.5, 2 );

=head1 DESCRIPTION

The Bessel functions J, Y, I and K of real order, the two scaled forms, the pairs, and the zeros of J, Y and the derivative of J for a whole-number order. Each name has a double form and an C<_f32> form. They call the same C library as L<Math::RiceMath::Special>. Plain numbers only: a measured record is an error. An input that the library does not answer ("not supported") throws C<NoValue> or C<InvalidInput> with the text of the library; the call never returns a NaN without a message. Not exported by default.

=head1 FUNCTIONS

=head2 bessel_j_nu

Gives the Bessel function J_nu(x) of the first kind and real order nu. Call: C<my $result = bessel_j_nu($nu, $x);> Inputs: C<nu> and C<x>, plain numbers with no unit. Result: One number. Errors: C<InvalidInput> when an input is not finite or is outside the region; C<NoValue> when the region is not answered (the reason is "not supported") or the result has no finite value. Example: C<printf "%.10g\\n", bessel_j_nu(0.5, 2);>

=head2 bessel_j_nu_f32

Single precision form of L</bessel_j_nu>. Same inputs and errors.

=head2 bessel_y_nu

Gives the Bessel function Y_nu(x) of the second kind and real order nu. Call: C<my $result = bessel_y_nu($nu, $x);> Inputs: C<nu> and C<x>, plain numbers with no unit. Result: One number. Errors: C<InvalidInput> when an input is not finite or is outside the region; C<NoValue> when the region is not answered (the reason is "not supported") or the result has no finite value. Example: C<printf "%.10g\\n", bessel_y_nu(0.5, 2);>

=head2 bessel_y_nu_f32

Single precision form of L</bessel_y_nu>. Same inputs and errors.

=head2 bessel_i_nu

Gives the modified Bessel function I_nu(x) of the first kind. Call: C<my $result = bessel_i_nu($nu, $x);> Inputs: C<nu> and C<x>, plain numbers with no unit. Result: One number. Errors: C<InvalidInput> when an input is not finite or is outside the region; C<NoValue> when the region is not answered (the reason is "not supported") or the result has no finite value. Example: C<printf "%.10g\\n", bessel_i_nu(0.5, 2);>

=head2 bessel_i_nu_f32

Single precision form of L</bessel_i_nu>. Same inputs and errors.

=head2 bessel_k_nu

Gives the modified Bessel function K_nu(x) of the second kind. Call: C<my $result = bessel_k_nu($nu, $x);> Inputs: C<nu> and C<x>, plain numbers with no unit. Result: One number. Errors: C<InvalidInput> when an input is not finite or is outside the region; C<NoValue> when the region is not answered (the reason is "not supported") or the result has no finite value. Example: C<printf "%.10g\\n", bessel_k_nu(0.5, 2);>

=head2 bessel_k_nu_f32

Single precision form of L</bessel_k_nu>. Same inputs and errors.

=head2 bessel_i_nu_scaled

Gives exp(-x) times I_nu(x). Use it where I_nu(x) is too big to store. Call: C<my $result = bessel_i_nu_scaled($nu, $x);> Inputs: C<nu> and C<x>, plain numbers with no unit. Result: One number. Errors: C<InvalidInput> when an input is not finite or is outside the region; C<NoValue> when the region is not answered (the reason is "not supported") or the result has no finite value. Example: C<printf "%.10g\\n", bessel_i_nu_scaled(0.5, 2);>

=head2 bessel_i_nu_scaled_f32

Single precision form of L</bessel_i_nu_scaled>. Same inputs and errors.

=head2 bessel_k_nu_scaled

Gives exp(x) times K_nu(x). Use it where K_nu(x) is too small to store. Call: C<my $result = bessel_k_nu_scaled($nu, $x);> Inputs: C<nu> and C<x>, plain numbers with no unit. Result: One number. Errors: C<InvalidInput> when an input is not finite or is outside the region; C<NoValue> when the region is not answered (the reason is "not supported") or the result has no finite value. Example: C<printf "%.10g\\n", bessel_k_nu_scaled(0.5, 2);>

=head2 bessel_k_nu_scaled_f32

Single precision form of L</bessel_k_nu_scaled>. Same inputs and errors.

=head2 bessel_jy_nu

Gives the pair (J_nu(x), Y_nu(x)) in one call. Call: C<my ( $first, $second ) = bessel_jy_nu($nu, $x);> Inputs: C<nu> and C<x>, plain numbers with no unit. Result: Two numbers, J_nu(x) and Y_nu(x). Errors: C<InvalidInput> when an input is not finite or is outside the region; C<NoValue> when the region is not answered (the reason is "not supported") or the result has no finite value.

=head2 bessel_jy_nu_f32

Single precision form of L</bessel_jy_nu>. Same inputs and errors.

=head2 bessel_ik_nu

Gives the pair (I_nu(x), K_nu(x)) in one call. Call: C<my ( $first, $second ) = bessel_ik_nu($nu, $x);> Inputs: C<nu> and C<x>, plain numbers with no unit. Result: Two numbers, I_nu(x) and K_nu(x). Errors: C<InvalidInput> when an input is not finite or is outside the region; C<NoValue> when the region is not answered (the reason is "not supported") or the result has no finite value.

=head2 bessel_ik_nu_f32

Single precision form of L</bessel_ik_nu>. Same inputs and errors.

=head2 bessel_j_zero

Gives the k-th positive zero of J_n(x). Call: C<my $result = bessel_j_zero($n, $k);> Inputs: C<n>, a whole number from 0 to 100; C<k>, a whole number from 1 to 1000. Result: One number. Errors: C<InvalidInput> for a number that is not whole or is negative; C<NoValue> with the reason "not supported" for C<n> or C<k> outside the limits. Example: C<printf "%.10g\\n", bessel_j_zero(0, 1);>

=head2 bessel_j_zero_f32

Single precision form of L</bessel_j_zero>. Same inputs and errors.

=head2 bessel_y_zero

Gives the k-th positive zero of Y_n(x). Call: C<my $result = bessel_y_zero($n, $k);> Inputs: C<n>, a whole number from 0 to 100; C<k>, a whole number from 1 to 1000. Result: One number. Errors: C<InvalidInput> for a number that is not whole or is negative; C<NoValue> with the reason "not supported" for C<n> or C<k> outside the limits. Example: C<printf "%.10g\\n", bessel_y_zero(0, 1);>

=head2 bessel_y_zero_f32

Single precision form of L</bessel_y_zero>. Same inputs and errors.

=head2 bessel_j_prime_zero

Gives the k-th positive zero of the derivative of J_n(x). Call: C<my $result = bessel_j_prime_zero($n, $k);> Inputs: C<n>, a whole number from 0 to 100; C<k>, a whole number from 1 to 1000. Result: One number. Errors: C<InvalidInput> for a number that is not whole or is negative; C<NoValue> with the reason "not supported" for C<n> or C<k> outside the limits. Example: C<printf "%.10g\\n", bessel_j_prime_zero(0, 1);>

=head2 bessel_j_prime_zero_f32

Single precision form of L</bessel_j_prime_zero>. Same inputs and errors.

=head2 bessel_j_zeros

Gives a list of the first C<count> positive zeros of J_n(x). Call: C<my @zeros = bessel_j_zeros($n, $count);> Inputs: C<n>, a whole number from 0 to 100; C<count>, a whole number from 0 to 1000. Result: A list of C<count> numbers; the list equals C<bessel_j_zero($n, 1)> to C<bessel_j_zero($n, $count)>. Errors: as for C<bessel_j_zero>.

=head2 bessel_j_zeros_f32

Single precision form of L</bessel_j_zeros>. Same inputs and errors.

=head1 ERRORS

See L<Math::RiceMath::Special/ERRORS>.

=head1 LICENSE

MIT or Apache-2.0, at your option.

=cut
