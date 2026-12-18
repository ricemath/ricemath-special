package special

import (
	"math"
	"testing"
)

func TestStruveReplay(t *testing.T) { testStruve[float64](t); testStruve[float32](t) }

func testStruve[T Float](t *testing.T) {
	t.Helper()
	funcs := map[string]func(T) (T, error){
		"struve_h0": StruveH0[T], "struve_h1": StruveH1[T],
		"struve_l0": StruveL0[T], "struve_l1": StruveL1[T],
	}
	file := "tests/data/struve/struve" + choose(is32[T](), "_f32", "") + ".tsv"
	table, err := repoTable(t, file)
	require(t, err == nil, err)
	require(t, len(table.Rows) == 152, "row count", len(table.Rows))
	errorRows := 0
	for _, row := range table.Rows {
		col := func(key string) string { return row[table.Col(key)] }
		x := T(num(col("a1")))
		y, ferr := funcs[col("function")](x)
		if want := col("error"); want != "-" {
			errorRows++
			require(t, expectedError(want, ferr), row, ferr)
			continue
		}
		require(t, ferr == nil, row, ferr)
		bound := num(col("k")) * eps[T]() * num(col("scale"))
		require(t, math.Abs(float64(y)-num(col("o"))) <= bound, row, y)
	}
	require(t, errorRows == choose(is32[T](), 24, 12), "error rows", errorRows)
	for name, f := range funcs {
		_, ierr := f(T(math.Inf(1)))
		require(t, expectedError("InvalidInput:x", ierr), name)
	}
	_, err = StruveL0(T(1000))
	require(t, expectedError("NoValue", err), err)
	a, errA := StruveH0(T(2.5))
	b, errB := StruveH0(T(-2.5))
	require(t, errA == nil && errB == nil, errA, errB)
	require(t, a == -b, "h0 odd")
	c, errC := StruveH1(T(2.5))
	d, errD := StruveH1(T(-2.5))
	require(t, errC == nil && errD == nil, errC, errD)
	require(t, c == d, "h1 even")
}
