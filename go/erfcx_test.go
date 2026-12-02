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
	assertReplay(t, "erfcx", Erfcx[T], choose(is32[T](), 68, 72), choose(is32[T](), 13, 10))
	assertReplay(t, "dawson", Dawson[T], choose(is32[T](), 68, 74), 3)
	replayExtra(t, "erfi_normal", 69, map[string]func(T) (T, error){"erfi": Erfi[T], "ln_erfc": LnErfc[T], "normal_cdf": NormalCdf[T], "ln_normal_cdf": LnNormalCdf[T]})
	each(t, []T{1e-10, .5, 3, 7, 1e4}, func(x T) { require(t, evaluated(t, Dawson[T], -x) == -evaluated(t, Dawson[T], x), x) })
	x := T(1e4)
	require(t, abs(x*evaluated(t, Erfcx[T], x)*fromF64[T](math.SqrtPi)-1) < choose(is32[T](), T(4)*epsilon[T](), T(1e-8)), "erfcx tail")
	require(t, abs(2*x*evaluated(t, Dawson[T], x)-1) < 1e-7, "dawson tail")
	require(t, evaluated(t, Erfcx[T], 0) == 1 && evaluated(t, Dawson[T], 0) == 0, "zeros")
	_, err := Erfcx(T(-30))
	var overflow *NoValueError
	require(t, errors.As(err, &overflow), err)
	for _, f := range []func(T) (T, error){Erfcx[T], Dawson[T]} {
		for _, v := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, err = f(T(v))
			var input *InvalidInputError
			require(t, errors.As(err, &input) && input.Name == "x" && input.Reason == rFinite, err)
		}
	}
	testScaledProperties[T](t)
}

func testScaledProperties[T Float](t *testing.T) {
	t.Helper()
	require(t, series(T(0)) == 0, "series zero")
	each(t, []T{.25, .5, 1}, func(x T) { require(t, series(-x) == -series(x), "series odd") })
	require(t, abs(evaluated(t, cfx[T], 40)-fromF64[T](1/math.SqrtPi)/40) < 1e-4, "cfx leading term")
	each(t, []T{0, .1, .5, 1.5, 6, 8}, func(x T) {
		require(t, evaluated(t, Erfi[T], -x) == -evaluated(t, Erfi[T], x), "erfi odd")
		near(t, evaluated(t, NormalCdf[T], x)+evaluated(t, NormalCdf[T], -x), T(1), 8)
	})
	each(t, []T{-40, -1.5, -.3, 0, .49, .5, 1.5, 6, 26}, func(x T) {
		tail := evaluated(t, Erfc[T], x)
		if float64(tail) >= 1e-300 {
			near(t, evaluated(t, LnErfc[T], x), ln(tail), 8)
		}
	})
	z := T(.1)
	term, sum := z, z
	for n := 1; n < 12; n++ {
		term = T(term*z) * z / T(n)
		sum += term / T(2*n+1)
	}
	near(t, evaluated(t, Erfi[T], z), fromF64[T](2/math.SqrtPi)*sum, 8)
	near(t, evaluated(t, LnNormalCdf[T], 0), -ln(T(2)), 8)
	evaluated(t, Erfi[T], fromF64[T](choose(is32[T](), 9.5, 26.7)))
}

func TestDawsonDerivative(t *testing.T) {
	for _, x := range []float64{.5, 2, 6} {
		h := 1e-6
		d := (evaluated(t, Dawson[float64], x+h) - evaluated(t, Dawson[float64], x-h)) / (2 * h)
		require(t, math.Abs(d-(1-2*x*evaluated(t, Dawson[float64], x))) < 1e-8, x, d)
	}
}

func near[T Float](t *testing.T, a, b T, k float64) {
	t.Helper()
	require(t, abs(a-b) <= T(k)*epsilon[T]()*fmax(abs(b), 1), a, b)
}

func replayExtra[T Float](t *testing.T, name string, rows int, functions map[string]func(T) (T, error)) {
	t.Helper()
	file := "../tests/data/" + name + choose(is32[T](), "_f32", "") + ".tsv"
	table, err := fixture.Read(file)
	require(t, err == nil, err)
	r := report{}
	for _, row := range table.Rows {
		col := func(key string) string { return row[table.Col(key)] }
		f, ok := functions[col("function")]
		require(t, ok, col("function"))
		r.rows++
		y, err := f(T(num(col("a1"))))
		if col("error") != "-" {
			r.errorRows++
			require(t, expectedError(col("error"), err), row, err)
			continue
		}
		require(t, err == nil, row, err)
		unit := eps[T]() * num(col("scale"))
		kx := num(col("k"))
		if table.Col("kx") >= 0 {
			kx = num(col("kx"))
		}
		require(t, math.Abs(float64(y)-num(col("o"))) <= num(col("k"))*unit, "O", row, y)
		require(t, math.Abs(float64(y)-num(col("x"))) <= kx*unit, "X", row, y)
		r.xRows++
	}
	t.Logf("%s: %+v", file, r)
	require(t, r.rows == rows, r)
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
