package main;
use 5.020;
use strict;
use warnings;
use autodie;
use Carp qw(croak);
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use Math::RiceMath::Special::Bessel
    qw(bessel_j_nu bessel_y_nu bessel_i_nu bessel_k_nu bessel_i_nu_scaled bessel_k_nu_scaled bessel_jy_nu bessel_ik_nu
    bessel_j_zero bessel_y_zero bessel_j_prime_zero bessel_j_zeros bessel_j_nu_f32 bessel_j_zero_f32);

my $data = File::Spec->catdir( $Bin, '..', '..', 'tests', 'data' );
skip_all('repository checkout required') if !-d $data;

sub rows {
    my ($path) = @_;
    open my $in, '<', File::Spec->catfile( $data, split m{/}xms, $path );
    my @lines = grep { !/^\#/xms && !/^function\t/xms && /\S/xms } <$in>;
    close $in;
    chomp @lines;
    return map { [ split /\t/xms, $_ ] } @lines;
}

sub named {
    my ( $name, @args ) = @_;
    my $code = Math::RiceMath::Special::Bessel->can($name) or croak "no function $name";
    return $code->(@args);
}

sub near {
    my ( $got, $want, $bound ) = @_;
    my $miss = abs( $got - $want );
    return $miss <= $bound * abs $want || $miss <= 1e-15;
}

sub bound {
    my ( $nu, $x ) = @_;
    return 1e-14 if abs( $nu - int( $nu + ( $nu < 0 ? -0.5 : 0.5 ) ) ) < 1e-12;
    return 1e-13 if abs($nu) >= 1 && $x >= 0.5 * abs $nu && $x <= 2 * abs $nu;
    return 2.2e-15;
}

# Given tests/data/bessel_real/ik.tsv, when each row runs, then the value matches the reference.
my $count = 0;
for my $r ( rows('bessel_real/ik.tsv') ) {
    my ( $name, $nu, $x ) = @{$r};
    next if $name eq 'bessel_ik_nu';
    my $column = ( $name =~ /scaled$/xms ? 2 : 0 ) + ( $name =~ /bessel_k/xms ? 1 : 0 );
    next if $r->[ 3 + $column ] eq q{-};
<<<<<<< HEAD
    my $got = named( $name, $nu, $x );
=======
    my $got = Math::RiceMath::Special::Bessel->can($name)->( $nu, $x );
>>>>>>> 0356db24b13373358c17de4c48119e77ad5cd615
    ok( near( $got, $r->[ 3 + $column ], 1e-13 ), "$name $nu $x" ) or last;
    $count++;
}
ok( $count >= 800, "ik values: $count" );

# Given tests/data/bessel_real/jy.tsv, when each row runs, then it matches or throws an error.
my ( $answered, $refused ) = ( 0, 0 );
for my $r ( rows('bessel_real/jy.tsv') ) {
    my ( $name, $nu, $x ) = @{$r};
    next if $name eq 'bessel_jy_nu';
<<<<<<< HEAD
    my $got = eval { named( $name, $nu, $x ) };
=======
    my $got = eval { Math::RiceMath::Special::Bessel->can($name)->( $nu, $x ) };
>>>>>>> 0356db24b13373358c17de4c48119e77ad5cd615
    if ( !defined $got ) {
        isa_ok( $@, ['Math::RiceMath::Special::Error'] );
        $refused++;
        next;
    }
    my $want = $r->[ $name eq 'bessel_j_nu' ? 3 : 4 ];
    next if $want eq q{-};
    ok( near( $got, $want, bound( $nu, $x ) ), "$name $nu $x" ) or last;
    $answered++;
}
ok( $answered >= 450, "jy values: $answered" );
ok( $refused >= 100,  "jy refusals: $refused" );

# Given the zero table, when each row runs, then the zero is within four ulp.
$count = 0;
for my $r ( rows('bessel_zeros/zeros.tsv') ) {
    my ( $name, $n, $k, $want ) = @{$r};
    my $got
        = $name eq 'bessel_j_zeros'
        ? ( bessel_j_zeros( $n, $k ) )[ $k - 1 ]
<<<<<<< HEAD
        : named( $name, $n, $k );
=======
        : Math::RiceMath::Special::Bessel->can($name)->( $n, $k );
>>>>>>> 0356db24b13373358c17de4c48119e77ad5cd615
    ok( abs( $got - $want ) <= 4 * 2**-52 * $want, "$name $n $k" ) or last;
    $count++;
}
ok( $count >= 3000, "zeros: $count" );

# Given the pairs, when called, then they equal the single calls.
my @jy = bessel_jy_nu( 0.5, 2 );
is( \@jy, [ bessel_j_nu( 0.5, 2 ), bessel_y_nu( 0.5, 2 ) ], 'jy pair' );
my @ik = bessel_ik_nu( 0.5, 2 );
is( \@ik,                       [ bessel_i_nu( 0.5, 2 ), bessel_k_nu( 0.5, 2 ) ], 'ik pair' );
is( [ bessel_j_zeros( 0, 3 ) ], [ map { bessel_j_zero( 0, $_ ) } 1 .. 3 ], 'fill equals singles' );
ok( near( bessel_j_nu_f32( 0.5, 2 ), bessel_j_nu( 0.5, 2 ), 1e-5 ), 'f32 form' );
ok( near( bessel_j_zero_f32( 0, 1 ), 2.404825557695773,     1e-6 ), 'f32 zero' );

# Given invalid input, when called, then the usual error is thrown.
isa_ok(
    dies { bessel_j_nu( 0.5, 9**9**9 / 9**9**9 ) },
    ['Math::RiceMath::Special::Error::InvalidInput']
);
isa_ok( dies { bessel_j_nu( 0.5, {} ) }, ['Math::RiceMath::Special::Error::InvalidInput'] );
isa_ok( dies { bessel_j_zero( -1, 1 ) }, ['Math::RiceMath::Special::Error::InvalidInput'] );
my $error = dies { bessel_j_zero( 101, 1 ) };
isa_ok( $error, ['Math::RiceMath::Special::Error'] );
like( $error->reason, qr/not[ ]supported/xms, 'not supported reaches the caller with text' );

done_testing;
<<<<<<< HEAD
=======

>>>>>>> 0356db24b13373358c17de4c48119e77ad5cd615
1;
