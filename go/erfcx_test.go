package special

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-special-rust/go/internal/fixture"
)

// Given generated tables, when both types run, then all oracle, error and property routes pass.
func TestErfcxDawsonErfiOracle(t *testing.T) { testScaled[float64](t); testScaled[float32](t) }

func testScaled[T Float](t *testing.T) {
	t.Helper()
	dawson := bind(t, Dawson[T])
	erfcx := bind(t, Erfcx[T])
	assertReplay(t, "erfcx", Erfcx[T], choose(is32[T](), 68, 72), choose(is32[T](), 13, 10))
	assertReplay(t, "dawson", Dawson[T], choose(is32[T](), 68, 74), 3)
	replayExtra(t, "erfi_normal", 69, map[string]func(T) (T, error){"erfi": Erfi[T], "ln_erfc": LnErfc[T], "normal_cdf": NormalCdf[T], "ln_normal_cdf": LnNormalCdf[T]})
	each(t, []T{1e-10, .5, 3, 7, 1e4}, func(x T) { require(t, dawson(-x) == -dawson(x), x) })
	x := T(1e4)
	require(t, abs(x*erfcx(x)*fromF64[T](math.SqrtPi)-1) < choose(is32[T](), T(4)*epsilon[T](), T(1e-8)), "erfcx tail")
	require(t, abs(2*x*dawson(x)-1) < 1e-7, "dawson tail")
	require(t, erfcx(0) == 1 && dawson(0) == 0, "zeros")
	_, err := Erfcx(T(-30))
	var overflow *NoValueError
	require(t, errors.As(err, &overflow), err)
	for _, f := range []func(T) (T, error){Erfcx[T], Dawson[T]} {
		each(t, []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))}, func(x T) {
			_, err := f(x)
			var input *InvalidInputError
			require(t, errors.As(err, &input) && input.Name == "x" && input.Reason == rFinite, err)
		})
	}
	testScaledProperties[T](t)
}

func testScaledProperties[T Float](t *testing.T) {
	t.Helper()
	erfi := bind(t, Erfi[T])
	cdf := bind(t, NormalCdf[T])
	logCDF := bind(t, LnNormalCdf[T])
	logErfc := bind(t, LnErfc[T])
	erfc := bind(t, Erfc[T])
	tail := bind(t, cfx[T])
	require(t, series(T(0)) == 0, "series zero")
	each(t, []T{.25, .5, 1}, func(x T) { require(t, series(-x) == -series(x), "series odd") })
	require(t, abs(tail(40)-fromF64[T](1/math.SqrtPi)/40) < 1e-4, "cfx leading term")
	each(t, []T{0, .1, .5, 1.5, 6, 8}, func(x T) {
		require(t, erfi(-x) == -erfi(x), "erfi odd")
		near(t, cdf(x)+cdf(-x), T(1), 8)
	})
	each(t, []T{-40, -1.5, -.3, 0, .49, .5, 1.5, 6, 26}, func(x T) {
		tail := erfc(x)
		if float64(tail) >= 1e-300 {
			near(t, logErfc(x), ln(tail), 8)
		}
	})
	z := T(.1)
	term, sum := z, z
	for n := 1; n < 12; n++ {
		term = T(term*z) * z / T(n)
		sum += term / T(2*n+1)
	}
	near(t, erfi(z), fromF64[T](2/math.SqrtPi)*sum, 8)
	near(t, logCDF(0), -ln(T(2)), 8)
	erfi(fromF64[T](choose(is32[T](), 9.5, 26.7)))
}

func TestDawsonDerivative(t *testing.T) {
	for _, x := range []float64{.5, 2, 6} {
		h := 1e-6
		d := (evaluated(t, Dawson[float64], x+h) - evaluated(t, Dawson[float64], x-h)) / (2 * h)
		require(t, math.Abs(d-(1-2*x*evaluated(t, Dawson[float64], x))) < 1e-8, x, d)
	}
}

func near[T Float](t *testing.T, a, b T, k float64) {
	require(t, abs(a-b) <= T(k)*epsilon[T]()*fmax(abs(b), 1), a, b)
}

func replayExtra[T Float](t *testing.T, name string, rows int, functions map[string]func(T) (T, error)) {
	t.Helper()
	file := "../tests/data/" + name + choose(is32[T](), "_f32", "") + ".tsv"
	table, err := fixture.Read(file)
	require(t, err == nil, err)
	require(t, len(table.Rows) == rows, "row count", file)
	r := report{rows: rows}
	for _, row := range table.Rows {
		y, err := functions[row[0]](T(num(row[1])))
		if row[2] != "-" {
			r.errorRows++
			require(t, expectedError(row[2], err), row, err)
			continue
		}
		require(t, err == nil, row, err)
		unit, kx := eps[T]()*num(row[5]), num(row[6])
		if len(row) == 8 {
			kx = num(row[7])
		}
		require(t, math.Abs(float64(y)-num(row[3])) <= num(row[6])*unit && math.Abs(float64(y)-num(row[4])) <= kx*unit, "O/X", row, y)
		r.xRows++
	}
	t.Logf("%s: %+v", file, r)
}

func each[T Float](t *testing.T, inputs []T, property func(T)) {
	t.Helper()
	for _, x := range inputs {
		property(x)
	}
}

func assertReplay[T Float](t *testing.T, name string, f func(T) (T, error), rows, bad int) {
	t.Helper()
	r := replay1(t, name, f)
	t.Logf("%s: %+v", name, r)
	require(t, r.rows == rows && r.errorRows == bad, r)
}

func bind[T Float](t *testing.T, f func(T) (T, error)) func(T) T {
	return func(x T) T { return evaluated(t, f, x) }
}
