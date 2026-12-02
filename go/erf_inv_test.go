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
	assertReplay(t, "erf_inv", ErfInv[T], choose(is32[T](), 26, 32), 7)
	assertReplay(t, "erfc_inv", ErfcInv[T], choose(is32[T](), 19, 22), 7)
	replayExtra(t, "normal_quantile", 37, map[string]func(T) (T, error){"normal_quantile": NormalQuantile[T], "normal_quantile_upper": NormalQuantileUpper[T], "ln_normal_quantile": LnNormalQuantile[T]})
	each(t, []T{-.9, -.3, 1e-10, .2, .5, .99}, func(p T) { require(t, close(evaluated(t, Erf[T], evaluated(t, ErfInv[T], p)), p, 64), p) })
	each(t, []T{1e-300, 1e-20, .01, .4, 1.3, 1.999}, func(q T) {
		if q > 0 {
			require(t, close(evaluated(t, Erfc[T], evaluated(t, ErfcInv[T], q)), q, 64), q)
		}
	})
	each(t, []T{1e-10, .2, .5, .9, .99}, func(p T) { require(t, evaluated(t, ErfInv[T], -p) == -evaluated(t, ErfInv[T], p), p) })
	each(t, []T{.01, .3}, func(q T) { require(t, close(evaluated(t, ErfcInv[T], 2-q), -evaluated(t, ErfcInv[T], q), 16), q) })
	require(t, evaluated(t, ErfInv[T], 0) == 0 && evaluated(t, ErfcInv[T], 1) == 0, "zeros")
	previous := T(math.Inf(-1))
	each(t, []T{1e-30, 1e-6, .1, .25, .5, .75, .99}, func(p T) {
		x := evaluated(t, NormalQuantile[T], p)
		require(t, x > previous, "order")
		previous = x
		require(t, close(evaluated(t, NormalCdf[T], x), p, 256), p)
		require(t, math.Float64bits(float64(evaluated(t, NormalQuantileUpper[T], p))) == math.Float64bits(float64(-x)), "upper symmetry")
	})
	each(t, []T{-1e5, -1000, -100, -1, -.1}, func(y T) {
		require(t, close(evaluated(t, LnNormalCdf[T], evaluated(t, LnNormalQuantile[T], y)), y, 256), y)
	})
	require(t, evaluated(t, NormalQuantile[T], .5) == 0, "median")
	maximum := fromF64[T](choose(is32[T](), float64(math.MaxFloat32), math.MaxFloat64))
	require(t, close(evaluated(t, LnNormalQuantile[T], -maximum)/sqrt(maximum), -sqrt(T(2)), 256), "extreme")
	for name, f := range map[string]func(T) (T, error){"p": ErfInv[T], "q": ErfcInv[T]} {
		a, b := choose(name == "p", T(-1), T(0)), choose(name == "p", T(1), T(2))
		each(t, []T{a, b}, func(x T) { _, err := f(x); require(t, expectedError("NoValue", err), err) })
		each(t, []T{a - 1, b + 1, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))}, func(x T) { _, err := f(x); require(t, expectedError("InvalidInput:"+name, err), err) })
	}
}

func TestErfInvNewton(t *testing.T) { testNewton[float64](t); testNewton[float32](t) }
func testNewton[T Float](t *testing.T) {
	t.Helper()
	for _, sample := range []func(T) (T, T, error){
		func(x T) (T, T, error) { return T(x*x) - .25, 2 * x, nil },
		func(x T) (T, T, error) { return x - .3, 1e-12, nil },
	} {
		root, err := newtonSolve(T(0), T(1), T(.2), true, sample)
		require(t, err == nil, err)
		y, _, err := sample(root)
		require(t, err == nil && abs(y) <= 4*epsilon[T]()*abs(root), root, y, err)
	}
}
