package Math::RiceMath::Special::Stable;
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

# Stable helpers: plain numbers only (no uncertain form here), f64 and f32.
my @stable = (
    [ 'log1pexp',  [qw(x)] ],
    [ 'log1mexp',  [qw(x)] ],
    [ 'logaddexp', [qw(a b)] ],
    [ 'logsubexp', [qw(a b)] ],
    [ 'logit',     [qw(p)] ],
    [ 'expit',     [qw(x)] ],
    [ 'log_expit', [qw(x)] ],
    [ 'xlogy',     [qw(x y)] ],
    [ 'xlog1py',   [qw(x y)] ],
    [ 'entr',      [qw(x)] ],
    [ 'rel_entr',  [qw(x y)] ],
    [ 'sinc',      [qw(x)] ],
    [ 'sinc_pi',   [qw(x)] ],
    [ 'cosm1',     [qw(x)] ],
    [ 'exprel',    [qw(x)] ],
    [ 'powm1',     [qw(x y)] ],
    [ 'sqrt1pm1',  [qw(x)] ],
    [ 'log1pmx',   [qw(x)] ],
    [ 'hypot3',    [qw(x y z)] ],
);

# A Perl array reference to a packed buffer and its length.
sub _pack_values {
    my ( $name, $type, $values ) = @_;
    _invalid( $name, 'expected an array reference of numbers' )
        if ref $values ne 'ARRAY';
    for my $v ( @{$values} ) {
        _invalid( $name, 'expected only numbers' )
            if ref $v || !looks_like_number( $v // q{} );
    }
    return pack( ( $type eq 'float' ? 'f<' : 'd<' ) . '*', @{$values} );
}

sub _install_scalar_stable {
    for my $row (@stable) {
        my ( $name, $arguments ) = @{$row};
        for my $precision ( [ q{}, 'double' ], [ '_f32', 'float' ] ) {
            my ( $suffix, $type ) = @{$precision};
            my $function;
            my $public = $name . $suffix;
            push @EXPORT_OK, $public;
            no strict 'refs'
                ; ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-driven public symbols.
            *{$public} = sub {
                if ( @_ != @{$arguments} ) {
                    Math::RiceMath::Special::Error::InvalidInput->throw(
                        message => "$public requires " . scalar @{$arguments} . ' arguments' );
                }
                _invalid( $arguments->[0], "$public takes plain numbers" )
                    if grep {ref} @_;
                $function
                    //= Math::RiceMath::Special::FFI::instance()
                    ->function( "rm_special_$name$suffix",
                    [ ( ($type) x @{$arguments} ), "$type*", 'detail' ], 'sint32' );
                my $detail = Math::RiceMath::Special::FFI::Detail->new;
                my $out    = 0;
                my $status = $function->call( @_, \$out, $detail );
                die Math::RiceMath::Special::Error->from_detail($detail) if $status;
                return $out;
            };
        }
    }

    return;
}

sub _install_slice_stable {

    # logsumexp(\@x) and logsumexp_weighted(\@x, \@w): the arrays go to C as a pointer and a length.
    for my $precision ( [ q{}, 'double' ], [ '_f32', 'float' ] ) {
        my ( $suffix, $type ) = @{$precision};
        for my $name (qw(logsumexp logsumexp_weighted)) {
            my $weighted = $name eq 'logsumexp_weighted';
            my $public   = $name . $suffix;
            my $function;
            push @EXPORT_OK, $public;
            no strict 'refs'
                ; ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-driven public symbols.
            *{$public} = sub {
                require FFI::Platypus::Buffer;
                if ( @_ != ( $weighted ? 2 : 1 ) ) {
                    Math::RiceMath::Special::Error::InvalidInput->throw(
                              message => "$public requires "
                            . ( $weighted ? 2 : 1 )
                            . ' array reference(s)' );
                }
                my $x = _pack_values( 'x', $type, $_[0] );
                my $w = $weighted ? _pack_values( 'w', $type, $_[1] ) : q{};
                my $n = scalar @{ $_[0] };
                _invalid( 'w', 'must have as many values as x' )
                    if $weighted && @{ $_[1] } != $n;
                $x .= "\0" x 8 if $x eq q{};               # a valid address even for an empty array
                $w .= "\0" x 8 if $weighted && $w eq q{};
                my ($xp)   = FFI::Platypus::Buffer::scalar_to_buffer($x);
                my ($wp)   = FFI::Platypus::Buffer::scalar_to_buffer($w);
                my $detail = Math::RiceMath::Special::FFI::Detail->new;
                my ( $out, $sign, $status ) = ( 0, 0 );
                $function //= Math::RiceMath::Special::FFI::instance()->function(
                    "rm_special_$name$suffix",
                    $weighted
                    ? [ 'opaque', 'opaque', 'uint64', "$type*", "$type*", 'detail' ]
                    : [ 'opaque', 'uint64', "$type*", 'detail' ],
                    'sint32'
                );
                $status
                    = $weighted
                    ? $function->call( $xp, $wp, $n, \$out, \$sign, $detail )
                    : $function->call( $xp, $n, \$out, $detail );
                die Math::RiceMath::Special::Error->from_detail($detail) if $status;
                return $weighted ? ( $out, $sign ) : $out;
            };
        }
    }
    return;
}
_install_scalar_stable();
_install_slice_stable();

1;
__END__

=head1 NAME

Math::RiceMath::Special::Stable - Stable helper functions: log1pexp, logsumexp, logit, xlogy and others

=head1 SYNOPSIS

    use Math::RiceMath::Special::Stable qw(log1pexp logsumexp);
    printf "%.10g\n", log1pexp(0.5);
    printf "%.10g\n", logsumexp( [ 0, 0 ] );

=head1 DESCRIPTION

Small functions that keep their digits where the plain C<exp> and C<log> formula loses them. Each name has a double form and an C<_f32> form. They call the same C library as L<Math::RiceMath::Special>. Plain numbers only: a measured record is an error. C<logsumexp> takes a reference to an array. Not exported by default.

=head1 FUNCTIONS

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

=head1 SEE ALSO

L<Math::RiceMath::Special>, L<https://github.com/ricemath/ricemath-special/blob/HEAD/docs/pages/functions.md>.

=head1 AUTHOR

Kevin J. Rice.

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. MIT or Apache-2.0, at your option.

=cut
