package special

import (
	"io/fs"
	"math"
	"os"
	"strings"
	"testing"
)

// Given the shared oracle rows, replay both float types through routes O, X and P.
func TestBetaIncReplay(t *testing.T) {
	betaReplay[float64](t, "beta_inc", BetaInc[float64], 1112)
	betaReplay[float32](t, "beta_inc", BetaInc[float32], 756)
	betaDataReplay[float64](t, "beta_inc_c.tsv", 46)
	betaDataReplay[float32](t, "beta_inc_c_f32.tsv", 44)
	betaDataReplay[float64](t, "beta_distributions.tsv", 32)
	betaDataReplay[float32](t, "beta_distributions_f32.tsv", 32)
}

func betaReplay[T Float](t *testing.T, name string, f func(T, T, T) (T, error), rows int) {
	t.Helper()
	r := replay3(t, name, f)
	t.Logf("%s float32=%t: %+v", name, is32[T](), r)
	require(t, r.rows == rows && r.errorRows == 15, r)
}

func betaDataReplay[T Float](t *testing.T, file string, rows int) {
	t.Helper()
	functions := map[string]func(T, T, T) (T, error){
		"beta_inc_c": BetaIncC[T], "f_cdf": FCdf[T], "f_sf": FSf[T], "binomial_cdf": BinomialCdf[T],
		"student_t_cdf": func(a, b, _ T) (T, error) { return StudentTCdf(a, b) },
	}
	data, err := fs.ReadFile(os.DirFS("../tests/data"), file)
	require(t, err == nil, err)
	r := report{}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Fields(line)
		require(t, len(fields) == 9, fields)
		y, err := functions[fields[0]](T(num(fields[1])), T(num(fields[2])), T(num(fields[3])))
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
	require(t, r.rows == rows, file, r)
	t.Logf("%s: %+v", file, r)
}

// Given valid shapes, endpoints and symmetric midpoints are exact for both types.
func TestBetaIncProperties(t *testing.T) {
	betaProperties[float64](t)
	betaProperties[float32](t)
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
		require(t, expectedError("InvalidInput:"+name, err), a, b, c, err, name)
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

// Given exchanged shapes, when evaluated at complementary coordinates, tails sum to one.
func TestBetaIncSymmetry(t *testing.T) {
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
}

// Given uniform and power distributions, when evaluated, their closed forms agree.
func TestBetaIncUniformAndPowerDistribution(t *testing.T) {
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

// Given upper tails, when evaluated directly, symmetry and endpoint identities hold.
func TestBetaIncCRouteP(t *testing.T) {
	betaComplementProperties[float64](t)
	betaComplementProperties[float32](t)
}

func betaComplementProperties[T Float](t *testing.T) {
	t.Helper()
	for _, shapes := range [][2]T{{0.5, 0.5}, {2, 3}, {10, 0.001}, {0.001, 5}, {50, 50}, {200, 10}} {
		a, b := shapes[0], shapes[1]
		for _, x := range []T{0.5, 0.25} {
			q, err := BetaIncC(a, b, x)
			require(t, err == nil, err)
			y, err := BetaInc(b, a, 1-x)
			require(t, err == nil && close(q, y, 64), a, b, x, q, y, err)
			p, err := BetaInc(a, b, x)
			require(t, err == nil, err)
			if p >= 0.25 && q >= 0.25 {
				require(t, close(p+q, 1, 4), a, b, x, p, q)
			}
		}
		for _, x := range []T{0, 1} {
			q, err := BetaIncC(a, b, x)
			require(t, err == nil && q == 1-x, a, b, x, q, err)
		}
	}
	x := T(0.9)
	tail := 1 - x
	q, err := BetaIncC(T(1), T(3), x)
	require(t, err == nil && close(q, tail*tail*tail, 64), q, err)
}

// Given Student t distributions, when evaluated, closed forms and reflection agree.
func TestStudentTCdfRouteP(t *testing.T) {
	studentTProperties[float64](t)
	studentTProperties[float32](t)
}

func studentTProperties[T Float](t *testing.T) {
	t.Helper()
	bound := 64 * eps[T]()
	for _, v := range []T{-100, -2, -1e-10, 0, 0.5, 2, 100} {
		y, err := StudentTCdf(T(1), v)
		expected := 0.5 + math.Atan(float64(v))/math.Pi
		require(t, err == nil && math.Abs(float64(y)-expected) <= bound, v, y, err)
		y, err = StudentTCdf(T(2), v)
		want := T(0.5) + v/(2*sqrt(2+T(v*v)))
		require(t, err == nil && math.Abs(float64(y-want)) <= bound, v, y, err)
		for _, df := range []T{0.5, 10} {
			p, err := StudentTCdf(df, v)
			require(t, err == nil, err)
			q, err := StudentTCdf(df, -v)
			require(t, err == nil && math.Abs(float64(p+q-1)) <= bound, df, v, p, q, err)
		}
	}
	maximum := fromF64[T](math.MaxFloat64)
	if is32[T]() {
		maximum = fromF64[T](math.MaxFloat32)
	}
	for _, v := range []T{-maximum, maximum} {
		y, err := StudentTCdf(T(1), v)
		require(t, err == nil && y == choose(v < 0, T(0), T(1)), v, y, err)
	}
}

// Given F and binomial distributions, when evaluated, complementary and power identities agree.
func TestFCdfFSfBinomialCdfRouteP(t *testing.T) {
	distributionProperties[float64](t)
	distributionProperties[float32](t)
}

func distributionProperties[T Float](t *testing.T) {
	t.Helper()
	bound := 64 * eps[T]()
	y, err := BinomialCdf(T(0), T(0), T(0))
	require(t, err == nil && y == 1, y, err)
	maximum := fromF64[T](math.MaxFloat64)
	if is32[T]() {
		maximum = fromF64[T](math.MaxFloat32)
	}
	for _, x := range []T{0, 0.5, 1, 1e6, maximum} {
		p, err := FCdf(T(10), T(3), x)
		require(t, err == nil, err)
		q, err := FSf(T(10), T(3), x)
		require(t, err == nil && math.Abs(float64(p+q-1)) <= bound, x, p, q, err)
	}
	for _, n := range []T{1, 10, 1000} {
		for _, p := range []T{0, 1e-12, 0.5, 0.99, 1} {
			y, err := BinomialCdf(n-1, n, p)
			require(t, err == nil && math.Abs(float64(y-(1-powf(p, n)))) <= bound, n, p, y, err)
		}
	}
}
