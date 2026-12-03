package main;
use 5.020;
use strict;
use warnings;
use autodie;
use Test2::V0;
use FindBin qw($Bin);
use Math::RiceMath::Special ();

# Given two direct Rust results per function, when Perl calls C, then both precisions keep the bits.
# DATA was emitted by one run of the Rust core functions, without the C ABI.
while (my $line = <DATA>) {
    my ($name, @cases) = split /\s+/xms, $line;
    while (@cases) {
        my ($inputs, $f64, $f32) = splice @cases, 0, 3;
        my @args = split /,/xms, $inputs;
        for my $case ([q{}, 'd>', $f64], ['_f32', 'f>', $f32]) {
            my ($suffix, $format, $bits) = @{$case};
            my $call = Math::RiceMath::Special->can($name . $suffix);
            ok($call, "$name$suffix exists");
            next if !$call;
            is(unpack('H*', pack $format, $call->(@args)), $bits, "$name$suffix($inputs) bits");
        }
    }
}

# Given invalid input in each module, when called, then the exception preserves C detail.
my @errors = (
    ['beta_inc', [2, 3, -1], 'x', 'must be finite and inside the domain of the function', 2],
    ['beta_inc_inv', [2, 3, -1], 'p', 'must be finite and inside the domain of the function', 2],
    ['gamma_p', [2, -1], 'x', 'must be finite and at least 0', 1],
    ['gamma_q_inv', [2, -1], 'q', 'must be finite and inside the domain of the function', 1],
    ['polygamma', [65, 1], 'n', 'must be at most 64', 0],
    ['expint_en', [1001, 1], 'n', 'must be at most 1000', 0],
);
for my $case (@errors) {
    my ($name, $args, $field, $reason, $position) = @{$case};
    for my $suffix (q{}, '_f32') {
        my $call = Math::RiceMath::Special->can($name . $suffix);
        next if !$call;
        my $error = dies { $call->(@{$args}); };
        isa_ok($error, ['Math::RiceMath::Special::Error::InvalidInput']);
        is([map { $error->$_ } qw(status kind kind_name field reason position)],
            [1 + 256 * ($position + 1), 1, 'invalid_input', $field, $reason, $position],
            "$name$suffix detail");
        is([map { $error->$_ } qw(expected found index expected_value found_value)],
            [(undef) x 5], 'numeric fields unset');
    }
}

# Given every optional export, when imported, then its signature appears in POD.
Math::RiceMath::Special->import(@Math::RiceMath::Special::EXPORT_OK);
open my $pod_file, '<', "$Bin/../lib/Math/RiceMath/Special.pm";
my $source = do { local $/ = undef; <$pod_file> };
close $pod_file;
my (undef, $pod) = split /^__END__$/xms, $source, 2;
is(scalar @Math::RiceMath::Special::EXPORT_OK, 88, '88 exports');
for my $name (@Math::RiceMath::Special::EXPORT_OK) {
    ok(__PACKAGE__->can($name), "$name imported");
    like($pod, qr/\b\Q$name\E\(/xms, "$name POD");
}
done_testing;
1;
__DATA__
