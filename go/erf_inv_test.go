package special

import (
	"math"
	"testing"
)

// Given probabilities, when inverse APIs run, then fixtures, symmetry and round trips hold.
func TestErfInvErfcInvLnNormalQuantile(t *testing.T) {
	testInverses[float64](t)
	testInverses[float32](t)
}

func testInverses[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		name string
		f    func(T) (T, error)
		rows int
	}{{"erf_inv", ErfInv[T], choose(is32[T](), 26, 32)}, {"erfc_inv", ErfcInv[T], choose(is32[T](), 19, 22)}} {
		r := replay1(t, c.name, c.f)
		t.Logf("%s: %+v", c.name, r)
		require(t, r.rows == c.rows && r.errorRows == 7, r)
	}
	replayExtra(t, "normal_quantile", 37, map[string]func(T) (T, error){"normal_quantile": NormalQuantile[T], "normal_quantile_upper": NormalQuantileUpper[T], "ln_normal_quantile": LnNormalQuantile[T]})
	for _, v := range []float64{-.9, -.3, 1e-10, .2, .5, .99} {
		p := T(v)
		require(t, close(evaluated(t, Erf[T], evaluated(t, ErfInv[T], p)), p, 64), p)
	}
	for _, v := range []float64{1e-300, 1e-20, .01, .4, 1.3, 1.999} {
		q := T(v)
		if q > 0 {
			require(t, close(evaluated(t, Erfc[T], evaluated(t, ErfcInv[T], q)), q, 64), q)
		}
	}
	for _, v := range []float64{1e-10, .2, .5, .9, .99} {
		p := T(v)
		require(t, evaluated(t, ErfInv[T], -p) == -evaluated(t, ErfInv[T], p), p)
	}
	for _, v := range []float64{.01, .3} {
		q := T(v)
		require(t, close(evaluated(t, ErfcInv[T], 2-q), -evaluated(t, ErfcInv[T], q), 16), q)
	}
	require(t, evaluated(t, ErfInv[T], 0) == 0 && evaluated(t, ErfcInv[T], 1) == 0, "zeros")
	testNormalProperties[T](t)
}

func testNormalProperties[T Float](t *testing.T) {
	t.Helper()
	previous := T(math.Inf(-1))
	for _, v := range []float64{1e-30, 1e-6, .1, .25, .5, .75, .99} {
		p := T(v)
		x := evaluated(t, NormalQuantile[T], p)
		require(t, x > previous, "order")
		previous = x
		require(t, close(evaluated(t, NormalCdf[T], x), p, 256), p)
		require(t, math.Float64bits(float64(evaluated(t, NormalQuantileUpper[T], p))) == math.Float64bits(float64(-x)), "upper symmetry")
	}
	for _, v := range []float64{-1e5, -1000, -100, -1, -.1} {
		y := T(v)
		require(t, close(evaluated(t, LnNormalCdf[T], evaluated(t, LnNormalQuantile[T], y)), y, 256), y)
	}
	require(t, evaluated(t, NormalQuantile[T], .5) == 0, "median")
	maximum := fromF64[T](choose(is32[T](), float64(math.MaxFloat32), math.MaxFloat64))
	require(t, close(evaluated(t, LnNormalQuantile[T], -maximum)/sqrt(maximum), -sqrt(T(2)), 256), "extreme")
	for _, c := range []struct {
		f    func(T) (T, error)
		name string
		a, b T
	}{{ErfInv[T], "p", -1, 1}, {ErfcInv[T], "q", 0, 2}, {NormalQuantile[T], "p", 0, 1}, {NormalQuantileUpper[T], "q", 0, 1}} {
		for _, x := range []T{c.a, c.b} {
			_, err := c.f(x)
			require(t, expectedError("NoValue", err), err)
		}
		for _, x := range []T{c.a - 1, c.b + 1, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
			_, err := c.f(x)
			require(t, expectedError("InvalidInput:"+c.name, err), err)
		}
	}
}

func TestErfInvNewton(t *testing.T) {
	testNewton[float64](t)
	testNewton[float32](t)
	root, err := newtonSolve(0., 1., .2, true, func(x float64) (float64, float64, error) { return x - .3, 1e-12, nil })
	require(t, err == nil && math.Abs(root-.3) <= 4*eps[float64]()*.3, root, err)
}

func testNewton[T Float](t *testing.T) {
	t.Helper()
	root, err := newtonSolve(T(0), T(1), T(.2), true, func(x T) (T, T, error) { return T(x*x) - .25, 2 * x, nil })
	require(t, err == nil && abs(root-.5) <= 4*epsilon[T](), root, err)
}
