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

// Given invalid inputs and endpoints, when evaluated, then checks precede endpoint shortcuts.
func TestGammaPAndGammaQAndInvBoundaries(t *testing.T) {
	gammaBoundaries[float64](t)
	gammaBoundaries[float32](t)
}

func gammaBoundaries[T Float](t *testing.T) {
	t.Helper()
	for i, f := range []func(T, T) (T, error){GammaP[T], GammaQ[T], GammaPInv[T], GammaQInv[T]} {
		for _, bad := range []T{0, T(math.Copysign(0, -1)), -1, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
			_, err := f(bad, T(math.NaN()))
			require(t, expectedError("InvalidInput:a", err), i, bad, err)
		}
		for _, bad := range []T{-1, -minPositive[T]() * epsilon[T](), T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1)), choose(i < 2, T(math.Copysign(0, -1)), T(1.1))} {
			_, err := f(1, bad)
			require(t, expectedError([]string{"InvalidInput:x", "InvalidInput:x", "InvalidInput:p", "InvalidInput:q"}[i], err), i, bad, err)
		}
		for _, a := range []T{1e-10, 0.5, 1, 2.5, 30, 300, 1e4, 1e6} {
			y, err := f(a, choose(i == 3, T(1), T(0)))
			require(t, err == nil && y == choose(i == 1, T(1), T(0)), i, a, y, err)
			if i >= 2 {
				_, err = f(a, choose(i == 3, T(0), T(1)))
				require(t, expectedError("NoValue", err), i, a, err)
			}
		}
	}
}
