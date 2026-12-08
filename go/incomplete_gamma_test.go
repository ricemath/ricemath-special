package special

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-special-rust/go/internal/fixture"
)

// Given oracle rows, when both types are replayed, then O, X, P and error checks pass.
func TestGammaPAndGammaQReplay(t *testing.T) {
	gammaReplay[float64](t, false)
	gammaReplay[float32](t, false)
}

func gammaReplay[T Float](t *testing.T, inverse bool) {
	t.Helper()
	for i, f := range []func(T, T) (T, error){GammaP[T], GammaQ[T], GammaPInv[T], GammaQInv[T]} {
		if (i >= 2) != inverse {
			continue
		}
		r := replay2(t, []string{"gamma_p", "gamma_q", "gamma_p_inv", "gamma_q_inv"}[i], f)
		counts := choose(is32[T](), [4]int{216, 215, 101, 102}, [4]int{256, 261, 137, 143})
		t.Logf("gamma function=%d float32=%t: %+v", i, is32[T](), r)
		require(t, r.rows == counts[i] && r.errorRows == choose(inverse, 23, 10), r)
	}
}

func TestExpintEnAndExpintE1OracleRows(t *testing.T) {
	expintReplay[float64](t, "expint.tsv", 42)
	expintReplay[float32](t, "expint_f32.tsv", 36)
}

func expintReplay[T Float](t *testing.T, file string, count int) {
	t.Helper()
	table, err := fixture.Read("../tests/data/" + file)
	require(t, err == nil, err)
	r := report{}
	for _, row := range table.Rows {
		col := func(key string) string { return row[table.Col(key)] }
		var y T
		if col("function") == "expint_en" {
			y, err = ExpintEn(uint32(num(col("a1"))), T(num(col("a2"))))
		} else {
			y, err = ExpintE1(T(num(col("a1"))))
		}
		r.rows++
		if col("error") != "-" {
			r.errorRows++
			require(t, expectedError(col("error"), err), row, err)
			continue
		}
		require(t, err == nil, row, err)
		o, x := num(col("o")), num(col("x"))
		bound := num(col("k")) * eps[T]() * num(col("scale"))
		require(t, math.Abs(float64(y)-o) <= bound, row, y)
		require(t, math.Abs(float64(y)-x) <= bound+math.Abs(x-o), row, y)
		r.xRows++
	}
	t.Logf("%s: %+v", file, r)
	require(t, r.rows == count, r)
}

// Given invalid orders and coordinates, when evaluated, then errors.As identifies the first input.
func TestExpintEnInputEdges(t *testing.T) {
	for _, x := range []float64{-1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		for _, n := range []uint32{1, 1001} {
			_, err := ExpintEn(n, x)
			require(t, expectedError(choose(n == 1, "InvalidInput:x", "InvalidInput:n"), err), n, x, err)
		}
	}
	_, err := ExpintEn(1000, 0.5)
	require(t, err == nil, err)
	_, err = ExpintEn(1000, float32(2))
	require(t, err == nil, err)
	for _, tc := range [][2]float64{{0, 0}, {1, 0}, {0, math.SmallestNonzeroFloat64}} {
		_, err = ExpintEn(uint32(tc[0]), tc[1])
		require(t, errors.Is(err, ErrNoValue), tc, err)
	}
	_, err = ExpintE1(float32(0))
	require(t, errors.Is(err, ErrNoValue), err)
}

// Given E_n at adjacent orders, when evaluated, then the recurrence and E1 alias hold.
func TestExpintEnRouteP(t *testing.T) {
	expintIdentities[float64](t)
	expintIdentities[float32](t)
}

func expintIdentities[T Float](t *testing.T) {
	t.Helper()
	for _, v := range []float64{1e-6, 0.5, 1, 1.5, 2, 10, 100} {
		x := T(v)
		y, err := ExpintE1(x)
		require(t, err == nil, err)
		z, err := ExpintEn(1, x)
		require(t, err == nil && math.Float64bits(float64(y)) == math.Float64bits(float64(z)), x, y, z, err)
	}
	for _, x := range []T{0.5, 2} {
		for _, n := range []uint32{1, 2, 5} {
			left, err := ExpintEn(n+1, x)
			require(t, err == nil, err)
			y, err := ExpintEn(n, x)
			require(t, err == nil, err)
			right := (exp(-x) - T(x*y)) / T(n)
			require(t, math.Abs(float64(left-right)) <= 256*eps[T]()*math.Abs(float64(left)), n, x, left, right)
		}
	}
}

// Given regularized tails, when combined or compared to elementary cases, then identities hold.
func TestGammaPAndGammaQIdentities(t *testing.T) {
	for _, a := range []float64{1e-3, 0.5, 2.5, 30} {
		for _, x := range []float64{0.1, 1, 3, 50} {
			p, err := GammaP(a, x)
			require(t, err == nil, err)
			q, err := GammaQ(a, x)
			require(t, err == nil && closeTo(p+q, 1, 32), a, x, p, q, err)
		}
	}
	for _, x := range []float64{1e-5, 0.5, 4} {
		p, err := GammaP(1, x)
		require(t, err == nil && closeTo(p, -math.Expm1(-x), 64), x, p, err)
	}
	for _, x := range []float64{0.01, 0.7, 2} {
		p, err := GammaP(0.5, x)
		require(t, err == nil && closeTo(p, math.Erf(math.Sqrt(x)), 64), x, p, err)
	}
}

// Given invalid shape or coordinate, when evaluated, then signature-order checks name the input.
func TestGammaPAndGammaQInputChecks(t *testing.T) {
	gammaInputChecks[float64](t)
	gammaInputChecks[float32](t)
}

func gammaInputChecks[T Float](t *testing.T) {
	t.Helper()
	negZero, nan := T(math.Copysign(0, -1)), T(math.NaN())
	for i, f := range []func(T, T) (T, error){GammaP[T], GammaQ[T]} {
		for _, a := range []T{0, negZero, -1, nan, T(math.Inf(1)), T(math.Inf(-1))} {
			_, err := f(a, nan)
			require(t, expectedError("InvalidInput:a", err), a, err)
		}
		for _, x := range []T{-1, negZero, -T(minPositive[T]() * epsilon[T]()), nan, T(math.Inf(1)), T(math.Inf(-1))} {
			_, err := f(1, x)
			require(t, expectedError("InvalidInput:x", err), x, err)
		}
		for _, a := range []T{1e-10, 0.5, 1, 2.5, 30, 1e6} {
			y, err := f(a, 0)
			require(t, err == nil && y == T(i), a, y, err)
		}
	}
}
