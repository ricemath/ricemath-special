package special

import "math"

func series[T Float](x T) T {
	x2 := x * x
	term, sum := x, x
	for n := uint32(1); ; n++ {
		term = T(-term*x2) / fromF64[T](float64(n))
		added := term / fromF64[T](float64(2*n+1))
		sum += added
		if abs(added) <= T(abs(sum)*epsilon[T]())/4 {
			break
		}
	}
	return sum * fromF64[T](2/math.SqrtPi)
}

func cfx[T Float](x T) (T, error) {
	f, err := continuedFraction(x, func(j uint32) (T, T) { return fromF64[T](float64(j)) * .5, x }, 5000)
	if err != nil {
		return 0, err
	}
	return T(fromF64[T](2/math.SqrtPi)*.5) / f, nil
}

// Erf returns (2/sqrt(pi)) integral from 0 to x of exp(-t*t) dt, dimensionless.
// It returns InvalidInputError for nonfinite x, NoConvergenceError when the
// continued fraction exceeds 5000 terms, or NoValueError for a nonfinite result.
func Erf[T Float](x T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	if abs(x) <= 1 {
		return value(series(x))
	}
	f, err := cfx(abs(x))
	if err != nil {
		return 0, err
	}
	e := exp(-T(x*x)) * f
	return value(copysign(1-e, x))
}

// Erfc returns 1 - erf(x), dimensionless, preserving small positive tails.
// It returns InvalidInputError for nonfinite x, NoConvergenceError when the
// continued fraction exceeds 5000 terms, or NoValueError for a nonfinite result.
// Large positive finite inputs can underflow to zero.
func Erfc[T Float](x T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	if abs(x) <= 1 {
		return value(1 - series(x))
	}
	f, err := cfx(abs(x))
	if err != nil {
		return 0, err
	}
	e := exp(-T(x*x)) * f
	if x > 0 {
		return value(e)
	}
	return value(2 - e)
}
