package special

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-special-rust/go/internal/fixture"
)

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
