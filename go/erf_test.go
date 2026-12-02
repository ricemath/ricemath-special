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
	if r.rows != rows || r.errorRows != 3 {
		t.Errorf("report: %+v, want %d rows and 3 errors", r, rows)
	}
}

func TestErfOddness(t *testing.T) {
	for _, x := range []float64{1e-10, .3, 1, 2.5, 5} {
		a, e := Erf(-x)
		b, f := Erf(x)
		c, g := Erfc(-x)
		d, h := Erfc(x)
		if e != nil || f != nil || g != nil || h != nil || a != -b || !close(c, 2-d, 16) {
			t.Errorf("oddness at %g", x)
		}
	}
}

func TestErfPlusErfcIsOne(t *testing.T) {
	for _, x := range []float64{-3, -.5, 0, .5, 1, 1.5, 3} {
		a, e := Erf(x)
		b, f := Erfc(x)
		if e != nil || f != nil || !close(a+b, 1, 16) {
			t.Errorf("complement at %g", x)
		}
	}
}

func TestErfZeroUnderflowAndInput(t *testing.T) {
	a, e := Erf(0.0)
	b, f := Erfc(0.0)
	c, g := Erfc(30.0)
	if a != 0 || b != 1 || c != 0 || e != nil || f != nil || g != nil {
		t.Fatal("zero or underflow")
	}
	for _, x := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		for _, fn := range []func(float64) (float64, error){Erf[float64], Erfc[float64]} {
			_, err := fn(x)
			var input *InvalidInputError
			if !errors.As(err, &input) || input.Name != "x" || input.Reason != "must be finite" {
				t.Errorf("input %g: %v", x, err)
			}
		}
	}
}

func TestErfSeriesIsZeroAtZeroAndOdd(t *testing.T) {
	if series(0.0) != 0 || series(float32(0)) != 0 {
		t.Fatal("zero")
	}
	for _, x := range []float64{1e-8, .2, .5, 1} {
		if series(-x) != -series(x) {
			t.Errorf("odd at %g", x)
		}
	}
	if series(float32(-1)) != -series(float32(1)) {
		t.Fatal("float32 oddness")
	}
}
func TestErfSeriesAtOne(t *testing.T) { testErfInternals[float64](t); testErfInternals[float32](t) }
func testErfInternals[T Float](t *testing.T) {
	t.Helper()
	factor := fromF64[T](2 / math.SqrtPi)
	if y := series(T(1)); !(y > 0 && y < factor) {
		t.Fatal("series bounds")
	}
	v, err := cfx(T(1))
	if err != nil || !(v > 0 && v < factor*.5) {
		t.Fatal("cfx at one", v, err)
	}
	x := T(6)
	if is32[T]() {
		x = 5
	}
	v, err = cfx(x)
	tail := factor * .5 / x
	if err != nil || !(v > 0 && v < tail) || abs(tail-v) > tail/(x*x) {
		t.Fatal("cfx tail", v, err)
	}
}

type replayCapture struct{ message string }

func (c *replayCapture) Helper()                        {}
func (c *replayCapture) Errorf(format string, a ...any) { c.message = fmt.Sprintf(format, a...) }
func TestReplayRejectsPerturbation(t *testing.T) {
	c := &replayCapture{}
	replay1(c, "erf", func(x float64) (float64, error) { y, err := Erf(x); return y * (1 + 1e-6), err })
	if !strings.HasPrefix(c.message, "failed rows") {
		t.Fatalf("missing rejection: %s", c.message)
	}
	c.message = ""
	replay1(c, "absent", Erf[float64])
	if !strings.HasPrefix(c.message, "failed rows") {
		t.Fatal("missing function accepted")
	}
}
