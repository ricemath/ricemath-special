package special

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func gaussRel(got, want float64) float64 { return math.Abs(got-want) / math.Abs(want) }

// The reference file of tests/ is read in place, with the tolerance of the Rust test (1e-13).
func TestHyp2F1Replay(t *testing.T) {
	data, err := os.ReadFile("../tests/data/hyp2f1/hyp2f1_core.tsv")
	if err != nil {
		t.Fatal(err)
	}
	agree, refused := 0, 0
	header := true
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		if header {
			header = false
			continue
		}
		f := strings.Split(line, "\t")
		if len(f) != 7 {
			t.Fatalf("bad row %q", line)
		}
		var n [4]float64
		for i := range n {
			n[i], _ = strconv.ParseFloat(f[1+i], 64)
		}
		want, _ := strconv.ParseFloat(f[5], 64)
		call := Hyp2F1[float64]
		if f[0] != "hyp2f1" {
			call = Hyp2F1Regularized[float64]
		}
		got, err := call(n[0], n[1], n[2], n[3])
		var nv *NoValueError
		switch {
		case err == nil:
			if e := gaussRel(got, want); e > 1e-13 {
				t.Fatalf("%s %v: %g vs %g (rel %g)", f[0], n, got, want, e)
			}
			agree++
		case errors.As(err, &nv) && nv.Reason == "not supported":
			refused++
		default:
			t.Fatalf("%s %v: %v", f[0], n, err)
		}
	}
	if agree < 3000 || agree <= refused/2 {
		t.Fatalf("only %d rows agree (%d refused)", agree, refused)
	}
}

func TestHyp2F1SpotValuesAndInvalidInput(t *testing.T) {
	x := 0.37
	if v, _ := Hyp2F1(1.3, 2.1, 0.7, 0.0); v != 1 {
		t.Fatal(v)
	}
	if v, err := Hyp2F1(1.3, 2.1, 2.1, x); err != nil || gaussRel(v, math.Pow(1-x, -1.3)) > 1e-13 {
		t.Fatal(v, err)
	}
	if v, err := Hyp2F1(1.0, 1.0, 2.0, 0.5); err != nil || math.Abs(v-2*math.Ln2) > 1e-13 {
		t.Fatal(v, err)
	}
	if v, err := Hyp2F1(-2.0, 3.0, 4.0, 10.0); err != nil || gaussRel(v, 46) > 1e-13 {
		t.Fatal(v, err)
	}
	for _, f := range []func(float64, float64, float64, float64) (float64, error){Hyp2F1[float64], Hyp2F1Regularized[float64]} {
		cases := []struct {
			err  error
			name string
		}{}
		add := func(_ float64, err error, name string) {
			cases = append(cases, struct {
				err  error
				name string
			}{err, name})
		}
		_, err := f(math.NaN(), 1, 2, 0.5)
		add(0, err, "a")
		_, err = f(1, math.Inf(1), 2, 0.5)
		add(0, err, "b")
		_, err = f(1, 1, -2+1e-10, 0.5)
		add(0, err, "c")
		_, err = f(1, 1, 0, 0.5)
		add(0, err, "c")
		_, err = f(1, 1, 2, math.Inf(-1))
		add(0, err, "x")
		for _, c := range cases {
			var in *InvalidInputError
			if !errors.As(c.err, &in) || in.Name != c.name {
				t.Fatalf("want invalid %s, got %v", c.name, c.err)
			}
		}
	}
}
