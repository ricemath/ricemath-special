package special

import (
	"errors"
	"math"
	"testing"
)

func TestGammaReplay(t *testing.T) {
	gammaFamilyReplay[float64](t)
	gammaFamilyReplay[float32](t)
}

func TestGammaErrorsAndZeros(t *testing.T) {
	for _, f := range []func(float64) (float64, error){Gamma[float64], LnGamma[float64], GammaSign[float64]} {
		for _, x := range []float64{0, math.Copysign(0, -1), -1, -2, -1e20, math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, err := f(x)
			var input *InvalidInputError
			var pole *NoValueError
			require(t, choose(isFinite(x), errors.As(err, &pole), errors.As(err, &input) && input.Name == "x" && input.Reason == rFinite), x, err)
		}
	}
	for _, n := range []float64{-7, -2, -1, 0, 1, 3, 1e15} {
		require(t, sinPi(n) == 0 && cosPi(n+.5) == 0, n)
	}
}
