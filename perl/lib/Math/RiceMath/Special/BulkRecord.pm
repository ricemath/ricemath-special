package Math::RiceMath::Special::BulkRecord;
use 5.020;
use strict;
use warnings;
use FFI::Platypus::Record;
record_layout_1(
    'size_t' => 'size',
    'opaque' => 'summary',
    'size_t' => 'n_limits',
    'opaque' => 'limits',
    'size_t' => 'n_bins',
    'double' => 'hist_low',
    'double' => 'hist_high',
    'opaque' => 'bin_counts',
    'uint64' => 'hist_below',
    'uint64' => 'hist_above',
    'size_t' => 'n_groups',
    'opaque' => 'groups',
    'size_t' => 'n_group_ids',
    'opaque' => 'group_ids',
);
1;
__END__
=head1 NAME

Math::RiceMath::Special::BulkRecord - Internal native bulk statistics layout

=cut
