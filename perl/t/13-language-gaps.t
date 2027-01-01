package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Special ();

# Given the assigned scalar functions, when looked up, then each binding exists.
for my $name (qw(bessel_in bessel_ine bessel_jn bessel_kn bessel_kne bessel_yn
    cos_integral cos_integral_cin cosh_integral expint_ei expint_ei_scaled expint_ein)) {
    ok( Math::RiceMath::Special->can($name), "$name exists" );
}
done_testing;
1;
