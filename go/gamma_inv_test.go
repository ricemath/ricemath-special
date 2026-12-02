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

