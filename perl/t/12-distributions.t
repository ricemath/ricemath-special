package main;

use 5.020;
use strict;
use warnings;
use autodie;

use Carp qw(croak);
use Test2::V0;
use File::Spec;
use FindBin                 qw($Bin);
use Math::RiceMath::Special ();

my $file = File::Spec->catfile( $Bin, '..', '..', 'tests', 'data', 'distributions',
    'distributions.tsv' );
skip_all('repository checkout required') if !-e $file;

sub dnumber {
    my ($text) = @_;
    return 9**9**9   if $text eq 'inf';
    return -9**9**9  if $text eq '-inf';
    return 'nan' + 0 if $text eq 'nan';
    return $text + 0;
}

# Given the reference rows, when each function runs, then it is within the tolerance of its row.
open my $handle, '<', $file;
my @lines = <$handle>;
close $handle;
my ( $count, $errors ) = ( 0, 0 );
for my $line (@lines) {
    chomp $line;
    next if $line eq q{} || $line =~ /\A\#/xms || $line =~ /\Afunction/xms;
    my @row      = split /\t/xms, $line;
    my $function = Math::RiceMath::Special->can( $row[0] ) or croak "no function $row[0]";
    my $three    = $row[0] =~ /\A(?:gamma_dist|f_quantile|binomial|neg_binomial)/xms;
    my @args     = map { $_ eq q{-} ? 0.5 : dnumber($_) } @row[ 1 .. ( $three ? 3 : 2 ) ];
    if ( $row[7] ne q{-} ) {
        ok( dies { $function->(@args) }, "error row $line" );
        $errors++;
        next;
    }
    my $got  = $function->(@args);
    my $want = $row[4] + 0;
    my $err  = $want == 0 ? abs $got : abs( ( $got - $want ) / $want );
    if ( $err > $row[6] + 0 ) { fail("$line got $got"); }
    $count++;
}
ok( $count >= 1000, "replayed $count rows" );
ok( $errors >= 1,   "error rows $errors" );

# Given a degrees of freedom of zero or less, when called, then InvalidInput is thrown.
isa_ok(
    dies { Math::RiceMath::Special::chi2_cdf( 1, -1 ) },
    ['Math::RiceMath::Special::Error::InvalidInput'],
    'invalid input'
);

done_testing;

1;
