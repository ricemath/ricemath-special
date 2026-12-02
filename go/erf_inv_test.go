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
	inv := bind(t, ErfInv[T])
	cinv := bind(t, ErfcInv[T])
	erf := bind(t, Erf[T])
	erfc := bind(t, Erfc[T])
	quantile := bind(t, NormalQuantile[T])
	cdf := bind(t, NormalCdf[T])
	logCDF := bind(t, LnNormalCdf[T])
	logQuantile := bind(t, LnNormalQuantile[T])
	upper := bind(t, NormalQuantileUpper[T])
	assertReplay(t, "erf_inv", ErfInv[T], choose(is32[T](), 26, 32), 7)
	assertReplay(t, "erfc_inv", ErfcInv[T], choose(is32[T](), 19, 22), 7)
	replayExtra(t, "normal_quantile", 37, map[string]func(T) (T, error){"normal_quantile": NormalQuantile[T], "normal_quantile_upper": NormalQuantileUpper[T], "ln_normal_quantile": LnNormalQuantile[T]})
	each(t, []T{-.9, -.3, 1e-10, .2, .5, .99}, func(p T) { require(t, close(erf(inv(p)), p, 64), p) })
	each(t, []T{1e-300, 1e-20, .01, .4, 1.3, 1.999}, func(q T) {
		if q > 0 {
			require(t, close(erfc(cinv(q)), q, 64), q)
		}
	})
	each(t, []T{1e-10, .2, .5, .9, .99}, func(p T) { require(t, inv(-p) == -inv(p), p) })
	each(t, []T{.01, .3}, func(q T) { require(t, close(cinv(2-q), -cinv(q), 16), q) })
	require(t, inv(0) == 0 && cinv(1) == 0, "zeros")
	previous := T(math.Inf(-1))
	each(t, []T{1e-30, 1e-6, .1, .25, .5, .75, .99}, func(p T) {
		x := quantile(p)
		require(t, x > previous, "order")
		previous = x
		require(t, close(cdf(x), p, 256), p)
		require(t, math.Float64bits(float64(upper(p))) == math.Float64bits(float64(-x)), "upper symmetry")
	})
	each(t, []T{-1e5, -1000, -100, -1, -.1}, func(y T) {
		require(t, close(logCDF(logQuantile(y)), y, 256), y)
	})
	require(t, quantile(.5) == 0, "median")
	maximum := fromF64[T](choose(is32[T](), float64(math.MaxFloat32), math.MaxFloat64))
	require(t, close(logQuantile(-maximum)/sqrt(maximum), -sqrt(T(2)), 256), "extreme")
	for _, c := range []struct {
		f    func(T) (T, error)
		name string
		a, b T
	}{{ErfInv[T], "p", -1, 1}, {ErfcInv[T], "q", 0, 2}} {
		each(t, []T{c.a, c.b}, func(x T) { _, err := c.f(x); require(t, expectedError("NoValue", err), err) })
		each(t, []T{c.a - 1, c.b + 1, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))}, func(x T) { _, err := c.f(x); require(t, expectedError("InvalidInput:"+c.name, err), err) })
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
