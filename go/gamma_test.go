package special

import (
	"errors"
	"math"
	"testing"
)

func TestGammaReplay(t *testing.T) {
	gammaReplay[float64](t)
	gammaReplay[float32](t)
}

func gammaReplay[T Float](t *testing.T) {
	t.Helper()
	for i, row := range []struct {
		name string
		f    func(T) (T, error)
	}{{"gamma", Gamma[T]}, {"ln_gamma", LnGamma[T]}, {"gamma_sign", GammaSign[T]}} {
		r := replay1(t, row.name, row.f)
		t.Logf("%s f32=%v: %+v", row.name, is32[T](), r)
		counts := choose(is32[T](), [3][2]int{{69, 25}, {76, 11}, {78, 11}}, [3][2]int{{78, 18}, {87, 9}, {87, 8}})
		require(t, r.rows == counts[i][0] && r.errorRows == counts[i][1], r)
	}
}

func TestGammaIdentities(t *testing.T) {
	for _, x := range []float64{1e-8, .1, .3, .5, .9, 1.3, 2.7, 4.4, 9.5, 10.5, 25.25, 60.75, -.3, -7.6} {
		g := evaluated(t, Gamma[float64], x)
		require(t, close(evaluated(t, Gamma[float64], x+1), x*g, 64), "recurrence", x)
		require(t, close(math.Exp(evaluated(t, LnGamma[float64], x))*evaluated(t, GammaSign[float64], x), g, 512), "log and sign", x)
	}
	for _, x := range []float64{.1, .25, .3, .5, .75, 1.5, -2.25, 3.7} {
		require(t, close(evaluated(t, Gamma[float64], x)*evaluated(t, Gamma[float64], 1-x), math.Pi/math.Sin(math.Pi*x), 128), "reflection", x)
	}
	for _, x := range []float64{.3, 1, 2.6, 7.25, 30.5} {
		require(t, close(evaluated(t, Gamma[float64], x)*evaluated(t, Gamma[float64], x+.5), math.Pow(2, 1-2*x)*math.SqrtPi*evaluated(t, Gamma[float64], 2*x), 256), "duplication", x)
	}
	f := 1.0
	for n := 1; n <= 25; n++ {
		require(t, close(evaluated(t, Gamma[float64], float64(n)), f, 16), "factorial", n)
		f *= float64(n)
	}
}

func TestGammaPrecisionAndErrors(t *testing.T) {
	for _, x := range []float32{.25, 1.5, 3, 7.7, 12, 30, -.5, -3.3} {
		for _, p := range [][2]float64{{float64(evaluated(t, Gamma[float32], x)), evaluated(t, Gamma[float64], float64(x))}, {float64(evaluated(t, LnGamma[float32], x)), evaluated(t, LnGamma[float64], float64(x))}} {
			require(t, math.Abs(p[0]-p[1])/math.Max(math.Abs(p[1]), 1) < 64*eps[float32](), x, p)
		}
	}
	for _, f := range []func(float64) (float64, error){Gamma[float64], LnGamma[float64], GammaSign[float64]} {
		for _, x := range []float64{0, math.Copysign(0, -1), -1, -2, -1e20} {
			_, err := f(x)
			var pole *NoValueError
			require(t, errors.As(err, &pole) && pole.Reason == "the argument is a pole of the function", x, err)
		}
		for _, x := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, err := f(x)
			assertInput(t, err, "x", rFinite)
		}
	}
	_, err := Gamma(171.7)
	require(t, errors.Is(err, ErrNoValue), err)
	_, err = Gamma(float32(35.1))
	require(t, errors.Is(err, ErrNoValue), err)
	evaluated(t, LnGamma[float64], 1e300)
}

func assertInput(t *testing.T, err error, name, reason string) {
	t.Helper()
	var input *InvalidInputError
	require(t, errors.As(err, &input) && input.Name == name && input.Reason == reason, err, name, reason)
}

func TestGammaInternals(t *testing.T) {
	for _, n := range []float64{-7, -2, -1, 0, 1, 3, 1e15} {
		require(t, sinPi(n) == 0 && cosPi(n+.5) == 0, n)
	}
	require(t, close(sinPi(.5), 1, 1) && close(sinPi(-2.5), -1, 1) && close(sinPi(1e-300), math.Pi*1e-300, 2) && close(cosPi(2.0), 1, 1) && cosPi(float32(1)) == -1, "trig")
	a := 1e-10
	require(t, close(lnGamma1p(a), a*(-eulerGamma+math.Pi*math.Pi/12*a), 4) && lnGamma1p(0.0) == 0 && close(lnGamma1p(1.0)+1, 1, 2), "ln gamma 1p")
	for _, p := range [][2]float64{{10, 1}, {20, .5}, {50.5, -10.25}, {1e5, 3}} {
		y, n := p[0], p[1]
		require(t, math.Abs(lnGammaDifference(y, n)-(lnGammaCore(y+n)-lnGammaCore(y))) <= 64*eps[float64]()*math.Abs(lnGammaCore(y+n)), p)
	}
	require(t, close(lnGammaDifference(10.0, 1.0), math.Log(10), 8), "difference recurrence")
	require(t, math.IsInf(gammaCore(171.7), 1) && math.IsInf(float64(gammaCore(float32(35.1))), 1), "core overflow")
}
