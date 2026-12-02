package special

import (
	"math"
	"testing"
)

// Given oracle inverse rows, when replayed, then both float types meet O, X and P bounds.
func TestGammaPInvAndGammaQInvReplay(t *testing.T) {
	gammaReplay[float64](t, true)
	gammaReplay[float32](t, true)
}

// Given shapes and probabilities, when inverted, then the forward tail recovers the target.
func TestGammaPInvAndGammaQInvRoundTrips(t *testing.T) {
	for _, a := range []float64{1e-3, 0.5, 4, 300} {
		for _, target := range []float64{1e-50, 0.01, 0.5, 0.9} {
			for _, lower := range []bool{true, false} {
				inverse := choose(lower, GammaPInv[float64], GammaQInv[float64])
				forward := choose(lower, GammaP[float64], GammaQ[float64])
				x, err := inverse(a, target)
				require(t, err == nil, a, target, err)
				if x == 0 {
					v, e := forward(a, math.SmallestNonzeroFloat64)
					require(t, e == nil && choose(lower, v >= target, v <= target), a, target, v, e)
					continue
				}
				p, e := GammaP(a, x)
				q, f := GammaQ(a, x)
				got := choose(lower, p, q)
				first := got
				if x >= a+1 {
					first = q
				} else if a >= 1 {
					first = p
				}
				lg, g := LnGamma(a + 1)
				method := math.Abs(first) * (math.Abs(a*math.Log(x)) + x + math.Abs(lg))
				require(t, e == nil && f == nil && g == nil && math.Abs(got-target) <= 256*eps[float64]()*(target+method), a, target, x, got, e, f, g)
			}
		}
	}
}

func TestGammaPInvExponentialIdentity(t *testing.T) {
	for _, p := range []float64{1e-8, 0.3, 0.9} {
		x, e := GammaPInv(1, p)
		require(t, e == nil && close(x, -math.Log1p(-p), 256), p, x, e)
	}
}

func TestGammaPInvAndGammaQInvEndpointsAndInvalidInputs(t *testing.T) {
	for _, a := range []float64{1e-10, 0.5, 1, 300, 1e4} {
		p, e := GammaPInv(a, 0)
		q, f := GammaQInv(a, 1)
		require(t, e == nil && f == nil && p == 0 && q == 0, a, p, q, e, f)
		_, e = GammaPInv(a, 1)
		_, f = GammaQInv(a, 0)
		require(t, expectedError("NoValue", e) && expectedError("NoValue", f), a, e, f)
	}
	for i, f := range []func(float64, float64) (float64, error){GammaPInv[float64], GammaQInv[float64]} {
		for _, a := range []float64{0, math.Copysign(0, -1), -1, math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, e := f(a, math.NaN())
			require(t, expectedError("InvalidInput:a", e), a, e)
		}
		for _, p := range []float64{-0.1, 1.1, math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, e := f(1, p)
			require(t, expectedError(choose(i == 0, "InvalidInput:p", "InvalidInput:q"), e), p, e)
		}
	}
}

func TestGammaPInvAndGammaQInvSubnormalLimits(t *testing.T) {
	gammaSubnormals[float64](t, 0.001, 0.5)
	gammaSubnormals[float32](t, 0.01, 0.75)
}

func gammaSubnormals[T Float](t *testing.T, shape, fraction T) {
	t.Helper()
	tiny := minPositive[T]() * epsilon[T]()
	t.Logf("float32=%t tiny=%g log=%g exp(log)=%g", is32[T](), tiny, ln(float64(tiny)), exp(ln(float64(tiny))))
 x, e := GammaPInv(1, tiny)
	require(t, e == nil && x == tiny, x, e)
	p, e := GammaP(T(0.5), tiny)
	require(t, e == nil, e)
	x, e = GammaPInv(T(0.5), p*fraction)
	require(t, e == nil && x == 0 && p >= p*fraction, x, e)
	x, e = GammaQInv(shape, T(0.9))
	q, f := GammaQ(shape, tiny)
	require(t, e == nil && f == nil && x == 0 && q <= 0.9, x, q, e, f)
}
