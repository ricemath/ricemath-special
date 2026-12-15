package main;
## no critic (Subroutines::ProtectPrivateSubs) -- Use public-call discovery to skip only an absent library.
use 5.020;
use strict;
use warnings;
use autodie;
use Test2::V0;
use File::Find qw(find);
use File::Temp qw(tempfile);
use FindBin    qw($Bin);
use lib "$Bin/../lib";
use Pod::Checker;
use Math::RiceMath::Special ();

sub read_file {
    open my $handle, '<', $_[0];
    local $/ = undef;
    return <$handle>;
}

# Given every module, when parsed, then POD has no errors or warnings.
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !/[.]pm\z/xms || !-f $_;
            my $checker = Pod::Checker->new( -warnings => 2 );
            $checker->parse_from_file( $_, \*STDERR );
            is( [ $checker->num_errors, $checker->num_warnings ], [ 0, 0 ], "$_ POD" );
        }
    },
    "$Bin/../lib"
);
my ( undef, $pod ) = split /^__END__$/xms, read_file("$Bin/../lib/Math/RiceMath/Special.pm"), 2;

# Given the main POD, when inspected, then sections and all exports have documentation.
is( [ $pod =~ /^=head1\s+([^\n]+)$/gxms ],
    [   'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
        'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
        'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
        'COPYRIGHT AND LICENSE'
    ],
    '13 CPAN sections in order'
);
like( $pod, qr{https://justanyone[.]com}xms, 'copyright home page' );
my %sections = $pod =~ /^=head2\s+(\w+)\s*\n(.*?)(?=^=head[12]\b|^=cut\b|\z)/gxms;
like( $sections{$_} // q{}, qr/\S/xms, "$_ has documentation" )
    for @Math::RiceMath::Special::EXPORT_OK;
my ($synopsis) = $pod =~ /^=head1\s+SYNOPSIS\s*\n(.*?)(?=^=head1\b|\z)/xms;
my $code       = join "\n", $synopsis =~ /^[ ]{4}([^\n]*)$/gxms;
my @calls      = grep { $code =~ /\b\Q$_\E\s*[(]/xms } @Math::RiceMath::Special::EXPORT_OK;
ok( @calls >= 2, 'synopsis calls functions beyond VERSION' );

# Given a library, when the extracted program runs, then it prints results.
my $available = eval { Math::RiceMath::Special::_library_path(); 1; };
my $missing   = $@;
SKIP: {
    skip 'native library not installed', 2
        if !$available
        && !$ENV{RICEMATH_SPECIAL_LIB}
        && ref $missing
        && $missing->isa('Math::RiceMath::Special::Error::LibraryNotFound');
    my ( $script, $path ) = tempfile( UNLINK => 1 );
    print {$script} "$code\n";
    close $script;
    open my $pipe, '-|', $^X, "-I$Bin/../lib", $path;
    my $output = do { local $/ = undef; <$pipe> };
    close $pipe;
    is( $?, 0, 'synopsis exits 0' );
    like( $output, qr/\S/xms, 'synopsis prints results' );
}

# Given Changes, when read, then it names the current version.
( my $version = $Math::RiceMath::Special::VERSION ) =~ s/\Av//xms;
like( read_file("$Bin/../Changes"), qr/\bv?\Q$version\E\b/xms, 'Changes exists and names version' );
done_testing;
1;
