package special

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-special-rust/go/internal/fixture"
)

func TestGammaRatioReplay(t *testing.T) {
	ratioReplay[float64](t)
	ratioReplay[float32](t)
}

func ratioReplay[T Float](t *testing.T) {
	t.Helper()
	for i, row := range []struct {
		name string
		f    func(T, T) (T, error)
	}{{"gamma_ratio", GammaRatio[T]}, {"pochhammer", Pochhammer[T]}} {
		r := replay2(t, row.name, row.f)
		t.Logf("%s f32=%v: %+v", row.name, is32[T](), r)
		counts := choose(is32[T](), [2][2]int{{176, 72}, {142, 56}}, [2][2]int{{247, 70}, {166, 43}})
		require(t, r.rows == counts[i][0] && r.errorRows == counts[i][1], r)
	}
}

func TestBinomialOracleRows(t *testing.T) {
	binomialReplay[float64](t)
	binomialReplay[float32](t)
}

func binomialReplay[T Float](t *testing.T) {
	t.Helper()
	file := choose(is32[T](), "binomial_f32.tsv", "binomial.tsv")
	table, err := fixture.Read("../tests/data/" + file)
	require(t, err == nil, err)
	r := report{}
	for _, row := range table.Rows {
		col := func(key string) string { return row[table.Col(key)] }
		f := map[string]func(T, T) (T, error){"binomial": Binomial[T], "ln_binomial": LnBinomial[T], "ln_pochhammer": LnPochhammer[T]}[col("function")]
		y, e := f(T(num(col("a1"))), T(num(col("a2"))))
		r.rows++
		if want := col("error"); want != "-" {
			r.errorRows++
			require(t, expectedError(want, e), row, e)
			continue
		}
		require(t, e == nil, row, e)
		o, x, scale := num(col("o")), num(col("x")), num(col("scale"))
		bound := num(col("k")) * eps[T]() * scale
		require(t, math.Abs(float64(y)-o) <= bound && math.Abs(float64(y)-x) <= math.Max(bound, 1e-6*scale), row, y)
		r.xRows++
	}
	t.Logf("%s: %+v", file, r)
	require(t, r.rows == 100, r)
}

func TestGammaRatioPochhammerIdentities(t *testing.T) {
	for _, x := range []float64{.5, 3, 1e3} {
		for _, n := range []float64{0, math.Copysign(0, -1)} {
			require(t, evaluated2(t, Pochhammer[float64], x, n) == 1, x, n)
		}
		require(t, close(evaluated2(t, Pochhammer[float64], x, 1), x, 16), x)
	}
	for _, x := range []float64{.25, 4.5, 50} {
		for _, n := range []float64{.5, 3, 20} {
			require(t, close(evaluated2(t, Pochhammer[float64], x, n+1), evaluated2(t, Pochhammer[float64], x, n)*(x+n), 128), x, n)
		}
	}
	for _, a := range []float64{.5, 7, 150, 1e4} {
		require(t, close(evaluated2(t, GammaRatio[float64], a, a), 1, 16) && close(evaluated2(t, GammaRatio[float64], a+1, a), a, 64), a)
	}
	require(t, close(evaluated2(t, Pochhammer[float64], 3, 4), 360, 16), "three four")
}

func TestBinomialRouteP(t *testing.T) {
	binomialIdentities[float64](t)
	binomialIdentities[float32](t)
}

func binomialIdentities[T Float](t *testing.T) {
	t.Helper()
	near := func(a, b T, units float64) { require(t, abs(a-b) <= T(units)*epsilon[T]()*fmax(abs(a), 1), a, b) }
	for _, v := range []float64{.5, 3, 10, 52.5, 1e3, 1e6} {
		n := T(v)
		for _, k := range []T{0, .25, n / 2} {
			if a, err := Binomial(n, k); err == nil {
				near(a, evaluated2(t, Binomial[T], n, n-k), 16)
				near(a, exp(evaluated2(t, LnBinomial[T], n, k)), 128)
			}
		}
		require(t, evaluated2(t, LnBinomial[T], n, 0) == 0 && evaluated2(t, Binomial[T], n, n) == 1, n)
	}
	for _, x := range []T{.001, .5, 7, 10000} {
		for _, n := range []T{0, .5, 10, 1e3, 1e8} {
			if p, err := Pochhammer(x, n); err == nil {
				near(evaluated2(t, LnPochhammer[T], x, n), ln(p), 128)
			}
		}
	}
}

func TestBinomialPascalAndInputEdges(t *testing.T) {
	for n := 2.0; n <= 30; n++ {
		for k := 1.0; k < n; k++ {
			require(t, evaluated2(t, Binomial[float64], n, k) == evaluated2(t, Binomial[float64], n-1, k-1)+evaluated2(t, Binomial[float64], n-1, k), n, k)
		}
	}
	require(t, evaluated2(t, Binomial[float64], -.5, 0) == 1 && evaluated2(t, Binomial[float64], -.5, -.25) > 0, "negative real")
	for _, p := range [][2]float64{{math.SmallestNonzeroFloat64, 1}, {1e300, 1e-10}} {
		y := evaluated2(t, LnPochhammer[float64], p[0], p[1])
		want := p[1] * math.Log(p[0])
		require(t, math.Abs(y-want) <= 32*eps[float64]()*math.Abs(want), p, y)
	}
	require(t, evaluated2(t, LnPochhammer[float32], math.SmallestNonzeroFloat32, float32(math.Copysign(0, -1))) == 0, "zero")
	evaluated2(t, LnPochhammer[float32], math.SmallestNonzeroFloat32, 1)
	for _, f := range []func(float64, float64) (float64, error){Binomial[float64], LnBinomial[float64]} {
		_, err := f(math.NaN(), math.NaN())
		assertInput(t, err, "n", rFinite)
		_, err = f(1, math.Inf(1))
		assertInput(t, err, "k", rFinite)
		for _, p := range [][2]float64{{-1, 0}, {0, -1}, {1, 2}} {
			_, err = f(p[0], p[1])
			assertInput(t, err, "k", "requires n > -1, k > -1 and n - k > -1")
		}
	}
}

func TestPochhammerInvalidArguments(t *testing.T) {
	for _, f := range []func(float64, float64) (float64, error){Pochhammer[float64], LnPochhammer[float64]} {
		for _, bad := range []float64{0, math.Copysign(0, -1), -3.5, math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, err := f(bad, math.NaN())
			assertInput(t, err, "x", rPositive)
		}
		for _, bad := range []float64{-1, -1e-10, math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, err := f(2, bad)
			assertInput(t, err, "n", rNonneg)
		}
	}
}
