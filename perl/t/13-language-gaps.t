package main;
use 5.020;
use strict;
use warnings;
use autodie;
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use Math::RiceMath::Special          ();
use Math::RiceMath::Special::Complex ();
use Math::RiceMath::Special::Bulk    qw(call_batch call_batch_stats bulk_stats_merge);

my $data = File::Spec->catdir( $Bin, '..', '..', 'tests', 'data' );
skip_all('reference data requires the repository checkout') if !-d $data;

sub rows {
    my ($path) = @_;
    open my $in, '<', File::Spec->catfile( $data, split m{/}xms, $path );
    my @lines = grep { !/^\#/xms && !/^function\t/xms && /\S/xms } <$in>;
    close $in;
    chomp @lines;
    return map { [ split /\t/xms, $_ ] } @lines;
}

sub near {
    my ( $got, $want, $bound ) = @_;
    return abs( $got - $want ) <= $bound;
}

my @orders  = qw(bessel_in bessel_ine bessel_jn bessel_kn bessel_kne bessel_yn);
my @real    = qw(cos_integral cos_integral_cin cosh_integral expint_ei expint_ei_scaled expint_ein);
my @complex = qw(erf_complex erfc_complex erfi_complex dirichlet_l dirichlet_character_value);

sub test_exports {

    # Given assigned functions, when exported, then every scalar and complex precision exists.
    for my $suffix ( q{}, '_f32' ) {
        ok( Math::RiceMath::Special->can( $_ . $suffix ), "$_$suffix exists" ) for @orders, @real;
        ok( Math::RiceMath::Special::Complex->can( $_ . $suffix ), "$_$suffix exists" )
            for @complex;
    }

    return;
}

sub test_orders {

   # Given generated integer-order and Ei rows, when replayed, then each result meets its row bound.
    for my $precision ( [ q{}, 2**-52, 'bessel.tsv' ], [ '_f32', 2**-23, 'bessel_f32.tsv' ] ) {
        my ( $suffix, $eps, $file ) = @{$precision};
        my %have = map { $_ => 0 } @orders;
        my @bad;
        for my $r ( rows("bessel/$file") ) {
            my ( $name, $n, $x, $error, $want, undef, $scale, $k ) = @{$r};
            next if !exists $have{$name};
            my $call = Math::RiceMath::Special->can( $name . $suffix );
            if ( $error ne q{-} ) {
                my $failure = dies { $call->( $n, $x ); };
                push @bad, "$name $x error" if !ref $failure;
            }
            else {
                my $got = $call->( $n, $x );
                push @bad, "$name $n $x" if !near( $got, $want, $k * $eps * $scale );
            }
            $have{$name}++;
        }
        is( \@bad, [], "Bessel$suffix replay" );
        ok( $have{$_} > 0, "$_$suffix replay count $have{$_}" ) for @orders;
    }
    return;
}

sub test_ei {
    my @bad;
    my %seen;

    # Given generated Ei rows, when replayed, then values or errors match.
    for my $r ( rows('ei/ei.tsv') ) {
        my ( $name, $x, $error, $want, undef, $scale, $k ) = @{$r};
        next if $name !~ /\Aexpint_(?:ei|ein|ei_scaled)\z/xms;
        my $call = Math::RiceMath::Special->can($name);
        if ( $error eq '-inf' ) {
            push @bad, "$name limit" if $call->($x) != -( 9**9**9 );
        }
        elsif ( $error ne q{-} ) {
            my $failure = dies { $call->($x); };
            push @bad, "$name $x error" if !ref $failure;
        }
        else {
            push @bad, "$name $x" if !near( $call->($x), $want, $k * 2**-52 * $scale );
        }
        $seen{$name}++;
    }
    is( \@bad, [], 'Ei replay' );
    ok( $seen{$_}, "$_ replayed" ) for qw(expint_ei expint_ei_scaled expint_ein);

    return;
}

sub test_measured {
    my @bad;
    my %seen;

# Given integral and measured references, when either precision runs, then values and gradients match.
    for my $suffix ( q{}, '_f32' ) {
        my $eps = $suffix ? 2**-23 : 2**-52;
        my %have;
        @bad = ();
        for my $r ( rows('uncertain_reference_newer.tsv') ) {
            my ( $name, $x, $want, $slope ) = @{$r};
            my $base = $name;
            $base =~ s/_(?:u|propagate)\z//xms;
            my %wanted = map { $_ => 1 }
                qw(cos_integral cosh_integral expint_ei expint_ei_scaled expint_ein log_integral fresnel_c fresnel_s);
            next if !$wanted{$base};
            my $call = Math::RiceMath::Special->can( $base . $suffix );
            my $got
                = $name eq $base
                ? { value => $call->($x) }
                : $call->( { value => $x, std_dev => 0.01 } );
            push @bad, "$name value"
                if !near( $got->{value}, $want, 128 * $eps * ( 1 + abs $want ) );

            if ( $name ne $base ) {
                push @bad, "$name gradient"
                    if !near( $got->{gradient}[0], $slope, 128 * $eps * ( 1 + abs $slope ) );
                push @bad, "$name deviation"
                    if !near( $got->{std_dev}, abs($slope) * 0.01,
                    128 * $eps * ( 1 + abs $slope ) );
            }
            $have{$name}++;
        }
        is( \@bad,             [], "measured and plain$suffix replay" );
        is( scalar keys %have, 24, 'all plain and uncertain forms replayed' );
        @bad = ();
        for my $r ( rows('fresnel_trig/fresnel_trig.tsv') ) {
            my ( $name, $x, $want ) = @{$r};
            next if $name ne 'cos_integral_cin' || abs($x) > 100;
            my $got = Math::RiceMath::Special->can( $name . $suffix )->($x);
            push @bad, $x if !near( $got, $want, 128 * $eps * ( 1 + abs $want ) );
            $seen{$name}++;
        }
        is( \@bad, [], "Cin$suffix replay" );
    }
    ok( $seen{$_}, "$_ reference rows replayed" )
        for qw(cos_integral_cin);

    return;
}

sub test_complex {
    my @bad;
    my %seen;

    # Given complex reference rows, when replayed, then both returned components meet the bound.
    for my $precision ( [ q{}, 2**-52, 'faddeeva.tsv' ], [ '_f32', 2**-23, 'faddeeva_f32.tsv' ] ) {
        my ( $suffix, $eps, $file ) = @{$precision};
        my %have;
        @bad = ();
        for my $r ( rows("faddeeva/$file") ) {
            my ( $name, $re, $im, undef, $error, $want_re, $want_im, $scale, $k ) = @{$r};
            next if $name !~ /\Aer(?:f|fc|fi)_complex\z/xms;
            my $call = Math::RiceMath::Special::Complex->can( $name . $suffix );
            if ( $error ne q{-} ) {
                my $failure = dies { $call->( $re, $im ); };
                push @bad, "$name error" if !ref $failure;
            }
            else {
                my @got = $call->( $re, $im );
                push @bad, "$name $re $im"
                    if !near( $got[0], $want_re, $k * $eps * $scale )
                    || !near( $got[1], $want_im, $k * $eps * $scale );
            }
            $have{$name}++;
        }
        is( \@bad, [], "complex$suffix replay" );
        ok( $have{$_}, "$_$suffix replayed" ) for qw(erf_complex erfc_complex erfi_complex);
    }

    return;
}

sub test_dirichlet {
    my @bad;
    my %seen;

    # Given generated character and L rows, when called, then properties and complex values match.
    for my $suffix ( q{}, '_f32' ) {
        @bad = ();
        my %have;
        my $tolerance = $suffix ? 1e-4 : 1e-11;
        for my $r ( rows('zeta_complex/dirichlet_characters.tsv'),
            rows('zeta_complex/zeta_complex.tsv') )
        {
            my ( $name, $a, $b, $c, $d, $re, $im ) = @{$r};
            if ( $name eq 'dirichlet_props' ) {
                my @got = Math::RiceMath::Special::Complex::dirichlet_character_info( $a, $b );
                push @bad, "$name $a $b"
                    if join( ',', @got ) ne join( ',', map { 0 + $_ } ( $im, $re, $c, $d ) );
            }
            elsif ( $name eq 'dirichlet_value' || $name eq 'dirichlet_l' ) {
                my $call
                    = Math::RiceMath::Special::Complex->can(
                    ( $name eq 'dirichlet_value' ? 'dirichlet_character_value' : $name )
                    . $suffix );
                my @got
                    = $name eq 'dirichlet_value'
                    ? $call->( $a, $b, $c )
                    : $call->( $c, $d, $a, $b );
                push @bad, "$name $a $b $c $d"
                    if !near( $got[0], $re, $tolerance * ( 1 + abs $re ) )
                    || !near( $got[1], $im, $tolerance * ( 1 + abs $im ) );
            }
            else { next; }
            $have{$name}++;
        }
        is( \@bad,             [], "Dirichlet$suffix replay" );
        is( scalar keys %have, 3,  'properties, character values and L replayed' );
    }

    return;
}

sub test_bulk {
    my @bad;
    my %seen;

# Given generated erf data, when batched or partitioned and merged, then values and native statistics agree.
    my @source = grep { $_->[0] eq 'erf_complex' && $_->[2] == 0 && $_->[4] eq q{-} }
        rows('faddeeva/faddeeva.tsv');
    my @input = map { $_->[1] } @source;
    my $plain = call_batch( 'erf', [ \@input ] );
    @bad = ();
    for my $i ( 0 .. $#input ) {
        push @bad, $i
            if !near( $plain->{values}[$i], $source[$i][5],
            $source[$i][8] * 2**-52 * $source[$i][7] );
    }
    is( \@bad, [], 'batch replay' );
    my @ids     = map { $_ % 2 } 0 .. $#input;
    my %options = ( limits => [0.5], histogram => [ 4, -1, 1 ], groups => \@ids, n_groups => 2 );
    my $whole   = call_batch_stats( 'erf', [ \@input ], \%options );
    is( $whole->{values}, $plain->{values}, 'statistics keep plain value bits' );
    my $mid     = int( @input / 2 );
    my $earlier = call_batch_stats( 'erf', [ [ @input[ 0 .. $mid - 1 ] ] ], \%options );
    my $later   = call_batch_stats(
        'erf',
        [ [ @input[ $mid .. $#input ] ] ],
        { %options, first_row => $mid }
    );
    bulk_stats_merge( $earlier, $later );

    for my $key (qw(count failed min_row min max_row max)) {
        is( $earlier->{summary_values}{$key}, $whole->{summary_values}{$key}, "merged $key" );
    }
    for my $key (qw(mean std_dev)) {
        ok( near( $earlier->{summary_values}{$key}, $whole->{summary_values}{$key}, 1e-14 ),
            "merged $key" );
    }
    is( $earlier->{limit_counts}, $whole->{limit_counts}, 'merged limits' );
    is( $earlier->{bin_counts},   $whole->{bin_counts},   'merged bins' );
    is( [ map { $_->{count} } @{ $earlier->{group_summaries} } ],
        [ map { $_->{count} } @{ $whole->{group_summaries} } ],
        'merged group counts'
    );

# Given empty, invalid and mixed rows, when called, then empty calls work and errors remain observable.
    is( call_batch( 'erf', [ [] ] ), { values => [], status => [] },   'empty batch' );
    is( call_batch_stats( 'erf', [ [] ] )->{summary_values}{count}, 0, 'empty summary' );
    my $mixed = call_batch_stats( 'ln_gamma', [ [ 1, 0, 2 ] ] );
    is( $mixed->{summary_values}{failed}, 1, 'bad row counted' );
    ok( $mixed->{status}[1] != 0, 'bad row status retained' );
    ok( dies { call_batch( 'unknown', [ [1] ] ); },     'unknown function rejected' );
    ok( dies { call_batch( 'beta',    [ [1], [] ] ); }, 'unequal columns rejected' );
    ok( dies { call_batch_stats( 'erf', [ [1] ], { histogram => [ 257, 0, 1 ] } ); },
        'oversized histogram rejected' );
    ok( dies { bulk_stats_merge( $whole, call_batch_stats( 'erf', [ [1] ] ) ); },
        'incompatible merge rejected' );

    for my $order ( -2_147_483_649, 2_147_483_648, 0.5 ) {
        isa_ok(
            dies { Math::RiceMath::Special::bessel_jn( $order, 1 ); },
            ['Math::RiceMath::Special::Error::InvalidInput']
        );
    }
    ok( dies { Math::RiceMath::Special::Complex::dirichlet_character_value( 3, 2, 0.5 ); },
        'fractional character index rejected' );
    isa_ok( dies { Math::RiceMath::Special::Complex::dirichlet_character_info( 0, 0 ); },
        ['Math::RiceMath::Special::Error::InvalidInput'] );
    ok( dies { bulk_stats_merge( $whole, $whole ); },
        'self merge rejected before native aliasing' );
    ok( dies { call_batch_stats( 'erf', [ [1] ], { groups => [4_294_967_296], n_groups => 1 } ); },
        'wide group id rejected'
    );
    return;
}

sub test_plain_only_inputs {

# Given functions without propagation wrappers, when measured inputs are passed, then both precisions reject them.
    my @plain = qw(fresnel_f fresnel_g hardy_z gram_point lambert_w0 lambert_wm1
        lambert_w0_prime lambert_wm1_prime lambert_w0_branch lambert_wm1_branch
        lambert_w0_prime_branch lambert_wm1_prime_branch);
    for my $suffix ( q{}, '_f32' ) {
        for my $name (@plain) {
            my $call  = Math::RiceMath::Special->can( $name . $suffix );
            my $error = dies { $call->( { value => 1, std_dev => 0.01 } ); };
            isa_ok( $error, ['Math::RiceMath::Special::Error::InvalidInput'] );
            like( "$error", qr/has\sno\suncertain\sform/xms,
                "$name$suffix rejects measured input" );
        }
    }
    return;
}

sub test_registry {

# Given the bulk registry, when names and ids are round-tripped, then queries and batch arities agree.
    my $package = 'Math::RiceMath::Special::Bulk';
    my $count   = $package->can('function_count')->();
    ok( $count > 0, 'registry is not empty' );
    for my $id ( 0 .. $count - 1 ) {
        my $name = $package->can('function_name')->($id);
        is( $package->can('function_id')->($name), $id, "$name registry round trip" );
        my $arity = $package->can('function_arity')->($id);
        ok( $arity > 0, "$name has input arguments" );
    }
    ok( dies { $package->can('function_id')->('unknown'); }, 'unknown registry name rejected' );
    for my $id ( -1, 0.5, 2**31, $count ) {
        ok( dies { $package->can('function_arity')->($id); }, 'invalid registry id rejected' );
    }
    return;
}

sub test_zeta_helpers {

# Given generated zeta-family rows, when replayed, then complex values, Hardy Z and Gram points match.
    my %have;
    my @bad;
    for my $r ( rows('zeta_complex/zeta_complex.tsv') ) {
        my ( $name, $a, $b, $c, undef, $re, $im ) = @{$r};
        next if $name !~ /\A(?:hurwitz_zeta_complex|hardy_z|gram_point)\z/xms;
        my ( $got_re, $got_im )
            = $name eq 'hurwitz_zeta_complex'
            ? Math::RiceMath::Special::Complex::hurwitz_zeta_complex( $a, $b, $c )
            : ( Math::RiceMath::Special->can($name)->($a), 0 );
        push @bad, "$name $a $b $c"
            if !near( $got_re, $re, 1e-9 * ( 1 + abs $re ) )
            || !near( $got_im, $im, 1e-9 * ( 1 + abs $im ) );
        $have{$name}++;
    }
    is( \@bad, [], 'zeta helpers replay' );
    ok( $have{$_}, "$_ replayed" ) for qw(hurwitz_zeta_complex hardy_z gram_point);
    return;
}

sub test_part2 {

    # Given part 2 functions, when exported, then each plain, single precision and bulk name exists.
    my @scalar = qw(log_integral fresnel_c fresnel_s fresnel_f fresnel_g fresnel lambert_w0
        lambert_wm1 lambert_w0_prime lambert_wm1_prime lambert_w0_branch lambert_wm1_branch
        lambert_w0_prime_branch lambert_wm1_prime_branch hardy_z gram_point);
    for my $suffix ( q{}, '_f32' ) {
        ok( Math::RiceMath::Special->can( $_ . $suffix ),          "$_$suffix exists" ) for @scalar;
        ok( Math::RiceMath::Special::Complex->can( $_ . $suffix ), "$_$suffix exists" )
            for qw(faddeeva_w hurwitz_zeta_complex);
    }
    ok( Math::RiceMath::Special::Bulk->can($_), "$_ exists" ) for qw(function_count function_name);

    # Given generated Faddeeva rows, when replayed, then each value meets its row bound.
    my @bad;
    my $count = 0;
    for my $r ( rows('faddeeva/faddeeva.tsv') ) {
        my ( $name, $re, $im, undef, $error, $want_re, $want_im, $scale, $k ) = @{$r};
        next if $name ne 'faddeeva_w' || $error ne q{-};
        my ( $got_re, $got_im ) = Math::RiceMath::Special::Complex::faddeeva_w( $re, $im );
        push @bad, "$re $im"
            if !near( $got_re, $want_re, $k * 2**-52 * $scale )
            || !near( $got_im, $want_im, $k * 2**-52 * $scale );
        $count++;
    }
    is( \@bad, [], 'faddeeva_w replay' );
    ok( $count > 0, "faddeeva_w replay count $count" );

    # Given generated Lambert W rows, when replayed, then each value meets its row bound.
    @bad   = ();
    $count = 0;
    for my $r ( rows('lambert_w/lambert_w.tsv') ) {
        my ( $name, $x, $error, $want, undef, $scale, $k ) = @{$r};
        next if $name !~ /\Alambert_w(?:0|m1)(?:_prime)?(?:_branch)?\z/xms || $error ne q{-};
        my $call = Math::RiceMath::Special->can($name) or next;
        push @bad, "$name $x" if !near( $call->($x), $want, $k * 2**-52 * $scale );
        $count++;
    }
    is( \@bad, [], 'lambert replay' );
    ok( $count > 0, "lambert replay count $count" );

    return;
}

sub test_fresnel {

    # Given generated Fresnel rows, when replayed, then each value is close to its reference.
    my @bad;
    my $count = 0;
    for my $r ( rows('fresnel_trig/fresnel_trig.tsv') ) {
        my ( $name, $x, $want, $error ) = @{$r};
        next if $name !~ /\Afresnel_[csfg]\z/xms || ( $error // q{-} ) ne q{-};
        my $got = Math::RiceMath::Special->can($name)->($x);
        if ( $name eq 'fresnel_c' || $name eq 'fresnel_s' ) {
            my @pair = Math::RiceMath::Special::fresnel($x);
            push @bad, "fresnel pair $name $x" if $pair[ $name eq 'fresnel_c' ? 0 : 1 ] != $got;
        }
        push @bad, "$name $x" if !near( $got, $want, 2**-40 * ( 1 + abs $want ) );
        $count++;
    }
    is( \@bad, [], 'fresnel replay' );
    ok( $count > 0, "fresnel replay count $count" );
    return;
}

test_exports();
test_orders();
test_ei();
test_measured();
test_complex();
test_dirichlet();
test_bulk();
test_plain_only_inputs();
test_registry();
test_zeta_helpers();
test_part2();
test_fresnel();
done_testing;
1;
