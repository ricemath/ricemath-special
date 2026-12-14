package main;

use 5.020;
use strict;
use warnings;
use autodie;

use Test2::V0;
use File::Find qw(find);
use File::Spec;
use FindBin            qw($Bin);
use version            ();
use ExtUtils::Manifest qw(maniread);

# Given the dist, when loaded, then its module and metadata are available.
ok( lives { require Math::RiceMath::Special; }, 'module loads' );

my $dist = File::Spec->catdir( $Bin,  '..' );
my $root = File::Spec->catdir( $dist, '..' );

sub read_file {
    my ($path) = @_;
    open my $handle, '<', $path;
    local $/ = undef;
    my $text = <$handle>;
    close $handle;
    return $text;
}

# Given MANIFEST, when compared with the dist, then both list the same files.
my @manifest = grep { !/\AMETA[.](?:yml|json)\z/xms }
    keys %{ maniread( File::Spec->catfile( $dist, 'MANIFEST' ) ) };
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $_;
            my $relative = File::Spec->abs2rel( $_, $dist );
            my $metadata = qr/(?:META[.](?:yml|json)|MYMETA[.].*)/xms;
            my $build    = qr/(?:Makefile|pm_to_blib|blib[\\\/].*)/xms;
            return if $relative =~ /\A(?:$metadata|$build)\z/xms;
            push @files, $relative;
        },
    },
    $dist
);
is( [ sort @manifest ], [ sort @files ], 'MANIFEST lists every dist file exactly once' );
for my $entry (@manifest) {
    ok( -f File::Spec->catfile( $dist, $entry ), "MANIFEST entry exists: $entry" );
}

# Given the repository workflow, when inspected, then CPAN uploads are tag-only.
my $workflow_path = File::Spec->catfile( $root, '.github', 'workflows', 'cpan.yml' );
ok( -f $workflow_path, 'CPAN workflow exists' );
my $workflow = read_file($workflow_path);
like( $workflow, qr/^on:\n  push:\n    tags: \['v\*', 'perl-v\*'\]\n  workflow_dispatch:/m,
    'workflow runs for v and perl-v tags and manual dispatch' );
like( $workflow, qr/^  publish:\n(?:(?!^  [A-Za-z][\w-]*:\n).)*?^    environment: cpan$/ms,
    'publish job uses the cpan environment' );
like( $workflow, qr/fastapi[.]metacpan[.]org\/v1\/release\/Math-RiceMath-Special-/,
    'publish checks MetaCPAN for an existing release' );
like( $workflow, qr/^    if: github[.]event_name == 'push' && \(startsWith\(github[.]ref, 'refs\/tags\/v'\) \|\| startsWith\(github[.]ref, 'refs\/tags\/perl-v'\)\)/m,
    'publish is gated on tag pushes' );
like( $workflow, qr/cpan-upload -u "\$PAUSE_USER" -p "\$PAUSE_PASSWORD"/,
    'publish uploads with cpan-upload' );

# Given Cargo metadata, when compared, then the Perl version matches the crate.
ok( version::is_strict($Math::RiceMath::Special::VERSION), 'strict CPAN version' );
my $cargo_path = File::Spec->catfile( $root, 'Cargo.toml' );
if ( -f $cargo_path ) {
    my $cargo     = read_file($cargo_path);
    my ($package) = $cargo   =~ /\[package\]\s* (.*?) (?:\n\[|\z)/xms;
    my ($version) = $package =~ /^version\s*=\s*"([^"]+)"/xms;
    ok( defined $version, 'Cargo package version is present' );
    my $perl_version = $Math::RiceMath::Special::VERSION;
    $perl_version =~ s/\Av//xms;
    is( $perl_version, $version, 'Perl version equals Cargo version' );
}

done_testing;

1;
