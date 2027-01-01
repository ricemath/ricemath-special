//go:build cgo && ricemath_capi

package specialcgo

import (
    "errors"
    "testing"

    special "ricemath.com/special"
)

// Given the catalogue, when each id is named, then its name is unique and calls the existing replay functions.
func TestFunctionCatalogue(t *testing.T) {
    count := FunctionCount()
    if count == 0 { t.Fatal("empty catalogue") }
    names := make(map[string]bool)
    for id := 0; id < count; id++ {
        name, err := FunctionName(id)
        if err != nil || name == "" || names[name] { t.Fatalf("id %d: %q, %v", id, name, err) }
        names[name] = true
    }
    // Existing functions contain the fixture replay's public names.
    for _, f := range functions {
        if !names[f.name] { t.Errorf("replay function %s absent", f.name) }
    }
    for _, id := range []int{-1, count, count + 1, int(^uint(0) >> 1)} {
        if _, err := FunctionName(id); !errors.Is(err, special.ErrBulkCall) { t.Errorf("invalid id %d: %v", id, err) }
    }
}
