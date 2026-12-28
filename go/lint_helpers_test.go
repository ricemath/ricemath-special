package special

import (
	"math"
	"strconv"
	"testing"
)

// must1 returns v and panics when err is set; test code uses it where a call must succeed.
func must1[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}

// mustParseFloat parses a fixture field and fails the test when the field is bad.
func mustParseFloat(t testing.TB, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatalf("bad float %q: %v", s, err)
	}
	return v
}

// mustUint32 parses a fixture field as a 32-bit unsigned integer and panics when it is bad.
func mustUint32(s string) uint32 {
	v := must1(strconv.ParseUint(s, 10, 32))
	if v > math.MaxUint32 {
		panic("out of range: " + s)
	}
	return uint32(v)
}
