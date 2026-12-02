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
	names := []string{"gamma_p", "gamma_q"}
	functions := []func(T, T) (T, error){GammaP[T], GammaQ[T]}
	counts, errorRows := [2]int{256, 261}, 10
	if is32[T]() {
		counts = [2]int{216, 215}
	}
	if inverse {
		names = []string{"gamma_p_inv", "gamma_q_inv"}
		functions = []func(T, T) (T, error){GammaPInv[T], GammaQInv[T]}
		counts, errorRows = [2]int{137, 143}, 23
		if is32[T]() {
			counts = [2]int{101, 102}
		}
	}
	for i, name := range names {
		r := replay2(t, name, functions[i])
		t.Logf("%s float32=%t: %+v", name, is32[T](), r)
		require(t, r.rows == counts[i] && r.errorRows == errorRows, r)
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

// Given positive x, when orders are advanced, then E_(n+1) obeys its recurrence.
func TestExpintEnRouteP(t *testing.T) {
	expintIdentities[float64](t)
	expintIdentities[float32](t)
}

func expintIdentities[T Float](t *testing.T) {
	t.Helper()
	for _, x := range []T{1e-6, 0.5, 1, 1.5, 2, 10, 100} {
		e1, err := ExpintE1(x)
		en, other := ExpintEn(1, x)
		require(t, err == nil && other == nil && math.Float64bits(float64(e1)) == math.Float64bits(float64(en)), x, err, other)
	}
	for _, x := range []T{0.5, 2} {
		for _, n := range []uint32{1, 2, 5} {
			left, err := ExpintEn(n+1, x)
			en, other := ExpintEn(n, x)
			right := (exp(-x) - T(x*en)) / T(n)
			require(t, err == nil && other == nil && close(right, left, 256), n, x, left, right, err, other)
		}
	}
}

// Given invalid orders and coordinates, when evaluated, then errors.As identifies the first input.
func TestExpintEnInputEdges(t *testing.T) {
	for _, tc := range []struct {
		n    uint32
		x    float64
		name string
	}{
		{1001, math.NaN(), "n"},
		{1001, -1, "n"},
		{1, -1, "x"},
		{1, math.NaN(), "x"},
		{1, math.Inf(1), "x"},
		{1, math.Inf(-1), "x"},
	} {
		_, err := ExpintEn(tc.n, tc.x)
		var input *InvalidInputError
		require(t, errors.As(err, &input) && input.Name == tc.name, tc, err)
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
		var noValue *NoValueError
		require(t, errors.As(err, &noValue), tc, err)
	}
	_, err = ExpintE1(float32(0))
	require(t, errors.Is(err, ErrNoValue), err)
}

// Given gamma tails, when added or specialized, then complement, exponential and erf identities hold.
func TestGammaPAndGammaQIdentities(t *testing.T) {
	for _, a := range []float64{1e-3, 0.5, 2.5, 30} {
		for _, x := range []float64{0.1, 1, 3, 50} {
			p, e := GammaP(a, x)
			q, f := GammaQ(a, x)
			require(t, e == nil && f == nil && close(p+q, 1, 32), a, x, p, q, e, f)
		}
	}
	for _, x := range []float64{1e-5, 0.5, 4} {
		p, e := GammaP(1, x)
		require(t, e == nil && close(p, -math.Expm1(-x), 64), x, p, e)
	}
	for _, x := range []float64{0.01, 0.7, 2} {
		p, e := GammaP(0.5, x)
		require(t, e == nil && close(p, math.Erf(math.Sqrt(x)), 64), x, p, e)
	}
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
