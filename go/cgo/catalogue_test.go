//go:build cgo && ricemath_capi

package specialcgo

import (
	"errors"
	"math"
	"testing"

	"ricemath.com/special/internal/fixture"

	special "ricemath.com/special"
)

// Given the catalogue, when each id is named, then its name is unique and calls the existing replay functions.
func TestFunctionCatalogue(t *testing.T) {
	count := FunctionCount()
	if count == 0 {
		t.Fatal("empty catalogue")
	}
	names := make(map[string]bool)
	for id := 0; id < count; id++ {
		name, err := FunctionName(id)
		if err != nil || name == "" || names[name] {
			t.Fatalf("id %d: %q, %v", id, name, err)
		}
		names[name] = true
	}
	table, err := fixture.Read("../../tests/data/erfi_normal.tsv")
	if err != nil {
		t.Fatal(err)
	}
	rows := 0
	for _, row := range table.Rows {
		name := row[table.Col("function")]
		if !names[name] {
			t.Fatalf("replay function %s absent", name)
		}
		if row[table.Col("error")] != "-" {
			continue
		}
		x := number(t, row[table.Col("a1")])
		want := number(t, row[table.Col("o")])
		bound := number(t, row[table.Col("k")]) * 0x1p-52 * number(t, row[table.Col("scale")])
		got, status, err := CallArray(name, []float64{x})
		if err != nil || status[0] != 0 || math.IsNaN(got[0]) || math.Abs(got[0]-want) > bound {
			t.Fatalf("catalogue replay %s(%v): %v, %v, %v", name, x, got, status, err)
		}
		rows++
	}
	if rows == 0 {
		t.Fatal("no replay rows")
	}
	for _, id := range []int{-1, count, count + 1, int(^uint(0) >> 1)} {
		if _, err := FunctionName(id); !errors.Is(err, special.ErrBulkCall) {
			t.Errorf("invalid id %d: %v", id, err)
		}
	}
}
