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
		require(t, evaluated(t, Erf[float64], -x) == -evaluated(t, Erf[float64], x), "oddness at ", x)
		require(t, close(evaluated(t, Erfc[float64], -x), 2-evaluated(t, Erfc[float64], x), 16), "reflection at ", x)
	}
}

func TestErfPlusErfcIsOne(t *testing.T) {
	for _, x := range []float64{-3, -.5, 0, .5, 1, 1.5, 3} {
		require(t, close(evaluated(t, Erf[float64], x)+evaluated(t, Erfc[float64], x), 1, 16), "complement at ", x)
	}
}

func TestErfZeroUnderflowAndInput(t *testing.T) {
	require(t, evaluated(t, Erf[float64], 0) == 0 && evaluated(t, Erfc[float64], 0) == 1 && evaluated(t, Erfc[float64], 30) == 0, "zero or underflow")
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
	v := evaluated(t, cfx[T], 1)
	require(t, v > 0 && v < factor*.5, "cfx at one", v)
	x := choose(is32[T](), T(5), T(6))
	v = evaluated(t, cfx[T], x)
	tail := factor * .5 / x
	require(t, v > 0 && v < tail && abs(tail-v) <= tail/(x*x), "cfx tail", v)
}

type replayCapture struct{ message string }

func (c *replayCapture) Errorf(format string, a ...any) { c.message = fmt.Sprintf(format, a...) }
func TestReplayRejectsPerturbation(t *testing.T) {
	for _, run := range []func(reporter){
		func(c reporter) {
			replay1(c, "erf", func(x float64) (float64, error) { y, err := Erf(x); return y * (1 + 1e-6), err })
		},
		func(c reporter) { replay2(c, "beta", func(a, b float64) (float64, error) { return a + b, nil }) },
		func(c reporter) {
			replay3(c, "beta_inc", func(a, b, x float64) (float64, error) { return (a + b) * x, nil })
		},
		func(c reporter) { replay1(c, "absent", Erf[float64]) },
	} {
		c := &replayCapture{}
		run(c)
		require(t, strings.HasPrefix(c.message, "failed rows"), "missing rejection: ", c.message)
	}
}

func require(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}

func evaluated[T Float](t *testing.T, fn func(T) (T, error), x T) T {
	t.Helper()
	v, err := fn(x)
	require(t, err == nil, x, err)
	return v
}
