package special

import (
	"errors"
	"math"
	"testing"

	"ricemath.com/special/internal/fixture"
)

// Given the reference rows of every function in the table, when CallArray runs on the columns of
// one function, then each row has the bits and the error kind of the plain call.
func TestCallArrayReplaysReferenceRows(t *testing.T) {
	table, err := fixture.Read("testdata/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	seen := 0
	for _, e := range bulkTable {
		var a, b []float64
		for _, row := range table.Rows {
			if row[table.Col("function")] != e.name {
				continue
			}
			x, _ := opt(row[table.Col("a1")])
			y, _ := opt(row[table.Col("a2")])
			a, b = append(a, x), append(b, y)
		}
		if len(a) < 2 {
			continue
		}
		seen++
		columns := [][]float64{a}
		if e.two != nil {
			columns = append(columns, b)
		}
		value, status, err := CallArray(e.name, columns...)
		if err != nil {
			t.Fatalf("%s: %v", e.name, err)
		}
		for i := range a {
			var want float64
			var werr error
			if e.two != nil {
				want, werr = e.two(a[i], b[i])
			} else {
				want, werr = e.one(a[i])
			}
			if werr != nil {
				want = math.NaN()
			}
			if math.Float64bits(value[i]) != math.Float64bits(want) && !(math.IsNaN(value[i]) && math.IsNaN(want)) {
				t.Errorf("%s row %d: got %g, want %g", e.name, i, value[i], want)
			}
			if (status[i] != StatusOK) != (werr != nil) {
				t.Errorf("%s row %d: status %d, error %v", e.name, i, status[i], werr)
			}
		}
	}
	if seen < 15 {
		t.Errorf("only %d functions had reference rows", seen)
	}
}

// Given the reference rows with one bad row, when CallArray runs, then the good rows equal the
// plain call and the status slice marks the bad row.
func TestCallArrayBadRowIsMarked(t *testing.T) {
	x := []float64{1, 2.5, math.NaN(), 4}
	value, status, err := CallArray("ln_gamma", x)
	if err != nil {
		t.Fatal(err)
	}
	want := []int32{0, 0, 1, 0}
	for i := range x {
		if status[i] != want[i] {
			t.Errorf("status[%d] = %d, want %d", i, status[i], want[i])
		}
		if i == 2 {
			if !math.IsNaN(value[i]) {
				t.Errorf("bad row has %g, want NaN", value[i])
			}
			continue
		}
		plain := must1(LnGamma(x[i]))
		if math.Float64bits(value[i]) != math.Float64bits(plain) {
			t.Errorf("row %d: got %g, want %g", i, value[i], plain)
		}
	}
}

// Given a constant input column, when CallArray runs, then a column of length 1 is used for every row.
func TestCallArrayConstantColumn(t *testing.T) {
	x := []float64{0.5, 1, 2, 4}
	value, status, err := CallArray("gamma_p", []float64{2.5}, x)
	if err != nil {
		t.Fatal(err)
	}
	for i := range x {
		plain := must1(GammaP(2.5, x[i]))
		if math.Float64bits(value[i]) != math.Float64bits(plain) || status[i] != StatusOK {
			t.Errorf("row %d: %g status %d, want %g", i, value[i], status[i], plain)
		}
	}
}

// Given the status codes of the bulk table, when rows fail, then each code has the table value.
func TestCallArrayStatusCodes(t *testing.T) {
	if StatusOK != 0 || StatusInvalidInput != 1 || StatusNoValue != 2 || StatusNoConvergence != 3 {
		t.Fatal("status codes differ from the bulk table")
	}
	for _, c := range []struct {
		in   float64
		want int32
	}{{math.NaN(), 1}, {0, 2}} {
		_, status, err := CallArray("gamma", []float64{c.in})
		if err != nil || status[0] != c.want {
			t.Errorf("gamma(%g): status %v, error %v, want %d", c.in, status, err, c.want)
		}
	}
	if bulkStatus(&NoConvergenceError{}) != StatusNoConvergence {
		t.Error("no convergence code")
	}
}

// Given a mistake in the call itself, when CallArray runs, then it returns ErrBulkCall and no result.
func TestCallArrayCallErrors(t *testing.T) {
	for name, call := range map[string]func() ([]float64, []int32, error){
		"unknown": func() ([]float64, []int32, error) { return CallArray("nope", []float64{1}) },
		"count":   func() ([]float64, []int32, error) { return CallArray("gamma_p", []float64{1}) },
		"length":  func() ([]float64, []int32, error) { return CallArray("gamma_p", []float64{1, 2, 3}, []float64{1, 2}) },
	} {
		value, status, err := call()
		if !errors.Is(err, ErrBulkCall) || value != nil || status != nil {
			t.Errorf("%s: %v %v %v", name, value, status, err)
		}
	}
}
