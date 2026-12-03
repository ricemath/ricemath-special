package main;

use 5.020;
use strict;
use warnings;
use autodie;

use Test2::V0;
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($Bin);
use Cwd        qw(getcwd);

my $make = $ENV{MAKE} // 'make';
my $have = system("$make --version >/dev/null 2>&1") == 0;
skip_all('make is missing') if !$have;

my $dist = File::Spec->catdir( $Bin, '..' );
my $tmp  = tempdir( CLEANUP => 1 );
my $copy = File::Spec->catdir( $tmp, 'perl' );

# Given a copy of the dist outside the tree, when built, then distcheck and dist work.
system( 'cp', '-R', $dist, $copy );
my $start = getcwd();
chdir $copy;
is( system( $^X,   'Makefile.PL' ) >> 8, 0, 'perl Makefile.PL' );
is( system( $make, 'distcheck' ) >> 8,   0, 'make distcheck' );
is( system( $make, 'dist' ) >> 8,        0, 'make dist' );
my @tarballs = glob 'Math-RiceMath-Special-*.tar.gz';
is( scalar @tarballs, 1, 'one tarball made' );
chdir $start;

done_testing;

1;
