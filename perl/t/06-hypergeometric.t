package main;
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
use File::Spec;
use Test2::V0;
use Math::RiceMath::Special qw(hyp2f1 polylog fermi_dirac bose_einstein hyp1f1);

skip_all('repository checkout required') if !-e File::Spec->catfile( $Bin, '..', '..', '.git' );
skip_all('native library not installed')
    if !$ENV{RICEMATH_SPECIAL_LIB}
    && dies {
    Math::RiceMath::Special::_library_path();
    };    ## no critic (Subroutines::ProtectPrivateSubs) -- Test the internal discovery.

# Replay of the reference files of tests/data, read in place.
sub rows {
    my ($path) = @_;
    my $file = File::Spec->catfile( $Bin, '..', '..', 'tests', 'data', split m{/}xms, $path );
    open my $fh, '<', $file or croak "cannot read $path: $!";
    my @lines;
    while ( my $line = <$fh> ) {
        chomp $line;
        push @lines, $line if $line !~ /^\#/xms && $line =~ /\S/xms;
    }
    close $fh or croak "close $path: $!";
    return @lines;
}

sub close_to {
    my ( $got, $want, $tol ) = @_;
    my $scale = abs $want;
    $scale = 1e-300 if $scale < 1e-300;
    return abs( $got - $want ) <= $tol * $scale;
}

sub check_row {
    my ( $got, $error, $want, $tol, $line ) = @_;
    if ( defined $got ) {
        ok( close_to( $got, $want, $tol ), 'row matches' ) or diag $line;
        return 1;
    }
    isa_ok( $error, ['Math::RiceMath::Special::Error::NoValue'], 'not supported' );
    return 0;
}

my $checked = 0;
for my $line ( rows('hyp2f1/hyp2f1_core.tsv') ) {
    my @c = split /\t/xms, $line;
    next if $c[0] ne 'hyp2f1';
    my $got = eval { hyp2f1( @c[ 1 .. 4 ] ) };
    $checked += check_row( $got, $@, $c[5], 1e-12, $line );
}
cmp_ok( $checked, '>', 500, 'hyp2f1 rows replayed' );

$checked = 0;
for my $line ( rows('polylog/polylog.tsv') ) {
    my @c = split /\t/xms, $line;
    next if @c < 6 || $c[3] ne q{-} || $c[0] !~ /\A(?:polylog|fermi_dirac|bose_einstein)\z/xms;
    my $f   = Math::RiceMath::Special->can( $c[0] );
    my $got = eval { $f->( $c[1], $c[2] ) };
    $checked += check_row( $got, $@, $c[4], $c[5], $line );
}
cmp_ok( $checked, '>', 300, 'polylog rows replayed' );

like( dies { hyp1f1( 'nan', 1, 1 ) }, qr/invalid_input/xms, 'invalid input dies with a message' );
like( dies { polylog( -1.5, -5 ) },   qr/no_value/xms,      'not supported dies with a message' );
done_testing;
1;
