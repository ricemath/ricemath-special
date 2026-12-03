package Math::RiceMath::Special::FFI;
## no critic (Modules::ProhibitMultiplePackages) -- ABI detail record shares its internal loader file.
package Math::RiceMath::Special::FFI::Detail;
use 5.020;
use strict;
use warnings;

sub layout {
    require FFI::Platypus::Record;
    FFI::Platypus::Record->import;
    return FFI::Platypus::Record::record_layout_1(
        'sint32'      => 'code',
        'uint32'      => 'set',
        'uint64'      => 'expected',
        'uint64'      => 'found',
        'uint64'      => 'index',
        'double'      => 'expected_value',
        'double'      => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason',
    );
}

package Math::RiceMath::Special::FFI;
## no critic (Modules::ProhibitMultiplePackages) -- ABI detail record shares its internal loader file.
package Math::RiceMath::Special::FFI::Detail;
use 5.020;
use strict;
use warnings;
use FFI::Platypus::Record;
record_layout_1(
    'sint32'      => 'code',
    'uint32'      => 'set',
    'uint64'      => 'expected',
    'uint64'      => 'found',
    'uint64'      => 'index',
    'double'      => 'expected_value',
    'double'      => 'found_value',
    'string(32)'  => 'field',
    'string(128)' => 'reason',
);

package Math::RiceMath::Special::FFI;
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::Special::Error;
my $ffi;

sub instance {
    return $ffi if $ffi;
    my $extension = $^O eq 'darwin' ? 'dylib' : 'so';
    my $fallback  = File::Spec->rel2abs(
        File::Spec->catfile(
            dirname(__FILE__), qw(.. .. .. .. .. target release),
            "libricemath_special_capi.$extension"
        )
    );
    my $override = $ENV{RICEMATH_SPECIAL_LIB};
    my $path     = defined $override ? $override : $fallback;
    if ( !-f $path ) {
        Math::RiceMath::Special::Error::LibraryNotFound->throw(
                  message => 'C library not found: RICEMATH_SPECIAL_LIB='
                . ( defined $override ? $override : '(unset)' )
                . "; fallback=$fallback" );
    }
    require FFI::Platypus;
    Math::RiceMath::Special::FFI::Detail::layout();
    my $loaded = FFI::Platypus->new( api => 2 );
    $loaded->lib($path);
    $loaded->type( 'record(Math::RiceMath::Special::FFI::Detail)*' => 'detail' );
    $ffi = $loaded;
    return $ffi;
}
1;
__END__
=head1 NAME

Math::RiceMath::Special::FFI - Internal C library loader and ABI records

=cut
