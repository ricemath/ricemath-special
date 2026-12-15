package main;
## no critic (Subroutines::ProtectPrivateSubs) -- Detect library absence with the same discovery as public calls.
use 5.020;
use strict;
use warnings;
use autodie;
use Test2::V0;
use Carp       qw(croak);
use File::Find qw(find);
use File::Spec;
use File::Temp qw(tempfile);
use FindBin    qw($Bin);
use lib "$Bin/../lib";
use Pod::Checker;
use Math::RiceMath::Special ();

my $dist = File::Spec->catdir( $Bin,  '..' );
my $lib  = File::Spec->catdir( $dist, 'lib' );

sub read_file {
    my ($path) = @_;
    open my $handle, '<', $path;
    local $/ = undef;
    my $text = <$handle>;
    close $handle;
    return $text;
}

# Given all installed modules, when checked, then POD has no errors or warnings.
my @modules;
find(
    {   no_chdir => 1,
        wanted   => sub { push @modules, $File::Find::name if -f $_ && /[.]pm\z/xms; },
    },
    $lib
);
ok( @modules > 0, 'modules found' );
for my $module ( sort @modules ) {
    my ( $diagnostics, $path ) = tempfile( UNLINK => 1 );
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file( $module, $diagnostics );
    close $diagnostics;
    is( $checker->num_errors,   0, "$module POD errors" );
    is( $checker->num_warnings, 0, "$module POD warnings" );
    note( read_file($path) ) if $checker->num_errors || $checker->num_warnings;
}

my $source = read_file( File::Spec->catfile( $lib, qw(Math RiceMath Special.pm) ) );
my ( undef, $pod ) = split /^__END__$/xms, $source, 2;
$pod //= q{};

# Given the public POD, when headings are read, then all CPAN sections are in order.
my @headings = $pod =~ /^=head1\s+([^\n]+)$/gxms;
is( \@headings,
    [   'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
        'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
        'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
        'COPYRIGHT AND LICENSE'
    ],
    '13 CPAN sections in order'
);
like( $pod, qr{https://justanyone[.]com}xms, 'copyright holder home page' );

# Given every optional export, when POD is read, then its section has documentation.
my %sections = $pod =~ /^=head2\s+(\w+)\s*\n(.*?)(?=^=head[12]\b|^=cut\b|\z)/gxms;
for my $name (@Math::RiceMath::Special::EXPORT_OK) {
    my $body = $sections{$name} // q{};
    $body =~ s/^=\w+[^\n]*//gxms;
    like( $body, qr/\S/xms, "$name has non-empty POD" );
}

# Given the synopsis, when extracted, then it is a complete program with function calls.
my ($synopsis) = $pod =~ /^=head1\s+SYNOPSIS\s*\n(.*?)(?=^=head1\b|\z)/xms;
my @code       = ( $synopsis // q{} ) =~ /^[ ]{4}([^\n]*)$/gxms;
my $code       = join "\n", @code;
like( $code, qr/use\s+strict\s*;/xms,                      'synopsis uses strict' );
like( $code, qr/use\s+warnings\s*;/xms,                    'synopsis uses warnings' );
like( $code, qr/use\s+Math::RiceMath::Special\s+qw[(]/xms, 'synopsis imports functions' );
my @calls = grep { $code =~ /\b\Q$_\E\s*[(]/xms } @Math::RiceMath::Special::EXPORT_OK;
ok( @calls >= 2, 'synopsis calls representative functions, beyond VERSION' );
unlike( $code, qr/\$(?:Math::RiceMath::Special::)?VERSION\b/xms,
    'synopsis shows function results' );

# Given a native library, when the extracted synopsis runs, then it prints results.
my $missing = dies { Math::RiceMath::Special::_library_path(); };
SKIP: {
    if ($missing) {
        croak $missing
            if $ENV{RICEMATH_SPECIAL_LIB}
            || !$missing->isa('Math::RiceMath::Special::Error::LibraryNotFound');
        skip 'native library not installed', 2;
    }
    my ( $script, $path ) = tempfile( SUFFIX => '.pl', UNLINK => 1 );
    print {$script} "$code\n";
    close $script;
    open my $pipe, '-|', $^X, "-I$lib", $path;
    my $output = do { local $/ = undef; <$pipe> };
    close $pipe;
    is( $?, 0, 'extracted synopsis exits 0' );
    like( $output, qr/\S/xms, 'extracted synopsis prints results' );
}

# Given Changes, when read, then it names the module version without an optional v.
my $changes = File::Spec->catfile( $dist, 'Changes' );
ok( -f $changes, 'Changes exists' );
my $version = $Math::RiceMath::Special::VERSION;
$version =~ s/\Av//xms;
like( read_file($changes), qr/\bv?\Q$version\E\b/xms, 'Changes mentions current version' );

done_testing;
1;
