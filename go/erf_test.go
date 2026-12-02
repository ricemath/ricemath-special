package special

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"
)

func TestReplayErfF64(t *testing.T)  { checkReplay(t, replay1(t, "erf", Erf[float64]), 74) }
func TestReplayErfF32(t *testing.T)  { checkReplay(t, replay1(t, "erf", Erf[float32]), 68) }
func TestReplayErfcF64(t *testing.T) { checkReplay(t, replay1(t, "erfc", Erfc[float64]), 67) }
func TestReplayErfcF32(t *testing.T) { checkReplay(t, replay1(t, "erfc", Erfc[float32]), 58) }
func checkReplay(t *testing.T, r report, rows int) {
	t.Helper()
	t.Logf("%+v", r)
	require(t, r.rows == rows && r.errorRows == 3, "report: , want  rows and 3 errors", r, rows)
}

func TestErfOddness(t *testing.T) {
	for _, x := range []float64{1e-10, .3, 1, 2.5, 5} {
		a, e := Erf(-x)
		b, f := Erf(x)
		c, g := Erfc(-x)
		d, h := Erfc(x)
		require(t, e == nil && f == nil && g == nil && h == nil && a == -b && close(c, 2-d, 16), "oddness at ", x)
	}
}

func TestErfPlusErfcIsOne(t *testing.T) {
	for _, x := range []float64{-3, -.5, 0, .5, 1, 1.5, 3} {
		a, e := Erf(x)
		b, f := Erfc(x)
		require(t, e == nil && f == nil && close(a+b, 1, 16), "complement at ", x)
	}
}

func TestErfZeroUnderflowAndInput(t *testing.T) {
	a, e := Erf(0.0)
	b, f := Erfc(0.0)
	c, g := Erfc(30.0)
	require(t, a == 0 && b == 1 && c == 0 && e == nil && f == nil && g == nil, "zero or underflow")
	for _, x := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		for _, fn := range []func(float64) (float64, error){Erf[float64], Erfc[float64]} {
			_, err := fn(x)
			var input *InvalidInputError
			require(t, errors.As(err, &input) && input.Name == "x" && input.Reason == "must be finite", "input : ", x, err)
		}
	}
}

func TestErfSeriesIsZeroAtZeroAndOdd(t *testing.T) {
	require(t, series(0.0) == 0 && series(float32(0)) == 0, "zero")
	for _, x := range []float64{1e-8, .2, .5, 1} {
		require(t, series(-x) == -series(x), "odd at ", x)
	}
	require(t, series(float32(-1)) == -series(float32(1)), "float32 oddness")
}
func TestErfSeriesAtOne(t *testing.T) { testErfInternals[float64](t); testErfInternals[float32](t) }
func testErfInternals[T Float](t *testing.T) {
	t.Helper()
	factor := fromF64[T](2 / math.SqrtPi)
	y := series(T(1))
	require(t, y > 0 && y < factor, "series bounds")
	v, err := cfx(T(1))
	require(t, err == nil && v > 0 && v < factor*.5, "cfx at one", v, err)
	x := choose(is32[T](), T(5), T(6))
	v, err = cfx(x)
	tail := factor * .5 / x
	require(t, err == nil && v > 0 && v < tail && abs(tail-v) <= tail/(x*x), "cfx tail", v, err)
}

type replayCapture struct{ message string }

func (c *replayCapture) Helper()                        {}
func (c *replayCapture) Errorf(format string, a ...any) { c.message = fmt.Sprintf(format, a...) }
func TestReplayRejectsPerturbation(t *testing.T) {
	c := &replayCapture{}
	replay1(c, "erf", func(x float64) (float64, error) { y, err := Erf(x); return y * (1 + 1e-6), err })
	require(t, strings.HasPrefix(c.message, "failed rows"), "missing rejection: ", c.message)
	c.message = ""
	replay2(c, "beta", func(a, b float64) (float64, error) { return a + b, nil })
	require(t, strings.HasPrefix(c.message, "failed rows"), "binary adapter")
	c.message = ""
	replay3(c, "beta_inc", func(a, b, x float64) (float64, error) { return (a + b) * x, nil })
	require(t, strings.HasPrefix(c.message, "failed rows"), "ternary adapter")
	c.message = ""
	replay1(c, "absent", Erf[float64])
	require(t, strings.HasPrefix(c.message, "failed rows"), "missing function accepted")
}

func require(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}
