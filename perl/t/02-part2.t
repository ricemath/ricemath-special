package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Special ();
# Given the public API, when loaded, then all 46 precision variants exist.
my @names = qw(erf erfc erfcx dawson erfi ln_erfc normal_cdf ln_normal_cdf erf_inv erfc_inv normal_quantile normal_quantile_upper ln_normal_quantile gamma ln_gamma gamma_sign beta ln_beta gamma_ratio pochhammer binomial ln_binomial ln_pochhammer);
for my $name (@names) {
    for my $suffix ( q{}, q{_f32} ) {
        ok( Math::RiceMath::Special->can( $name . $suffix ), $name . $suffix );
    }
}
done_testing;
1;
