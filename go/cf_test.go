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
		require(t, errors.Is(err, ErrNoConvergence), err)
	}
}

func TestFloatHelpers(t *testing.T) {
	for _, v := range []float64{floor(-1.5) + 2, ceil(-1.5) + 1, round(-2.5) + 3, expM1(0.0), ln(1.0), ln1p(0.0), powf(2.0, 10.0) - 1024, sin(0.0), cos(0.0) - 1, fmin(math.NaN(), 2.0) - 2} {
		require(t, v == 0, "float helper", v)
	}
	require(t, checkPositive("a", 1.0) == nil && checkNonNegative("n", math.Copysign(0, -1)) == nil && checkRange("p", .5, 0, 1) == nil, "valid domain")
	for _, err := range []error{checkPositive("a", 0.0), checkNonNegative("n", -1.0), checkRange("p", math.NaN(), 0, 1)} {
		require(t, errors.Is(err, ErrInvalidInput), err)
	}
}
