package special

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// kumPoints reads the rows of one kind from a reference file of tests/ in place.
func kumPoints(t *testing.T, path, kind string) [][]float64 {
	t.Helper()
	data, err := os.ReadFile(path) // #nosec G304 -- reference file of tests/, path fixed by the test
	if err != nil {
		t.Fatal(err)
	}
	var out [][]float64
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		k, rest, _ := strings.Cut(line, "\t")
		if k != kind {
			continue
		}
		for _, p := range strings.Split(rest, ";") {
			var row []float64
			for _, f := range strings.Split(p, ",") {
				v, err := strconv.ParseFloat(f, 64)
				if err != nil && !errors.Is(err, strconv.ErrRange) {
					t.Fatal(err)
				}
				row = append(row, v)
			}
			out = append(out, row)
		}
	}
	return out
}

func kumUnsupported(err error) bool {
	var nv *NoValueError
	return errors.As(err, &nv) && strings.HasPrefix(nv.Reason, "not supported")
}

func kumDocumented(a, x float64) bool {
	return (a <= -25 && x >= 5 && x <= 400) || (a >= 20 && x >= -400 && x <= -5)
}

const kumData = "../tests/data/hyp1f1/hyp1f1.tsv"

func TestHyp1F1Replay(t *testing.T) {
	pts := kumPoints(t, kumData, "hyp1f1")
	if len(pts) < 2000 {
		t.Fatal(len(pts))
	}
	for _, p := range pts {
		a, b, x, want := p[0], p[1], p[2], p[3]
		got, err := Hyp1F1(a, b, x)
		var nv *NoValueError
		switch {
		case err == nil:
			if p[4] <= 0.5 && math.Abs((got-want)/want) > 1e-13 {
				t.Fatalf("M(%v,%v,%v) = %g want %g", a, b, x, got, want)
			}
		case kumUnsupported(err):
			if !kumDocumented(a, x) {
				t.Fatalf("undocumented unsupported M(%v,%v,%v)", a, b, x)
			}
		case errors.As(err, &nv) && strings.HasPrefix(nv.Reason, "overflow"):
			if math.Abs(want) <= 1e300 {
				t.Fatalf("overflow M(%v,%v,%v)", a, b, x)
			}
		default:
			t.Fatalf("M(%v,%v,%v): %v", a, b, x, err)
		}
	}
}

func TestHyp1F1RegularizedReplay(t *testing.T) {
	for _, p := range kumPoints(t, kumData, "hyp1f1_regularized") {
		a, b, x, want := p[0], p[1], p[2], p[3]
		got, err := Hyp1F1Regularized(a, b, x)
		switch {
		case err == nil:
			if !(math.Abs((got-want)/want) <= 1e-13 || want == 0 && got == 0) {
				t.Fatalf("R(%v,%v,%v) = %g want %g", a, b, x, got, want)
			}
		case kumUnsupported(err):
			if !kumDocumented(a, x) && math.Abs(want) >= 1e-12 {
				t.Fatalf("R(%v,%v,%v)", a, b, x)
			}
		default:
			t.Fatalf("R(%v,%v,%v): %v", a, b, x, err)
		}
	}
}

func TestLnHyp1F1Replay(t *testing.T) {
	for _, p := range kumPoints(t, kumData, "ln_hyp1f1") {
		a, b, x, want, sign := p[0], p[1], p[2], p[3], p[4]
		l, s, err := LnHyp1F1(a, b, x)
		switch {
		case err == nil:
			if s != sign || math.Abs(l-want)/math.Max(math.Abs(want), 1) > 1e-13 {
				t.Fatalf("ln M(%v,%v,%v) = %g sign %g want %g %g", a, b, x, l, s, want, sign)
			}
		case kumUnsupported(err):
			if !kumDocumented(a, x) {
				t.Fatalf("ln M(%v,%v,%v)", a, b, x)
			}
		default:
			t.Fatal(err)
		}
	}
}

func TestHyp1F1InvalidInput(t *testing.T) {
	check := func(err error, name string) {
		t.Helper()
		var in *InvalidInputError
		if !errors.As(err, &in) || in.Name != name {
			t.Fatalf("want invalid %s, got %v", name, err)
		}
	}
	_, err := Hyp1F1(51.0, 2.0, 1.0)
	check(err, "a")
	_, err = Hyp1F1(1.0, 2.0, 701.0)
	check(err, "x")
	_, err = Hyp1F1(1.0, -2.0, 1.0)
	check(err, "b")
	_, err = Hyp1F1Regularized(1.0, -100.5, 1.0)
	check(err, "b")
	_, err = HyperU(1.0, 1.0, 0.0)
	check(err, "x")
	if v, err := Hyp1F1(1.0, 2.0, 1.0); err != nil || math.Abs(v-1.7182818284590452) > 1e-13 {
		t.Fatal(v, err)
	}
	if v, err := Hyp1F1Regularized(1.0, 0.0, 1.0); err != nil || math.Abs(v-math.E) > 1e-13 {
		t.Fatal(v, err)
	}
}

func kumWhole(v float64) bool { return v-math.Round(v) == 0 }

func kumUDocumented(a, b, x float64) bool {
	c := a - b + 1
	if (a <= 0 && kumWhole(a)) || (c <= 0 && kumWhole(c)) {
		return -math.Min(a, c) >= 25 && x >= 20 || x >= 100
	}
	return math.Abs(b-math.Round(b)) < 0.05 || x >= 1 || a > 1 && x > 0.01
}

func TestHyperUReplay(t *testing.T) {
	data, err := os.ReadFile("../tests/data/hyperu/hyperu.tsv")
	if err != nil {
		t.Fatal(err)
	}
	checked := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		_, rest, _ := strings.Cut(line, "\t")
		for _, pt := range strings.Split(rest, ";") {
			var p []float64
			for _, f := range strings.Split(pt, ",") {
				v, _ := strconv.ParseFloat(f, 64)
				p = append(p, v)
			}
			a, b, x, want := p[0], p[1], p[2], p[3]
			got, err := HyperU(a, b, x)
			if err == nil {
				if p[4] <= 0.5 {
					if e := math.Abs((got - want) / want); e > 1e-13 {
						t.Fatalf("U(%v,%v,%v) = %g want %g err %g", a, b, x, got, want, e)
					}
					checked++
				}
				continue
			}
			if !kumUnsupported(err) {
				t.Fatalf("U(%v,%v,%v): %v", a, b, x, err)
			}
			if !kumUDocumented(a, b, x) {
				t.Fatalf("undocumented unsupported U(%v,%v,%v)", a, b, x)
			}
		}
	}
	if checked < 500 {
		t.Fatal(checked)
	}
	if u, err := HyperU(0.5, 0.5, 1.0); err != nil || math.Abs(u-0.7578721561413121) > 1e-13 {
		t.Fatal(u, err)
	}
}
