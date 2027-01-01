package special

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func TestPropagateCorrelated(t *testing.T) {
	x := []Measured{{1, 0.5}, {2, 0.25}}
	g := []float64{2, -3}
	rule := Rule{Names: []string{"a", "b"}}
	mats := [][][]float64{nil, {{1, 0}, {0, 1}}, {{1, 0.5}, {0.5, 1}}}
	for _, r := range mats {
		res := Propagate(rule, x, r, 7, g)
		if res.Err != nil {
			t.Fatal(res.Err)
		}
		want := 0.0
		for i := range x {
			for j := range x {
				rij := 0.0
				switch {
				case r == nil && i == j:
					rij = 1
				case r != nil:
					rij = r[i][j]
				}
				want += g[i] * g[j] * x[i].StdDev * x[j].StdDev * rij
			}
		}
		if res.StdDev != math.Sqrt(want) || res.Gradient[1] != -3 {
			t.Fatalf("got %v want %v", res.StdDev, math.Sqrt(want))
		}
	}
	bad := [][]float64{{1, 2}, {2, 1}}
	if res := Propagate(rule, x, bad, 7, g); !errors.As(res.Err, new(*BadCorrelationError)) {
		t.Fatal("expected correlation error")
	}
}

func TestPropagateExact(t *testing.T) {
	g := []float64{2, 3}
	res := Propagate(Rule{}, []Measured{Exact(1), {2, 0.5}}, nil, 0, g)
	if res.StdDev != 1.5 {
		t.Fatal(res.StdDev)
	}
	res = Propagate(Rule{}, []Measured{Exact(1), Exact(2)}, nil, 0, g)
	if res.StdDev != 0 || res.Err != nil {
		t.Fatal(res)
	}
}

func TestInvalidStdDev(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1, s)
		var e *BadStdDevError
		if !errors.As(err, &e) || !strings.Contains(err.Error(), "std_dev") {
			t.Fatal(s, err)
		}
		res := Propagate(Rule{Names: []string{"x"}}, []Measured{{1, s}}, nil, 0, []float64{1})
		if !errors.As(res.Err, &e) || e.Input != "x" {
			t.Fatal(res.Err)
		}
	}
}

func TestRangeWarningsAndErrors(t *testing.T) {
	rule := Rule{Names: []string{"x"}, Lo: []float64{0}, Hi: []float64{10}}
	res := Propagate(rule, []Measured{{1, 0.6}}, nil, 0, []float64{1})
	if res.Err != nil || res.Warning == nil || res.Warning.Input != "x" || res.Warning.Kind != "near_limit" ||
		!strings.Contains(res.String(), "near_limit: x") {
		t.Fatal(res)
	}
	res = Propagate(rule, []Measured{{-1, 0.1}}, nil, 0, []float64{1})
	var e *InvalidInputError
	if !errors.As(res.Err, &e) || !errors.Is(res.Err, ErrInvalidInput) {
		t.Fatal(res.Err)
	}
}

func TestPropagateOverflowUncertainty(t *testing.T) {
	rule := Rule{}
	cases := []struct {
		name string
		x    []Measured
		g    []float64
		corr [][]float64
		want float64
	}{
		{"zero deviation", []Measured{{1, 0}, {1, 1}}, []float64{1e200, 1}, nil, 1},
		{"negative correlation", []Measured{{1, 1}, {1, 1}}, []float64{1e200, 1e200}, [][]float64{{1, -0.5}, {-0.5, 1}}, 1e200},
		{"ordinary", []Measured{{1, 0}, {1, 2}}, []float64{1e200, 1}, nil, 2},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			res := Propagate(rule, tc.x, tc.corr, 1, tc.g)
			if res.Err != nil || res.StdDev != tc.want {
				t.Fatalf("got std_dev=%g err=%v, want %g", res.StdDev, res.Err, tc.want)
			}
		})
	}
}
