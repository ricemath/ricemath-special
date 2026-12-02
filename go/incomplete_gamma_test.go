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
	for _, tc := range []struct {
		n uint32
		x float64
	}{{0, 0}, {1, 0}, {0, math.SmallestNonzeroFloat64}} {
		_, err = ExpintEn(tc.n, tc.x)
		require(t, errors.Is(err, ErrNoValue), tc, err)
	}
	_, err = ExpintE1(float32(0))
	require(t, errors.Is(err, ErrNoValue), err)
}

func TestGammaPAndGammaQInputBoundaries(t *testing.T) {
	gammaBoundaries[float64](t)
	gammaBoundaries[float32](t)
}

func gammaBoundaries[T Float](t *testing.T) {
	t.Helper()
	for _, f := range []func(T, T) (T, error){GammaP[T], GammaQ[T]} {
		for _, a := range []T{0, T(math.Copysign(0, -1)), -1, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
			_, err := f(a, T(math.NaN()))
			require(t, expectedError("InvalidInput:a", err), a, err)
		}
		for _, x := range []T{-1, T(math.Copysign(0, -1)), -minPositive[T]() * epsilon[T](), T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
			_, err := f(1, x)
			require(t, expectedError("InvalidInput:x", err), x, err)
		}
	}
	for _, a := range []T{1e-10, 0.5, 1, 2.5, 30, 1e6} {
		p, e := GammaP(a, 0)
		q, f := GammaQ(a, 0)
		require(t, e == nil && f == nil && p == 0 && q == 1, a, p, q, e, f)
	}
}
