package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use Math::RiceMath::Special qw(erf beta binomial_cdf expint_en erf_f32 normal_quantile);

skip_all('repository checkout required') if !-e File::Spec->catfile( $Bin, '..', '..', '.git' );
skip_all('native library not installed')
    if !$ENV{RICEMATH_SPECIAL_LIB}
    && dies {
    Math::RiceMath::Special::_library_path();
    };    ## no critic (Subroutines::ProtectPrivateSubs) -- Test the internal discovery.

# Given a record and a plain number, when beta runs, then value bits equal the plain result and the gradient has one entry per argument.
my $r = beta( { value => 2, std_dev => 0.1 }, 3 );
is( $r->{value},                beta( 2, 3 ), 'value bits match the plain call' );
is( scalar @{ $r->{gradient} }, 2,            'gradient has one entry per argument' );
ok( abs( $r->{std_dev} - abs( $r->{gradient}[0] ) * 0.1 ) < 1e-12,
    'deviation follows the gradient' );

# Given an all-exact record, when erf runs, then the deviation is 0.
is( erf( { value => 0.5, std_dev => 0 } )->{std_dev}, 0, 'zero deviation stays zero' );

# Given exact leading inputs, when binomial_cdf runs, then their gradient entries are 0.
my $b = binomial_cdf( 2, 5, { value => 0.5, std_dev => 0.01 } );
is( [ @{ $b->{gradient} }[ 0, 1 ] ], [ 0, 0 ], 'exact inputs have gradient 0' );
my $e = expint_en( 1, { value => 1.5, std_dev => 0.1 } );
is( scalar @{ $e->{gradient} }, 2, 'expint_en gradient covers n and x' );

# Given bad records, when a function runs, then the error names the reason.
like( dies { erf( { value => 0.5, std_dev => -1 } ); },
    qr/std_dev/xms, 'negative deviation names std_dev' );
like( dies { erf( { value => 0.5, std_dev => 9**9**9 } ); },
    qr/std_dev/xms, 'infinite deviation names std_dev' );
like( dies { erf( { value => 0.5, std_dev => 0.1, gradient => [1] } ); },
    qr/correlations/xms, 'Uncertain-like record is rejected' );
like(
    dies { binomial_cdf( { value => 2, std_dev => 1 }, 5, 0.5 ); },
    qr/must[ ]be[ ]0/xms,
    'exact input needs deviation 0'
);

# Given an input two deviations from its range, when the call runs, then carp reports near_limit.
my @warnings;
{
    local $SIG{__WARN__} = sub { push @warnings, @_ };
    my $q = normal_quantile( { value => 0.99, std_dev => 0.01 } );
    ok( defined $q->{value}, 'complete result near the limit' );
}
like( "@warnings", qr/near_limit:[ ]p/xms, 'carp names near_limit and the input' );

# Given the f32 form, when a record is passed, then the f32 core runs.
is( erf_f32( { value => 0.5, std_dev => 0.01 } )->{value}, erf_f32(0.5), 'f32 value bits match' );
done_testing;
1;
