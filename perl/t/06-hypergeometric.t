use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Special qw(hyp2f1 polylog fermi_dirac bose_einstein hyp1f1);

# Replay of the reference files of tests/data, read in place.
sub rows {
    my ($path) = @_;
    open my $fh, '<', "tests/data/$path" or die "cannot read $path: $!";
    my @lines = grep { !/^\#/xms && /\S/xms } map { chomp; $_ } <$fh>;
    close $fh or die "close $path: $!";
    return @lines;
}

sub close_to {
    my ( $got, $want, $tol ) = @_;
    my $scale = abs $want;
    $scale = 1e-300 if $scale < 1e-300;
    return abs( $got - $want ) <= $tol * $scale;
}

my $checked = 0;
for my $line ( rows('hyp2f1/hyp2f1_core.tsv') ) {
    my @c = split /\t/xms, $line;
    next if $c[0] ne 'hyp2f1';
    my $got = eval { hyp2f1( @c[ 1 .. 4 ] ) };
    if ( defined $got ) { ok( close_to( $got, $c[5], 1e-12 ), 'hyp2f1' ) or diag $line; $checked++ }
    else { isa_ok( $@, ['Math::RiceMath::Special::Error::NoValue'], 'not supported' ) }
}
cmp_ok( $checked, '>', 500, 'hyp2f1 rows replayed' );

$checked = 0;
for my $line ( rows('polylog/polylog.tsv') ) {
    my @c = split /\t/xms, $line;
    next if @c < 6 || $c[3] ne q{-} || $c[0] !~ /\A(?:polylog|fermi_dirac|bose_einstein)\z/xms;
    my $f   = Math::RiceMath::Special->can( $c[0] );
    my $got = eval { $f->( $c[1], $c[2] ) };
    if ( defined $got ) { ok( close_to( $got, $c[4], $c[5] ), $c[0] ) or diag $line; $checked++ }
    else { isa_ok( $@, ['Math::RiceMath::Special::Error::NoValue'], 'not supported' ) }
}
cmp_ok( $checked, '>', 300, 'polylog rows replayed' );

like( dies { hyp1f1( 'nan', 1, 1 ) }, qr/invalid_input/xms, 'invalid input dies with a message' );
like( dies { polylog( -1.5, -5 ) }, qr/no_value/xms, 'not supported dies with a message' );
done_testing;
