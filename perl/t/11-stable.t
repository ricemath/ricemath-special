package main;
use 5.020;
use strict;
use warnings;
use autodie;
use Carp qw(croak);
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use Math::RiceMath::Special qw(logit logit_f32 logsumexp logsumexp_f32 logsumexp_weighted);

# Given the reference files of tests/data, when each stable helper runs, then it agrees within the tolerance of tests/stable.rs.
my $data = File::Spec->catdir( $Bin, '..', '..', 'tests', 'data' );
skip_all('repository checkout required') if !-d $data;

sub _num {
    my ($t) = @_;
    return
          $t eq 'nan'  ? 9**9**9 / 9**9**9
        : $t eq 'inf'  ? 9**9**9
        : $t eq '-inf' ? -9**9**9
        :                $t + 0;
}

sub _replay {
    my ( $file, $suffix, $eps, $tiny ) = @_;
    open my $in, '<', File::Spec->catfile( $data, $file );
    my ( $rows, @bad ) = (0);
    my $header = 0;
    while ( my $line = <$in> ) {
        chomp $line;
        next if $line =~ /^\#/xms;
        if ( !$header++ ) {next}
        my ( $name, $args, $want ) = split /\t/xms, $line;
        my @a = map { _num($_) } split /,/xms, $args;
        my $code
            = $name eq 'logsumexp'
            ? \&{"Math::RiceMath::Special::logsumexp$suffix"}
            : \&{"Math::RiceMath::Special::$name$suffix"};
        my $got = eval { $name eq 'logsumexp' ? $code->( \@a ) : $code->(@a) };
        $rows++;
        if ( $want eq 'ERR' ) { push @bad, "no error: $line" if defined $got; next }
        if ( !defined $got )  { push @bad, "died: $line: $@";                 next }
        my $w = _num($want);
        if ( $w != $w ) { push @bad, "nan: $line" if $got == $got; next }

        if ( $w == 9**9**9 || $w == -9**9**9 || $got == 9**9**9 || $got == -9**9**9 ) {
            push @bad, "inf: $line" if $got != $w;
            next;
        }
        my $scale = 0;
        if ( $name =~ /^(?:logsumexp|logaddexp|logsubexp)$/xms ) {
            for (@a) { $scale = abs $_ if abs $_ > $scale }
        }
        push @bad, "$line got $got"
            if abs( $got - $w ) > 2 * $eps * abs($w) + $tiny * $eps + $eps * $scale;
    }
    close $in;
    return ( $rows, \@bad );
}

my ( $rows, $bad ) = _replay( 'stable.dat', q{}, 2**-52, 2**-1022 );
ok( $rows >= 3000, "f64 rows: $rows" );
is( $bad, [], 'f64 replay has no difference' ) or diag( join "\n", @{$bad}[ 0 .. 4 ] );
( $rows, $bad ) = _replay( 'stable_f32.dat', '_f32', 2**-23, 2**-126 );
ok( $rows >= 2000, "f32 rows: $rows" );
is( $bad, [], 'f32 replay has no difference' ) or diag( join "\n", @{$bad}[ 0 .. 4 ] );

# Given p = 2, when logit runs, then it throws an invalid input error that names p.
for my $f ( \&logit, \&logit_f32 ) {
    my $error = dies { $f->(2) };
    isa_ok( $error, ['Math::RiceMath::Special::Error::InvalidInput'] );
    like( $error->field, qr/^p$/xms, 'field is p' );
}

# Given arrays, when logsumexp runs, then it takes a reference and weights give the sign.
is( logsumexp( [ 0, 0 ] ), float( log 2, tolerance => 1e-14 ), 'logsumexp [0,0]' );
is( logsumexp( [] ),       -9**9**9,                           'empty array' );
my ( $value, $sign ) = logsumexp_weighted( [ 0, 0 ], [ 1, -3 ] );
is( $value, float( log 2, tolerance => 1e-14 ), 'weighted value' );
is( $sign,  -1,                                 'weighted sign' );
ok( dies { logsumexp( ['a'] ) }, 'non-number is an error' );
done_testing;
