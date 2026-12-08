package special

import (
	"errors"
	"math"
	"testing"
)

// Given oracle inverse rows, when replayed, then both float types meet O, X and P bounds.
func TestGammaPInvAndGammaQInvReplay(t *testing.T) {
	gammaReplay[float64](t, true)
	gammaReplay[float32](t, true)
}

// Given a valid shape and probability, when inverted, then the forward tail recovers it.
func TestGammaPInvAndGammaQInvRoundTrips(t *testing.T) {
	for _, a := range []float64{1e-3, 0.5, 4, 300} {
		for _, target := range []float64{1e-50, 0.01, 0.5, 0.9} {
			for i, f := range []func(float64, float64) (float64, error){GammaPInv[float64], GammaQInv[float64]} {
				x, err := f(a, target)
				require(t, err == nil, a, target, err)
				if x == 0 {
					y, err := gammaTail(a, math.SmallestNonzeroFloat64, i == 0)
					require(t, err == nil && choose(i == 0, y >= target, y <= target), a, target, y, err)
					continue
				}
				require(t, gammaRoundTripClose(t, a, x, target, i == 0), a, target, x, i)
			}
		}
	}
}

func gammaRoundTripClose(t *testing.T, a, x, target float64, lower bool) bool {
	t.Helper()
	p, q, err := gammaPQ(a, x)
	require(t, err == nil, err)
	got := choose(lower, p, q)
	first := got
	if x >= a+1 {
		first = q
	} else if a >= 1 {
		first = p
	}
	lg, err := LnGamma(a + 1)
	require(t, err == nil, err)
	method := math.Abs(first) * (math.Abs(a*math.Log(x)) + x + math.Abs(lg))
	return math.Abs(got-target) <= 256*eps[float64]()*(target+method)
}

// Given shape one, when P is inverted, then the exponential quantile is recovered.
func TestGammaPInvExponentialIdentity(t *testing.T) {
	for _, p := range []float64{1e-8, 0.3, 0.9} {
		x, err := GammaPInv(1, p)
		require(t, err == nil && closeTo(x, -math.Log1p(-p), 256), p, x, err)
	}
}

// Given endpoints or invalid inputs, when inverted, then endpoint values and named errors agree.
func TestGammaPInvAndGammaQInvInputChecks(t *testing.T) {
	gammaInvInputChecks[float64](t)
	gammaInvInputChecks[float32](t)
}

func gammaInvInputChecks[T Float](t *testing.T) {
	t.Helper()
	for i, f := range []func(T, T) (T, error){GammaPInv[T], GammaQInv[T]} {
		for _, a := range []T{1e-10, 0.5, 1, 300, 1e4} {
			y, err := f(a, T(i))
			require(t, err == nil && y == 0, a, y, err)
			_, err = f(a, T(1-i))
			require(t, errors.Is(err, ErrNoValue), a, err)
		}
		for _, a := range []T{0, T(math.Copysign(0, -1)), -1, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
			_, err := f(a, T(math.NaN()))
			require(t, expectedError("InvalidInput:a", err), a, err)
		}
		for _, p := range []T{-0.1, 1.1, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
			_, err := f(1, p)
			require(t, expectedError(choose(i == 0, "InvalidInput:p", "InvalidInput:q"), err), p, err)
		}
	}
}

// Given roots near the subnormal boundary, when inverted, then representable minima survive and smaller roots give zero.
func TestGammaPInvAndGammaQInvSubnormalLimits(t *testing.T) {
	gammaInvSubnormal[float64](t, 0.5, 0.001)
	gammaInvSubnormal[float32](t, 0.75, 0.01)
}

func gammaInvSubnormal[T Float](t *testing.T, factor, shape T) {
	t.Helper()
	minX := T(minPositive[T]() * epsilon[T]())
	x, err := GammaPInv(1, minX)
	require(t, err == nil && x == minX, x, minX, err)
	p, err := GammaP(T(0.5), minX)
	require(t, err == nil, err)
	x, err = GammaPInv(T(0.5), T(p*factor))
	require(t, err == nil && x == 0 && p >= T(p*factor), x, p, err)
	x, err = GammaQInv(shape, T(0.9))
	require(t, err == nil && x == 0, x, err)
	q, err := GammaQ(shape, minX)
	require(t, err == nil && q <= 0.9, q, err)
}
