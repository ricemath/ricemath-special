package special

import (
	"math"
	"testing"
)

func TestBetaReplay(t *testing.T) {
	betaReplay[float64](t)
	betaReplay[float32](t)
}

func betaReplay[T Float](t *testing.T) {
	t.Helper()
	for i, row := range []struct {
		name string
		f    func(T, T) (T, error)
	}{{"beta", Beta[T]}, {"ln_beta", LnBeta[T]}} {
		r := replay2(t, row.name, row.f)
		t.Logf("%s f32=%v: %+v", row.name, is32[T](), r)
		counts := choose(is32[T](), [2]int{203, 241}, [2]int{269, 306})
		require(t, r.rows == counts[i] && r.errorRows == 12, r)
	}
}

func evaluated2[T Float](t *testing.T, f func(T, T) (T, error), a, b T) T {
	t.Helper()
	v, err := f(a, b)
	require(t, err == nil, a, b, err)
	return v
}

func TestBetaProperties(t *testing.T) {
	for _, a := range []float64{1e-3, .5, 2.5, 30, 1e5} {
		for _, b := range []float64{1e-3, .5, 2.5, 30, 1e5} {
			v := evaluated2(t, Beta[float64], a, b)
			l := evaluated2(t, LnBeta[float64], a, b)
			require(t, v == evaluated2(t, Beta[float64], b, a) && l == evaluated2(t, LnBeta[float64], b, a), "symmetry", a, b)
			if v > 1e-300 {
				require(t, close(math.Exp(l), v, 256), "logarithm", a, b)
			}
		}
	}
	for _, a := range []float64{.5, 3, 17.5, 200} {
		require(t, close(evaluated2(t, Beta[float64], a, 1), 1/a, 32), "unit", a)
	}
	for _, a := range []float64{.7, 2.5, 12} {
		for _, b := range []float64{.7, 2.5, 12} {
			require(t, close(evaluated2(t, Beta[float64], a, b), evaluated2(t, Beta[float64], a+1, b)+evaluated2(t, Beta[float64], a, b+1), 128), "recurrence", a, b)
		}
	}
}

func TestBetaGammaRatioInputOrder(t *testing.T) {
	for _, f := range []func(float64, float64) (float64, error){Beta[float64], LnBeta[float64], GammaRatio[float64]} {
		for _, bad := range []float64{0, math.Copysign(0, -1), -1, math.NaN(), math.Inf(1), math.Inf(-1)} {
			for _, b := range []float64{1, bad} {
				_, err := f(bad, b)
				assertInput(t, err, "a", rPositive)
			}
			_, err := f(1, bad)
			assertInput(t, err, "b", rPositive)
		}
	}
}
