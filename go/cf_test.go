package special

import (
	"errors"
	"math"
	"testing"
)

func TestSquareRootOfTwo(t *testing.T) {
	testSquareRootOfTwo[float64](t)
	testSquareRootOfTwo[float32](t)
}

func testSquareRootOfTwo[T Float](t *testing.T) {
	t.Helper()
	v, err := continuedFraction(T(1), func(uint32) (T, T) { return 1, 2 }, 100)
	if err != nil || abs(v-sqrt(T(2))) > 8*epsilon[T]() {
		t.Fatal(v, err)
	}
}

func TestZeroStartAndGoldenRatio(t *testing.T) {
	v, err := continuedFraction(0.0, func(uint32) (float64, float64) { return 1, 1 }, 100)
	phi := (1 + math.Sqrt(5)) / 2
	if err != nil || math.Abs(v-1/phi) > 4*eps[float64]() {
		t.Fatal(v, err)
	}
}

func TestTheTermLimitGivesAnError(t *testing.T) {
	for _, c := range []struct {
		a     float64
		limit uint32
	}{{1, 3}, {math.NaN(), 50}, {1, 0}} {
		_, err := continuedFraction(1.0, func(uint32) (float64, float64) { return c.a, 2 }, c.limit)
		if !errors.Is(err, ErrNoConvergence) {
			t.Fatal(err)
		}
	}
}
