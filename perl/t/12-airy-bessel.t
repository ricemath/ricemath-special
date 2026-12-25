package main;
use 5.020;
use strict;
use warnings;
use autodie;
use Test2::V0;
use File::Spec;
use FindBin qw($Bin);
use Math::RiceMath::Special qw(
    airy airy_scaled airy_ai_zeros airy_aip_zeros airy_bi_zeros airy_bip_zeros
    airy_ai airy_aip airy_bi airy_bip airy_aie airy_aipe airy_bie airy_bipe
    bessel_j0 bessel_j1 bessel_y0 bessel_y1 bessel_i0 bessel_i1 bessel_i0e bessel_i1e
    bessel_k0 bessel_k1 bessel_k0e bessel_k1e
    bessel_j_fill bessel_y_fill bessel_i_fill bessel_ie_fill bessel_k_fill bessel_ke_fill
    spherical_bessel_j spherical_bessel_y
);

skip_all('repository checkout required')
    if !-e File::Spec->catfile( $Bin, '..', '..', '.git' );
my $loaded = eval { Math::RiceMath::Special::_library_path(); 1 };    ## no critic (Subroutines::ProtectPrivateSubs) -- Probe for the C library.
skip_all('C library not found') if !$loaded;

my $data = File::Spec->catdir( $Bin, '..', '..', 'tests', 'data' );

my %single = (
    airy_ai => \&airy_ai, airy_aip => \&airy_aip, airy_bi => \&airy_bi, airy_bip => \&airy_bip,
    airy_aie => \&airy_aie, airy_aipe => \&airy_aipe, airy_bie => \&airy_bie,
    airy_bipe => \&airy_bipe,
    airy => sub { ( airy( $_[0] ) )[0] }, airy_scaled => sub { ( airy_scaled( $_[0] ) )[0] },
    airy_ai_zeros  => sub { ( airy_ai_zeros( $_[0] ) )[-1] },
    airy_aip_zeros => sub { ( airy_aip_zeros( $_[0] ) )[-1] },
    airy_bi_zeros  => sub { ( airy_bi_zeros( $_[0] ) )[-1] },
    airy_bip_zeros => sub { ( airy_bip_zeros( $_[0] ) )[-1] },
);
my %order = (
    bessel_j0 => \&bessel_j0, bessel_j1 => \&bessel_j1, bessel_y0 => \&bessel_y0,
    bessel_y1 => \&bessel_y1, bessel_i0 => \&bessel_i0, bessel_i1 => \&bessel_i1,
    bessel_i0e => \&bessel_i0e, bessel_i1e => \&bessel_i1e, bessel_k0 => \&bessel_k0,
    bessel_k1 => \&bessel_k1, bessel_k0e => \&bessel_k0e, bessel_k1e => \&bessel_k1e,
    spherical_bessel_j => \&spherical_bessel_j, spherical_bessel_y => \&spherical_bessel_y,
);
my %fill = (
    bessel_j_fill => \&bessel_j_fill, bessel_y_fill => \&bessel_y_fill,
    bessel_i_fill => \&bessel_i_fill, bessel_ie_fill => \&bessel_ie_fill,
    bessel_k_fill => \&bessel_k_fill, bessel_ke_fill => \&bessel_ke_fill,
);

sub rows {
    my ($file) = @_;
    open my $handle, '<', File::Spec->catfile( $data, @{$file} );
    my @lines = grep { !/\A\#/xms } <$handle>;
    close $handle;
    shift @lines;
    chomp @lines;
    return map { [ split /\t/xms, $_, -1 ] } @lines;
}

# Given the reference rows, when each new function runs, then it is within k eps scale of the reference.
for my $pair ( [ 'f64', q{}, 2.220446049250313e-16 ], [ 'f32', '_f32', 1.1920928955078125e-07 ] ) {
    my ( $label, $suffix, $eps ) = @{$pair};
    my ( $airy, $bessel ) = ( "airy$suffix", "bessel$suffix" );
    $airy   = $label eq 'f32' ? 'airy_f32.tsv'   : 'airy.tsv';
    $bessel = $label eq 'f32' ? 'bessel_f32.tsv' : 'bessel.tsv';
    my ( $checked, @bad ) = (0);
    for my $row ( rows( [ 'airy', $airy ] ), rows( [ 'bessel', $bessel ] ) ) {
        my ( $name, @rest ) = @{$row};
        my ( $n, $x, $error, $o, $scale, $k );
        if ( exists $single{$name} ) { ( $x, $error, $o, undef, $scale, $k ) = @rest; }
        elsif ( exists $order{$name} || exists $fill{$name} ) {
            ( $n, $x, $error, $o, undef, $scale, $k ) = @rest;
        }
        else { next; }
        next if $error ne q{-};
        my $call = $suffix ? "$name$suffix" : $name;
        my $got;
        if ( $single{$name} && $name =~ /_zeros\z/xms ) {
            no strict 'refs';
            $got = ( &{"Math::RiceMath::Special::$call"}( int $x ) )[-1];
        }
        elsif ( $single{$name} && $name =~ /\Aairy(?:_scaled)?\z/xms ) {
            no strict 'refs';
            $got = ( &{"Math::RiceMath::Special::$call"}($x) )[0];
        }
        elsif ( $single{$name} ) { no strict 'refs'; $got = &{"Math::RiceMath::Special::$call"}($x); }
        elsif ( $order{$name} ) {
            no strict 'refs';
            my $f = "Math::RiceMath::Special::$call";
            $got = $name =~ /\Aspherical/xms ? &{$f}( $n, $x ) : &{$f}($x);
        }
        else { no strict 'refs'; $got = ( &{"Math::RiceMath::Special::$call"}( $x, $n + 1 ) )[$n]; }
        my $bound = $k * $eps * $scale;
        $checked++;
        push @bad, "$name $label n=" . ( $n // q{-} ) . " x=$x: $got vs $o" if abs( $got - $o ) > $bound;
    }
    ok( $checked > 100, "$label rows were read" );
    is( \@bad, [], "$label values match the reference data" );
}

# Given an invalid input, when a new function is called, then the caller gets InvalidInput.
my $nan = 9**9**9 / 9**9**9;
for my $call (
    [ airy_ai     => sub { airy_ai($nan) } ],
    [ airy        => sub { airy($nan) } ],
    [ bessel_j0   => sub { bessel_j0($nan) } ],
    [ spherical_bessel_j => sub { spherical_bessel_j( 1, $nan ) } ],
    [ bessel_j_fill      => sub { bessel_j_fill( $nan, 3 ) } ],
    [ bessel_j_fill_len  => sub { bessel_j_fill( 1, -1 ) } ],
    [ airy_ai_zeros_len  => sub { airy_ai_zeros('x') } ],
    [ measured           => sub { bessel_j0( { value => 1, std_dev => 0.1 } ) } ],
    [ argument_count     => sub { airy() } ],
    )
{
    my ( $name, $code ) = @{$call};
    ok( dies { $code->() }, "$name throws" );
    isa_ok( $@, ['Math::RiceMath::Special::Error::InvalidInput'], "$name throws InvalidInput" );
}

done_testing;
1;
