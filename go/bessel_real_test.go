package special

import (
	"bufio"
	"errors"
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// besselTable reads a tab table of tests/data (in place): rows of name and numeric columns ("-" = none).
func besselTable(t *testing.T, path string) [][]string {
	f, err := os.Open(repoPath(t, path)) //nolint:gosec // Paths come only from fixed lists in the tests.
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = f.Close() }()
	var rows [][]string
	sc := bufio.NewScanner(f)
	for sc.Scan() {
		l := sc.Text()
		if l == "" || strings.HasPrefix(l, "#") || strings.HasPrefix(l, "function\t") {
			continue
		}
		rows = append(rows, strings.Split(l, "\t"))
	}
	return rows
}

func besselNum(s string) (float64, bool) {
	v, err := strconv.ParseFloat(s, 64)
	return v, err == nil
}

func TestBesselRealIKReference(t *testing.T) {
	rows := besselTable(t, "tests/data/bessel_real/ik.tsv")
	if len(rows) < 1000 {
		t.Fatalf("rows %d", len(rows))
	}
	bad := 0
	for _, r := range rows {
		nu, _ := besselNum(r[1])
		x, _ := besselNum(r[2])
		b := 5e-15
		if a := math.Abs(nu); a >= 1 && x >= 0.5*a && x <= 2*a {
			b = 1e-13
		}
		fs := []func(float64, float64) (float64, error){BesselINu[float64], BesselKNu[float64], BesselINuScaled[float64], BesselKNuScaled[float64]}
		for k, f := range fs {
			o, ok := besselNum(r[3+k])
			if !ok {
				continue
			}
			y, err := f(nu, x)
			if err != nil || math.Abs((y-o)/o) > b {
				bad++
				if bad < 10 {
					t.Errorf("col %d nu %g x %g: %g vs %g (%v)", k, nu, x, y, o, err)
				}
			}
		}
		if p, err := BesselIKNu(nu, x); err == nil {
			i, _ := BesselINu(nu, x)
			k, _ := BesselKNu(nu, x)
			if p.I != i || p.K != k {
				t.Errorf("pair differs at nu %g x %g", nu, x)
			}
		}
	}
	if bad > 0 {
		t.Fatalf("%d values outside the bound", bad)
	}
}

func TestBesselRealJYReference(t *testing.T) {
	rows := besselTable(t, "tests/data/bessel_real/jy.tsv")
	okCount, bad := 0, 0
	for _, r := range rows {
		nu, _ := besselNum(r[1])
		x, _ := besselNum(r[2])
		d := math.Abs(nu - math.Round(nu))
		b := 2.2e-15
		if d < 1e-12 {
			b = 1e-14
		} else if a := math.Abs(nu); a >= 1 && x >= 0.5*a && x <= 2*a {
			b = 1e-13
		}
		listed := d < 1e-12 || (d >= 0.25 && x <= 1.5*math.Sqrt(math.Abs(nu)+1))
		fs := []func(float64, float64) (float64, error){BesselJNu[float64], BesselYNu[float64]}
		pair, perr := BesselJYNu(nu, x)
		for k, f := range fs {
			o, ok := besselNum(r[3+k])
			if !ok {
				continue
			}
			y, err := f(nu, x)
			switch {
			case err == nil:
				okCount++
				if !(math.Abs((y-o)/o) <= b || math.Abs(y-o) <= 1e-15) {
					bad++
					t.Errorf("col %d nu %g x %g: %g vs %g", k, nu, x, y, o)
				}
				if perr == nil {
					if py := []float64{pair.J, pair.Y}[k]; py != y {
						t.Errorf("pair differs at nu %g x %g", nu, x)
					}
				}
			case errors.Is(err, ErrNoValue) && strings.Contains(err.Error(), "not supported") && !listed:
			default:
				bad++
				t.Errorf("col %d nu %g x %g: %v", k, nu, x, err)
			}
		}
	}
	if okCount < 800 || bad > 0 {
		t.Fatalf("ok %d bad %d", okCount, bad)
	}
}

func TestBesselRealSpotAndInvalid(t *testing.T) {
	y, err := BesselINu(0.5, 1.0)
	if err != nil || math.Abs(y-0.93767488824548765) > 1e-14 {
		t.Fatalf("I %v %v", y, err)
	}
	j, err := BesselJNu(0.5, 1.0)
	if err != nil || math.Abs(j-0.6713967071418031) > 1e-15 {
		t.Fatalf("J %v %v", j, err)
	}
	if k, err := BesselKNu(1.5, 0.0); err != nil || !math.IsInf(k, 1) {
		t.Fatalf("K at 0 %v %v", k, err)
	}
	if _, err := BesselINu(201.0, 1.0); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("want invalid input, got %v", err)
	}
	if _, err := BesselKNu(1.0, math.NaN()); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("want invalid input, got %v", err)
	}
	if _, err := BesselYNu(0.5, 1e4); !errors.Is(err, ErrNoValue) {
		t.Fatalf("want not supported, got %v", err)
	}
}

func TestBesselZerosReference(t *testing.T) {
	rows := besselTable(t, "tests/data/bessel_zeros/zeros.tsv")
	if len(rows) < 1000 {
		t.Fatalf("rows %d", len(rows))
	}
	fs := map[string]func(uint32, uint32) (float64, error){
		"bessel_j_zero": BesselJZero[float64], "bessel_j_zeros": BesselJZero[float64], "bessel_y_zero": BesselYZero[float64], "bessel_j_prime_zero": BesselJPrimeZero[float64],
	}
	for _, r := range rows {
		n, _ := strconv.ParseUint(r[1], 10, 32)
		k, _ := strconv.ParseUint(r[2], 10, 32)
		want, _ := besselNum(r[3])
		got, err := fs[r[0]](uint32(n), uint32(k))
		ulp := math.Nextafter(want, math.Inf(1)) - want
		if err != nil || math.Abs(got-want) > 4*ulp {
			t.Fatalf("%s(%d,%d): %g vs %g (%v)", r[0], n, k, got, want, err)
		}
	}
}

func TestBesselZerosFillAndInvalid(t *testing.T) {
	out := make([]float64, 5)
	if err := BesselJZeros(2, out); err != nil {
		t.Fatal(err)
	}
	for i := range out {
		one, _ := BesselJZero[float64](2, uint32(i+1))
		if out[i] != one {
			t.Errorf("fill %d: %g vs %g", i, out[i], one)
		}
	}
	if _, err := BesselJZero[float64](101, 1); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("n=101: %v", err)
	}
	if _, err := BesselYZero[float64](0, 0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("k=0: %v", err)
	}
	if err := BesselJZeros(0, make([]float64, 1001)); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("len 1001: %v", err)
	}
	if z, _ := BesselJPrimeZero[float64](0, 1); math.Abs(z-3.8317059702075123) > 1e-14 {
		t.Errorf("j'0,1 = %g", z)
	}
}

func ExampleBesselJZero() {
	z, _ := BesselJZero[float64](0, 1)
	fmt.Printf("%.15f\n", z)
	// Output: 2.404825557695773
}

func ExampleBesselJNu() {
	y, _ := BesselJNu(0.5, 1.0)
	fmt.Printf("%.12f\n", y)
	// Output: 0.671396707142
}
