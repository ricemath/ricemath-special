package main;

use 5.020;
use strict;
use warnings;
use autodie;

use Test2::V0;
use File::Spec;
use File::Temp ();
use FindBin    qw($Bin);

skip_all('repository checkout required')
    if !-e File::Spec->catfile( $Bin, '..', '..', '.git' );

my $dist   = File::Spec->catdir( $Bin,  '..' );
my $root   = File::Spec->catdir( $dist, '..' );
my $script = File::Spec->catfile( $dist, 'examples', 'example.pl' );
my $doc    = File::Spec->catfile( $root, 'docs',     'perl.md' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';

sub read_file {
    my ($path) = @_;
    open my $handle, '<', $path;
    local $/ = undef;
    my $text = <$handle>;
    close $handle;
    return $text;
}

my $text = read_file($doc);

# Given the example, when run, then its output equals the text block after the marker.
open my $pipe, '-|', $^X, "-I$dist/lib", $script;
my $output = do { local $/ = undef; <$pipe> };
close $pipe;
is( $?, 0, 'example exits 0' );
my $at = index $text, $marker;
ok( $at >= 0, 'document has the output marker' );
my ($expected) = substr( $text, $at + length $marker ) =~ /\A\s*```text\n(.*?)```/xms;
ok( defined $expected, 'text block follows the marker' );
my @got  = split /\n/xms, $output;
my @want = split /\n/xms, $expected // q{};

for my $i ( 0 .. ( @got > @want ? $#got : $#want ) ) {
    is( $got[$i], $want[$i], 'output line ' . ( $i + 1 ) );
}

# Given the document, when its perl block is read, then it equals the script.
my ($block) = $text =~ /```perl\n(\#!.*?)```/xms;
is( $block, read_file($script), 'perl block equals the script' );

# Given the module, when its export list is read, then the document names every name.
require Math::RiceMath::Special;
my @missing = grep { index( $text, "`$_`" ) < 0 } @Math::RiceMath::Special::EXPORT_OK;
is( \@missing, [], 'document names every EXPORT_OK name' );

# Given each example of the document with an output, when it is written to a file as it is and run with perl, then its output equals the text block after it.
my $lib       = File::Spec->catdir( $dist, 'lib' );
my $dir       = File::Temp::tempdir( CLEANUP => 1 );
my $examples  = 0;
my $fence     = qr/```/xms;
my $char      = qr/(?:(?!$fence)[\s\S])/xms;
my $body      = qr/((?:$char)*)/xms;
my $perl_open = qr/```perl\n$body$fence\n\n/xms;
my $text_open = qr/```text\n$body$fence/xms;

while ( $text =~ /$perl_open$text_open/xms ) {
    my ( $code, $want ) = ( $1, $2 );
    my $file = File::Spec->catfile( $dir, "example$examples.pl" );
    open my $source, '>', $file;
    print {$source} $code;
    close $source;
    my $got = q{};
    {
        local $ENV{PERL5LIB} = join ':', grep { defined && length } $lib, $ENV{PERL5LIB};
        open my $run, '-|', $^X, $file;
        $got = do { local $/ = undef; <$run> };
        close $run;
    }
    is( $?,   0,     "example $examples exits 0" );
    is( $got, $want, "example $examples prints its output" );
    $examples++;
    substr $text, 0, $+[0], q{};
}
ok( $examples > 0, 'document has examples with output' );

done_testing;

1;
