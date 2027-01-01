package Math::RiceMath::Special::Bulk;
use 5.020;
use strict;
use warnings;
use Carp                  qw(croak);
use Exporter              qw(import);
use Scalar::Util          qw(looks_like_number refaddr);
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::Special;
use Math::RiceMath::Special::FFI;
use Math::RiceMath::Special::BulkRecord;
our $VERSION = 'v0.1.2';
our @EXPORT_OK
    = qw(call_batch call_batch_stats bulk_stats_merge summary_merge function_count function_name function_id function_arity);

sub _function {
    my ( $name, $types ) = @_;
    return Math::RiceMath::Special::FFI::instance()
        ->function( "rm_special_$name", $types, 'sint32' );
}

sub _check {
    my ($status) = @_;
    croak "bulk call failed with status $status" if $status;
    return;
}

sub _whole {
    my ($value) = @_;
    croak 'expected a nonnegative integer'
        if !defined $value
        || ref $value
        || !looks_like_number($value)
        || $value != int $value
        || $value < 0
        || $value >= 2**64;
    return $value;
}

sub _columns {
    my ( $name, $columns ) = @_;
    croak 'columns must be a nonempty array of arrays'
        if ref $columns ne 'ARRAY' || !@{$columns} || grep { ref $_ ne 'ARRAY' } @{$columns};
    my $id = function_id($name);
    croak 'wrong number of input columns' if function_arity($id) != @{$columns};
    my $rows = scalar @{ $columns->[0] };
    my @buffers;
    for my $column ( @{$columns} ) {
        croak 'input columns must have equal lengths' if @{$column} != $rows;
        croak 'input columns must contain plain numbers'
            if grep { ref $_ || !looks_like_number( $_ // q{} ) } @{$column};
        push @buffers, pack( 'd*', @{$column}, 0 );
    }
    my @pointers = map { ( scalar_to_buffer($_) )[0] } @buffers;
    return ( $id, $rows, \@buffers, \@pointers );
}

sub function_id {
    my ($name) = @_;
    croak 'expected a bulk function name' if !defined $name || ref $name || $name =~ /\0/xms;
    my $id = 0;
    _check( _function( 'function_id', [ 'string', 'sint32*' ] )->call( $name, \$id ) );
    return $id;
}

sub function_arity {
    my ($id) = @_;
    $id = _whole($id);
    croak 'function id must fit a signed 32-bit integer' if $id >= 2**31;
    my $arity = _function( 'function_arity', ['sint32'] )->call($id);
    croak "unknown function id $id" if $arity < 0;
    return $arity;
}

sub function_count {
    return _function( 'function_count', [] )->call();
}

sub function_name {
    my ($id) = @_;
    croak 'function id must be a nonnegative integer'
        if !defined $id || ref $id || !looks_like_number($id) || $id != int $id || $id < 0;
    my $buffer = "\0" x 128;
    my ($pointer) = scalar_to_buffer($buffer);
    my $status
        = _function( 'function_name', [qw(sint32 opaque size_t)] )->call( $id, $pointer, 128 );
    croak "unknown function id $id" if $status;
    return unpack 'Z*', $buffer;
}

sub call_batch {
    my ( $name, $columns ) = @_;
    my ( $id, $rows, $buffers, $pointers ) = _columns( $name, $columns );
    my $output = pack( 'd*', (0) x ( $rows + 1 ) );
    my $status = pack( 'l*', (0) x ( $rows + 1 ) );
    my @out    = ( ( scalar_to_buffer($output) )[0] );
    _check(
        _function( 'call_batch', [qw(sint32 size_t size_t opaque[] size_t opaque[] opaque)] )
            ->call(
            $id,       $rows, scalar @{$columns},
            $pointers, 1,     \@out, ( scalar_to_buffer($status) )[0]
            )
    );
    return {
        values => [ ( unpack 'd*', $output )[ 0 .. $rows - 1 ] ],
        status => [ ( unpack 'l*', $status )[ 0 .. $rows - 1 ] ]
    };
}

sub _new_stats {
    my ($options) = @_;
    croak 'options must be a hash' if ref $options ne 'HASH';
    my %known = map { $_ => 1 } qw(first_row limits histogram groups n_groups);
    croak 'unknown statistics option' if grep { !$known{$_} } keys %{$options};
    my $limits = $options->{limits} // [];
    croak 'limits must contain at most 16 plain numbers'
        if ref $limits ne 'ARRAY'
        || @{$limits} > 16
        || grep { ref $_ || !looks_like_number( $_ // q{} ) } @{$limits};
    my $hist = $options->{histogram} // [ 0, 0, 0 ];
    croak 'histogram must be [bins, low, high]' if ref $hist ne 'ARRAY' || @{$hist} != 3;
    croak 'histogram edges must be plain numbers'
        if grep { ref $_ || !looks_like_number( $_ // q{} ) } @{$hist}[ 1, 2 ];
    my $bins = _whole( $hist->[0] );
    croak 'at most 256 histogram bins' if $bins > 256;
    my $ids = $options->{groups} // [];
    croak 'groups must be an array' if ref $ids ne 'ARRAY';
    my $groups = _whole( $options->{n_groups} // 0 );
    _whole($_) for @{$ids};
    croak 'group ids must fit unsigned 32-bit integers' if grep { $_ > 4_294_967_295 } @{$ids};
    croak 'group id outside range'                      if grep { $_ >= $groups } @{$ids};
    my $layout = Math::RiceMath::Special::BulkRecord->new;
    $layout->size( $layout->_ffi_record_size );
    my $state = {
        record  => $layout,
        summary => pack( 'Q*', (0) x 10 ),
        limits  => pack( 'dQQ' x ( @{$limits} + 1 ), ( map { ( $_, 0, 0 ) } @{$limits} ), 0, 0, 0 ),
        bins    => pack( 'Q*', (0) x ( $bins + 1 ) ),
        groups  => pack( 'Q*', (0) x ( 10 * $groups + 1 ) ),
        ids     => pack( 'L*', @{$ids}, 0 ),
    };
    $layout->summary( ( scalar_to_buffer( $state->{summary} ) )[0] );
    $layout->n_limits( scalar @{$limits} );
    $layout->limits( ( scalar_to_buffer( $state->{limits} ) )[0] );
    $layout->n_bins($bins);
    $layout->hist_low( $hist->[1] );
    $layout->hist_high( $hist->[2] );
    $layout->bin_counts( ( scalar_to_buffer( $state->{bins} ) )[0] );
    $layout->n_groups($groups);
    $layout->groups( $groups ? ( scalar_to_buffer( $state->{groups} ) )[0] : undef );
    $layout->n_group_ids( scalar @{$ids} );
    $layout->group_ids( ( scalar_to_buffer( $state->{ids} ) )[0] );
    _check( _function( 'summary_init', [qw(opaque size_t)] )->call( $layout->summary, 1 ) );
    _check( _function( 'summary_init', [qw(opaque size_t)] )->call( $layout->groups,  $groups ) )
        if $groups;
    return $state;
}

sub _summary {
    my ($pointer) = @_;
    my $values = pack( 'Q*', (0) x 8 );
    _check( _function( 'summary_values_get', [qw(opaque opaque)] )
            ->call( $pointer, ( scalar_to_buffer($values) )[0] ) );
    my @names = qw(count failed mean std_dev min_row min max_row max);
    my %summary;
    @summary{@names} = unpack 'QQddQdQd', $values;
    return \%summary;
}

sub _refresh {
    my ($state) = @_;
    my $layout = $state->{record};
    $state->{summary_values} = _summary( $layout->summary );
    $state->{limit_counts}   = [];
    for my $i ( 0 .. $layout->n_limits - 1 ) {
        push @{ $state->{limit_counts} }, [ unpack 'dQQ', substr $state->{limits}, $i * 24, 24 ];
    }
    $state->{bin_counts} = [ ( unpack 'Q*', $state->{bins} )[ 0 .. $layout->n_bins - 1 ] ];
    $state->{hist_below} = $layout->hist_below;
    $state->{hist_above} = $layout->hist_above;
    $state->{group_summaries}
        = [ map { _summary( $layout->groups + 80 * $_ ) } 0 .. $layout->n_groups - 1 ];
    return $state;
}

sub call_batch_stats {
    my ( $name, $columns, $options ) = @_;
    $options //= {};
    my ( $id, $rows, $buffers, $pointers ) = _columns( $name, $columns );
    my $state  = _new_stats($options);
    my $first  = _whole( $options->{first_row} // 0 );
    my $output = pack( 'd*', (0) x ( $rows + 1 ) );
    my $status = pack( 'l*', (0) x ( $rows + 1 ) );
    _check(
        _function(
            'call_batch_stats',
            [   qw(sint32 size_t uint64 size_t opaque[] opaque opaque record(Math::RiceMath::Special::BulkRecord)*)
            ]
        )->call(
            $id, $rows, $first, scalar @{$columns},
            $pointers,
            ( scalar_to_buffer($output) )[0],
            ( scalar_to_buffer($status) )[0],
            $state->{record}
        )
    );
    $state->{values} = [ ( unpack 'd*', $output )[ 0 .. $rows - 1 ] ];
    $state->{status} = [ ( unpack 'l*', $status )[ 0 .. $rows - 1 ] ];
    return _refresh($state);
}

sub _merge {
    my ( $name, $into, $other ) = @_;
    for my $state ( $into, $other ) {
        croak 'expected statistics returned by call_batch_stats'
            if ref $state ne 'HASH'
            || ref $state->{record} ne 'Math::RiceMath::Special::BulkRecord';
    }
    croak 'cannot merge statistics with themselves'
        if refaddr( $into->{record} ) == refaddr( $other->{record} );
    my $type = 'record(Math::RiceMath::Special::BulkRecord)*';
    if ( $name eq 'summary_merge' ) {
        _check( _function( $name, [qw(opaque opaque)] )
                ->call( $into->{record}->summary, $other->{record}->summary ) );
    }
    else {
        _check( _function( $name, [ $type, $type ] )->call( $into->{record}, $other->{record} ) );
    }
    return _refresh($into);
}

sub bulk_stats_merge {
    my ( $into, $other ) = @_;
    return _merge( 'bulk_stats_merge', $into, $other );
}

sub summary_merge {
    my ( $into, $other ) = @_;
    return _merge( 'summary_merge', $into, $other );
}

1;
__END__
=head1 NAME

Math::RiceMath::Special::Bulk - Native column calls and statistics

=head1 SYNOPSIS

    use Math::RiceMath::Special::Bulk qw(call_batch call_batch_stats bulk_stats_merge);
    my $result = call_batch('erf', [[0, 0.5, 1]]);
    my $left = call_batch_stats('erf', [[0, 0.5]], {first_row => 0});
    my $right = call_batch_stats('erf', [[1]], {first_row => 2});
    bulk_stats_merge($left, $right);
    print $left->{summary_values}{mean};

=head1 FUNCTIONS

C<call_batch(name, columns)> takes equal-length arrays of plain numbers and returns
C<{ values =E<gt> [...], status =E<gt> [...] }>. C<name> is a C bulk-table name.
A failed row has a nonzero status and NaN value. Empty columns are supported.

C<call_batch_stats(name, columns, options)> also returns C<summary_values>, with
count, failed, mean, std_dev, min_row, min, max_row, max. Options are C<first_row>
(default 0), C<limits> (up to 16 thresholds), C<histogram> ([bins, low, high], up to
256 bins), C<groups> (ids indexed by the absolute row number), and C<n_groups>.
Results include C<limit_counts> ([threshold, below, at_or_above]), C<bin_counts>,
C<hist_below>, C<hist_above>, and C<group_summaries>. All statistics come from C.

C<function_count()> returns the number of bulk-table functions. C<function_name(id)> returns
the bulk-table name of the function with the given id and throws for an unknown id.
C<function_id(name)> returns the id for a bulk-table name. C<function_arity(id)> returns
its number of input arguments. Both throw for unknown names or ids.

C<summary_merge(into, other)> merges only the overall summaries of two results
from C<call_batch_stats>. Limits, histograms, groups and original value/status
arrays stay with their original batch. Self merges and invalid objects throw.
C<call_batch_stats> initializes the C summaries and extracts C<summary_values>.

C<bulk_stats_merge(into, other)> merges compatible native statistics into the first
result and refreshes its statistics. Value and status arrays are those of the
original batch. Keep the returned hash and its internal buffers intact; copying
or modifying the internal record or buffers invalidates native pointers.
Invalid call shapes or C status codes throw a diagnostic. Numeric row errors
remain in the status array.

=head1 LICENSE

MIT OR Apache-2.0.

=cut
