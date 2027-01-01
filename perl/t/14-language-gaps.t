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
use Math::RiceMath::Special::Bulk    ();

my @real = qw(log_integral_offset riemann_siegel_theta sin_cos_integral sin_integral
    sin_integral_si sinh_integral stieltjes_gamma trig_integral_f trig_integral_g
    voigt_profile voigt_profile_dgamma voigt_profile_dsigma voigt_profile_dx
    wright_omega wright_omega_prime zeta_zero);

# Given the assigned exports, when inspected, then both precisions are callable.
sub test_exports {
    for my $suffix ( q{}, '_f32' ) {
        ok( Math::RiceMath::Special->can( $_ . $suffix ), "$_$suffix exported" ) for @real;
        ok( Math::RiceMath::Special::Complex->can( 'zeta_complex' . $suffix ),
            "zeta_complex$suffix exported" );
    }
    ok( Math::RiceMath::Special::Bulk->can('summary_merge'), 'summary merge exported' );
    return;
}
test_exports();

my $data = File::Spec->catdir( $Bin, '..', '..', 'tests', 'data' );
if ( !-d $data ) {
    note('reference replay requires the repository checkout');
    done_testing;
    exit 0;
}

# The export assertions above fail before implementation; avoid calling missing names.
if ( grep { !Math::RiceMath::Special->can($_) } @real ) {
    done_testing;
    exit 1;
}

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

sub replay_scalar {
    my ( $path, $suffix, $wanted, $voigt ) = @_;
    my %have;
    my @bad;
    my $eps = $suffix ? 2**-23 : 2**-52;
    for my $r ( rows($path) ) {
        my ( $name, @rest ) = @{$r};
        next if !grep { $_ eq $name } @{$wanted};
        my @args = $voigt ? @rest[ 0 .. 2 ] : ( $rest[0] );
        my ( $error, $want, $scale, $k ) = $voigt ? @rest[ 3, 4, 6, 7 ] : @rest[ 1, 2, 4, 5 ];
        my $call = Math::RiceMath::Special->can( $name . $suffix );
        if ( $error ne q{-} ) {
            my $failure = dies { $call->(@args); };
            push @bad, "$name @args error" if !ref $failure;
        }
        else {
            push @bad, "$name @args" if !near( $call->(@args), $want, $k * $eps * $scale );
        }
        $have{$name}++;
    }
    is( \@bad, [], "$path$suffix replay" );
    ok( $have{$_}, "$_$suffix reference rows replayed" ) for @{$wanted};
    return;
}

sub test_integrals {

    # Given generated integral data, when called, then plain and measured results match.
    for my $suffix ( q{}, '_f32' ) {
        my $eps = $suffix ? 2**-23 : 2**-52;
        my ( @bad, %seen );
        for my $r ( rows('uncertain_reference_newer.tsv') ) {
            my ( $name, $x, $want, $slope ) = @{$r};
            my $integral = qr/(?:sin_integral|sinh_integral|log_integral_offset)/xms;
            next if $name !~ /\A$integral(?:_u|_propagate)?\z/xms;
            ( my $base = $name ) =~ s/_(?:u|propagate)\z//xms;
            my $call = Math::RiceMath::Special->can( $base . $suffix );
            my $got
                = $base eq $name
                ? { value => $call->($x) }
                : $call->( { value => $x, std_dev => 0.01 } );
            push @bad, "$name value"
                if !near( $got->{value}, $want, 128 * $eps * ( 1 + abs $want ) );
            if ( $base ne $name ) {
                push @bad, "$name gradient"
                    if !near( $got->{gradient}[0], $slope, 128 * $eps * ( 1 + abs $slope ) );
                push @bad, "$name std_dev"
                    if !near( $got->{std_dev}, 0.01 * abs($slope),
                    128 * $eps * ( 1 + abs $slope ) );
            }
            $seen{$name}++;
        }
        is( \@bad,             [], "measured integrals$suffix replay" );
        is( scalar keys %seen, 9,  'all plain and uncertain integral forms replayed' );
    }
    return;
}

sub test_plain_integrals {
    for my $suffix ( q{}, '_f32' ) {
        my $eps = $suffix ? 2**-23 : 2**-52;
        my ( @bad, %seen );
        @bad  = ();
        %seen = ();
        for my $r ( rows('fresnel_trig/fresnel_trig.tsv') ) {
            my ( $name, $x, $want ) = @{$r};
            my %wanted = map { $_ => 1 } qw(sin_integral sin_integral_si sinh_integral
                trig_integral_f trig_integral_g sin_cos_integral);
            next if !$wanted{$name};
            next if abs($x) > 100;
            next if $suffix && abs($x) < 2**-100 && $x != 0;
            my $call = Math::RiceMath::Special->can( $name . $suffix );
            if ( $suffix && $name eq 'sinh_integral' && abs($want) > ( 2 - 2**-23 ) * 2**127 ) {
                push @bad, "$name $x overflow" if !ref dies { $call->($x); };
                next;
            }
            my @got  = $call->($x);
            my @want = split /,/xms, $want;
            push @bad, "$name length" if @got != @want;

            for my $i ( 0 .. $#want ) {
                push @bad, "$name $x $i"
                    if !near( $got[$i], $want[$i], 128 * $eps * ( 1 + abs $want[$i] ) );
            }
            $seen{$name}++;
        }
        is( \@bad,             [], "trigonometric integrals$suffix replay" );
        is( scalar keys %seen, 6,  'all integral result shapes replayed' );
    }
    replay_scalar( 'ei/ei.tsv', q{}, ['log_integral_offset'], 0 );
    return;
}

