package main;
use 5.020;
use strict;
use warnings;
use autodie;
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use Math::RiceMath::Special ();

my $root = File::Spec->catdir( $Bin, '..', '..' );
skip_all('repository checkout required') if !-e File::Spec->catfile( $root, '.git' );
skip_all('native library not installed')
    if !$ENV{RICEMATH_SPECIAL_LIB}
    && dies { Math::RiceMath::Special::_library_path(); };    ## no critic (Subroutines::ProtectPrivateSubs) -- Test the internal discovery.

# Given the Struve fixtures made by the oracle, when Perl calls C, then each row meets |y-o| <= k eps scale.
for my $case ( [ q{}, 'struve.tsv', 2**-52 ], [ '_f32', 'struve_f32.tsv', 2**-23 ] ) {
    my ( $suffix, $file, $eps ) = @{$case};
    my $path = File::Spec->catfile( $root, 'tests', 'data', 'struve', $file );
    open my $handle, '<', $path;
    my @lines = <$handle>;
    close $handle;
    my @columns;
    my $rows = 0;
    for my $line (@lines) {
        chomp $line;
        next if $line =~ /\A\#/xms;
        my @fields = split /\t/xms, $line;
        if ( !@columns ) { @columns = @fields; next; }
        my %row;
        @row{@columns} = @fields;
        my $call = Math::RiceMath::Special->can( $row{function} . $suffix );
        ok( $call, "$row{function}$suffix exists" );
        next if !$call;
        my $x = $row{a1} =~ /\Anan\z/xmsi ? 9**9**9 / 9**9**9 : 0 + $row{a1};
        $x = $row{a1} eq 'inf' ? 9**9**9 : $row{a1} eq '-inf' ? -9**9**9 : $x;
        $rows++;

        if ( $row{error} ne q{-} ) {
            my ($kind) = split /:/xms, $row{error};
            my $error  = dies { $call->($x); };
            ok( $error && $error->isa("Math::RiceMath::Special::Error::$kind"),
                "$row{function}$suffix($row{a1}) throws $kind" );
            next;
        }
        my $y     = $call->($x);
        my $bound = $row{k} * $eps * $row{scale};
        ok( abs( $y - $row{o} ) <= $bound, "$row{function}$suffix($row{a1}) within the bound" );
    }
    ok( $rows > 0, "$file has rows" );
}

# Given zero and the parity rules, when called, then the Rust identities hold.
is( Math::RiceMath::Special::struve_h0(0),    0,                                        'H0 zero' );
is( Math::RiceMath::Special::struve_l1(0),    0,                                        'L1 zero' );
is( Math::RiceMath::Special::struve_h0(-2.5), -Math::RiceMath::Special::struve_h0(2.5), 'H0 odd' );
is( Math::RiceMath::Special::struve_h1(-2.5), Math::RiceMath::Special::struve_h1(2.5),  'H1 even' );
ok( dies { Math::RiceMath::Special::struve_l0(800) }, 'L0 overflow throws' );
ok( dies { Math::RiceMath::Special::struve_h0() },    'wrong argument count throws' );

done_testing;
1;
