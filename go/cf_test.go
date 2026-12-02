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
	require(t, err == nil && abs(v-sqrt(T(2))) <= 8*epsilon[T](), v, err)
}

func TestZeroStartAndGoldenRatio(t *testing.T) {
	v, err := continuedFraction(0.0, func(uint32) (float64, float64) { return 1, 1 }, 100)
	phi := (1 + math.Sqrt(5)) / 2
	require(t, err == nil && math.Abs(v-1/phi) <= 4*eps[float64](), v, err)
}

func TestTheTermLimitGivesAnError(t *testing.T) {
	for _, c := range []struct {
		a     float64
		limit uint32
	}{{1, 3}, {math.NaN(), 50}, {1, 0}} {
		_, err := continuedFraction(1.0, func(uint32) (float64, float64) { return c.a, 2 }, c.limit)
		require(t, !(!errors.Is(err, ErrNoConvergence)), err)
	}
}