sub test_zeta {

    # Given zeta data, when scalar or complex calls run, then every assigned name is replayed.
    for my $suffix ( q{}, '_f32' ) {
        my ( @bad, %seen );
        my $tol = $suffix ? 1e-4 : 1e-10;
        for my $r ( rows('zeta_complex/zeta_complex.tsv') ) {
            my ( $name, $a, $b, undef, undef, $re, $im ) = @{$r};
            my %wanted
                = map { $_ => 1 } qw(riemann_siegel_theta stieltjes_gamma zeta_zero zeta_complex);
            next if !$wanted{$name};

            # Large imaginary arguments lose more information when rounded to single precision.
            next if $suffix && $name eq 'zeta_complex' && abs($b) > 100;
            my @got
                = $name eq 'zeta_complex'
                ? Math::RiceMath::Special::Complex->can( $name . $suffix )->( $a, $b )
                : Math::RiceMath::Special->can( $name . $suffix )->($a);
            my @want = $name eq 'zeta_complex' ? ( $re, $im ) : ($re);
            for my $i ( 0 .. $#want ) {
                push @bad, "$name $a $b $i"
                    if !near( $got[$i], $want[$i], $tol * ( 1 + abs $want[$i] ) );
            }
            $seen{$name}++;
        }
        is( \@bad,             [], "zeta$suffix replay" );
        is( scalar keys %seen, 4,  'all zeta names replayed' );
    }
    return;
}

sub test_summary {

    # Given generated integral inputs, when summaries merge, then they equal one whole batch.
    my @input
        = map { $_->[1] } grep { $_->[0] eq 'sin_integral' } rows('uncertain_reference_newer.tsv');
    my $whole   = Math::RiceMath::Special::Bulk::call_batch_stats( 'erf', [ \@input ] );
    my $earlier = Math::RiceMath::Special::Bulk::call_batch_stats( 'erf', [ [ $input[0] ] ] );
    my $later   = Math::RiceMath::Special::Bulk::call_batch_stats(
        'erf',
        [ [ $input[1] ] ],
        { first_row => 1 }
    );
    Math::RiceMath::Special::Bulk::summary_merge( $earlier, $later );
    is( $earlier->{summary_values}, $whole->{summary_values}, 'summary merge equals whole batch' );
    ok( dies { Math::RiceMath::Special::Bulk::summary_merge( $earlier, $earlier ); },
        'self merge rejected' );
    ok( dies { Math::RiceMath::Special::Bulk::summary_merge( {}, $later ); },
        'invalid summary rejected' );
    return;
}

sub test_bad_shapes {

    # Given malformed arguments, when called, then the wrapper rejects them before conversion.
    for my $suffix ( q{}, '_f32' ) {
        for my $name (qw(zeta_zero stieltjes_gamma)) {
            my $call = Math::RiceMath::Special->can( $name . $suffix );
            ok( dies { $call->($_); }, "$name rejects $_" ) for ( -1, 0.5, 2**32 );
        }
        my $pair = Math::RiceMath::Special->can( 'sin_cos_integral' . $suffix );
        ok( dies { $pair->(); },                               'pair arity rejected' );
        ok( dies { $pair->( { value => 1, std_dev => 0 } ); }, 'pair measured shape rejected' );
        my $complex = Math::RiceMath::Special::Complex->can( 'zeta_complex' . $suffix );
        ok( dies { $complex->(1); }, 'complex arity rejected' );
        my $voigt = Math::RiceMath::Special->can( 'voigt_profile' . $suffix );
        ok( dies { $voigt->( { value => 1, std_dev => 0 }, 1, 1 ); },
            'unsupported measured profile rejected' );
    }
    return;
}

sub test_references {
    test_integrals();
    test_plain_integrals();
    test_zeta();
    for my $suffix ( q{}, '_f32' ) {
        replay_scalar(
            'lambert_w/lambert_w' . $suffix . '.tsv', $suffix,
            [qw(wright_omega wright_omega_prime)],    0
        );
        replay_scalar( 'faddeeva/faddeeva' . $suffix . '.tsv',
            $suffix,
            [qw(voigt_profile voigt_profile_dx voigt_profile_dsigma voigt_profile_dgamma)], 1 );
    }
    test_summary();
    test_bad_shapes();
    return;
}
test_references();
done_testing;
1;
