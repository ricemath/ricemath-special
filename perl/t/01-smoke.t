package main;
use 5.020;
use strict;
use warnings;
use autodie;
use Test2::V0;
use version ();
use File::Spec;
use File::Temp qw(tempdir);
use Math::RiceMath::Special ();

# Given the distribution version, when parsed, then it is a strict dotted version.
is( $Math::RiceMath::Special::VERSION, 'v0.1.1', 'release version' );
ok( version::is_strict($Math::RiceMath::Special::VERSION), 'strict CPAN version' );

# Given a platform, when names are selected, then its native filenames are used.
is( [ Math::RiceMath::Special::_library_names('MSWin32') ],
    [qw(ricemath_special_capi.dll libricemath_special_capi.dll)], 'Windows names' );
is( [ Math::RiceMath::Special::_library_names('darwin') ],
    ['libricemath_special_capi.dylib'], 'macOS name' );
is( [ Math::RiceMath::Special::_library_names('linux') ],
    ['libricemath_special_capi.so'], 'Linux name' );

done_testing;
1;
