package special

import (
	"bufio"
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

// Given the shared oracle rows, replay both float types through routes O, X and P.
func TestBetaIncReplay(t *testing.T) {
	betaIncReplay[float64](t, 1112)
	betaIncReplay[float32](t, 756)
	betaDataReplay[float64](t, "beta_inc_c.tsv", 46)
	betaDataReplay[float32](t, "beta_inc_c_f32.tsv", 44)
	betaDataReplay[float64](t, "beta_distributions.tsv", 32)
	betaDataReplay[float32](t, "beta_distributions_f32.tsv", 32)
}

func betaIncReplay[T Float](t *testing.T, rows int) {
	t.Helper()
	r := replay3(t, "beta_inc", BetaInc[T])
	t.Logf("beta_inc float32=%t: %+v", is32[T](), r)
	require(t, r.rows == rows && r.errorRows == 15, r)
}

func betaDataFunction[T Float](name string, a, b, c T) (T, error) {
	switch name {
	case "beta_inc_c":
		return BetaIncC(a, b, c)
	case "student_t_cdf":
		return StudentTCdf(a, b)
	case "f_cdf":
		return FCdf(a, b, c)
	case "f_sf":
		return FSf(a, b, c)
	case "binomial_cdf":
		return BinomialCdf(a, b, c)
	default:
		panic("unknown beta fixture function: " + name)
	}
}

func betaDataReplay[T Float](t *testing.T, file string, rows int) {
	t.Helper()
	f, err := os.DirFS("../tests/data").Open(file)
	require(t, err == nil, err)
	defer func() { require(t, f.Close() == nil, "close fixture") }()
	r := report{}
	scanner := bufio.NewScanner(f)
	for scanner.Scan() {
		if strings.HasPrefix(scanner.Text(), "#") {
			continue
		}
		fields := strings.Fields(scanner.Text())
		require(t, len(fields) == 9, fields)
		y, err := betaDataFunction(fields[0], T(num(fields[1])), T(num(fields[2])), T(num(fields[3])))
		r.rows++
		if fields[8] != "-" {
			r.errorRows++
			require(t, expectedError(strings.Replace(fields[8], "InvalidInput_", "InvalidInput:", 1), err), fields, err)
			continue
		}
		require(t, err == nil, fields, err)
		o, scale, k, x := num(fields[4]), num(fields[5]), num(fields[6]), num(fields[7])
		bound := k * eps[T]() * scale
		require(t, isFinite(y) && scale >= 0 && k >= 16, fields, y)
		require(t, math.Abs(float64(y)-o) <= bound, fields, y)
		require(t, math.Abs(x-o) <= 1e-6*scale, "route X", fields)
		require(t, math.Abs(float64(y)-x) <= bound+1e-6*scale, "route X", fields, y)
		r.xRows++
	}
	require(t, scanner.Err() == nil, scanner.Err())
	require(t, r.rows == rows, file, r)
	t.Logf("%s: %+v", file, r)
}

// Given shapes and coordinates, symmetry, uniform and power laws hold.
func TestBetaIncProperties(t *testing.T) {
	betaProperties[float64](t)
	betaProperties[float32](t)
	for _, a := range []float64{0.5, 2, 30} {
		for _, b := range []float64{0.5, 2, 30} {
			for _, x := range []float64{0.25, 0.5, 0.75} {
				p, err := BetaInc(a, b, x)
				require(t, err == nil, err)
				q, err := BetaInc(b, a, 1-x)
				require(t, err == nil && close(p+q, 1, 64), a, b, x, p, q, err)
			}
		}
	}
	for _, x := range []float64{0, 0.1, 0.25, 0.5, 0.75, 0.9, 1} {
		y, err := BetaInc(1, 1, x)
		require(t, err == nil && close(y, x, 16), x, y, err)
	}
	for _, a := range []float64{0.5, 3} {
		for _, x := range []float64{0.1, 0.9} {
			y, err := BetaInc(a, 1, x)
			require(t, err == nil && close(y, math.Pow(x, a), 64), a, x, y, err)
		}
	}
}

func betaProperties[T Float](t *testing.T) {
	t.Helper()
	for _, a := range []T{1e-10, 0.5, 2, 30, 1e4} {
		y, err := BetaInc(a, a, T(0.5))
		require(t, err == nil && y == 0.5, a, y, err)
		for _, b := range []T{1e-10, 0.5, 2, 30, 1e4} {
			for _, x := range []T{0, T(math.Copysign(0, -1)), 1} {
				y, err := BetaInc(a, b, x)
				require(t, err == nil && y == x, a, b, x, y, err)
			}
		}
	}
	for _, ab := range [][2]T{{0.5, 0.5}, {2, 3}, {10, 0.001}, {0.001, 5}, {50, 50}, {200, 10}} {
		a, b := ab[0], ab[1]
		for _, x := range []T{0.5, 0.25} {
			q, err := BetaIncC(a, b, x)
			require(t, err == nil, err)
			swapped, err := BetaInc(b, a, 1-x)
			require(t, err == nil && close(q, swapped, 64), a, b, x, q, swapped, err)
			p, err := BetaInc(a, b, x)
			require(t, err == nil, err)
			if p >= 0.25 && q >= 0.25 {
				require(t, close(p+q, 1, 4), p, q)
			}
		}
		q, err := BetaIncC(a, b, T(0))
		require(t, err == nil && q == 1, q, err)
		q, err = BetaIncC(a, b, T(1))
		require(t, err == nil && q == 0, q, err)
	}
	x := T(0.9)
	tail := 1 - x
	q, err := BetaIncC(T(1), T(3), x)
	require(t, err == nil && close(q, tail*tail*tail, 64), q, tail, err)
}

// Given invalid arguments, report the first invalid input before endpoint shortcuts.
func TestBetaIncInputCheckPrecedence(t *testing.T) {
	betaInputChecks(t, BetaInc[float64], "x")
	betaInputChecks(t, BetaIncC[float64], "x")
}

func betaInputChecks(t *testing.T, f func(float64, float64, float64) (float64, error), last string) {
	t.Helper()
	check := func(a, b, c float64, name string) {
		t.Helper()
		_, err := f(a, b, c)
		var input *InvalidInputError
		require(t, errors.As(err, &input) && input.Name == name, a, b, c, err, name)
	}
	for _, bad := range []float64{0, math.Copysign(0, -1), -1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		check(bad, 1, 0.5, "a")
		check(1, bad, 0.5, "b")
		check(bad, bad, math.NaN(), "a")
		check(1, bad, math.NaN(), "b")
		check(bad, 1, 0, "a")
		check(1, bad, 1, "b")
	}
	for _, bad := range []float64{-0.1, 1.1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		check(1, 1, bad, last)
	}
}

// Given distribution parameters, independent formulas and complementary tails agree.
func TestStudentTCdfFCdfFSfBinomialCdfProperties(t *testing.T) {
	betaDistributionProperties[float64](t)
	betaDistributionProperties[float32](t)
}

func betaDistributionProperties[T Float](t *testing.T) {
	t.Helper()
	bound := 64 * eps[T]()
	y, err := BinomialCdf(T(0), T(0), T(0))
	require(t, err == nil && y == 1, y, err)
	for _, v := range []float64{-100, -2, -1e-10, 0, 0.5, 2, 100} {
		x := T(v)
		y, err := StudentTCdf(T(1), x)
		require(t, err == nil && math.Abs(float64(y)-(0.5+math.Atan(float64(x))/math.Pi)) <= bound, x, y, err)
		y, err = StudentTCdf(T(2), x)
		expected := T(0.5) + x/T(2*sqrt(2+T(x*x)))
		require(t, err == nil && float64(abs(y-expected)) <= bound, x, y, expected, err)
		for _, df := range []T{0.5, 10} {
			p, err := StudentTCdf(df, x)
			require(t, err == nil, err)
			q, err := StudentTCdf(df, -x)
			require(t, err == nil && float64(abs(p+q-1)) <= bound, p, q, err)
		}
	}
	maxValue := T(math.MaxFloat32)
	if !is32[T]() {
		maxValue = fromF64[T](math.MaxFloat64)
	}
	for _, x := range []T{0, 0.5, 1, 1e6, maxValue} {
		p, err := FCdf(T(10), T(3), x)
		require(t, err == nil, err)
		q, err := FSf(T(10), T(3), x)
		require(t, err == nil && float64(abs(p+q-1)) <= bound, x, p, q, err)
	}
	for _, n := range []T{1, 10, 1000} {
		for _, p := range []T{0, 1e-12, 0.5, 0.99, 1} {
			y, err := BinomialCdf(n-1, n, p)
			require(t, err == nil && float64(abs(y-(1-powf(p, n)))) <= bound, n, p, y, err)
		}
	}
	for _, sign := range []T{-1, 1} {
		y, err := StudentTCdf(T(1), sign*maxValue)
		require(t, err == nil && y == (sign+1)/2, y, err)
	}
}
