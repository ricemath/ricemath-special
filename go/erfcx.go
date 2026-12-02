package special

import "math"

// Erfcx returns exp(x²) erfc(x), dimensionless.
// Errors: InvalidInputError (nonfinite x), NoValueError (overflow), NoConvergenceError (continued fraction).
func Erfcx[T Float](x T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	if x > 1 {
		y, err := cfx(x)
		return checkedValue(y, err)
	}
	if x >= -1 {
		return value(exp(T(x*x)) * (1 - series(x)))
	}
	y, err := cfx(-x)
	return checkedValue(T(2*exp(T(x*x)))-y, err)
}

func checkedValue[T Float](y T, err error) (T, error) {
	if err != nil {
		return 0, err
	}
	return value(y)
}

// Dawson returns exp(-x²) integral from 0 to x of exp(t²) dt, dimensionless.
// Errors: InvalidInputError for nonfinite x.
func Dawson[T Float](x T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	ax, x2 := abs(x), T(x*x)
	term, sum := ax, ax
	if ax < 6.5 {
		for n := 1; n < 512; n++ {
			term = T(term*x2) / T(n)
			added := term / T(2*n+1)
			sum += added
			if added <= T(sum*epsilon[T]())/4 {
				break
			}
		}
		return copysign(exp(-x2)*sum, x), nil
	}
	u := 1 / T(T(2*ax)*ax)
	term, sum = 1, 1
	for n := 1; n < 512; n++ {
		next := T(term*T(2*n-1)) * u
		if next >= term {
			break
		}
		term = next
		sum += term
		if term <= T(sum*epsilon[T]())/4 {
			break
		}
	}
	return copysign(sum/(2*ax), x), nil
}

// Erfi returns 2 exp(x²) Dawson(x)/sqrt(pi), dimensionless.
// Errors: InvalidInputError (nonfinite x), NoValueError (overflow).
func Erfi[T Float](x T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	h := exp(T(x*x) * .5)
	d, err := Dawson(x)
	return checkedValue(T(T(fromF64[T](2/math.SqrtPi)*d)*h)*h, err)
}

// LnErfc returns ln(erfc(x)), dimensionless, preserving small tails.
// Errors: InvalidInputError (NaN or -infinity x), NoValueError (+infinity or overflow), NoConvergenceError (iteration).
func LnErfc[T Float](x T) (T, error) {
	if math.IsInf(float64(x), 1) {
		return value(T(math.Inf(-1)))
	}
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	if x < .5 {
		e, err := Erf(x)
		return checkedValue(ln1p(-e), err)
	}
	e, err := Erfcx(x)
	return checkedValue(ln(e)-T(x*x), err)
}

// NormalCdf returns Phi(x) = erfc(-x/sqrt(2))/2, dimensionless.
// Errors: InvalidInputError (nonfinite x), NoConvergenceError (iteration).
func NormalCdf[T Float](x T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	e, err := Erfc(-x / sqrt(T(2)))
	return e * .5, err
}

// LnNormalCdf returns ln(Phi(x)) = ln(erfc(-x/sqrt(2))) - ln(2), dimensionless.
// Errors: InvalidInputError (nonfinite x), NoValueError (overflow), NoConvergenceError (iteration).
func LnNormalCdf[T Float](x T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	e, err := LnErfc(-x / sqrt(T(2)))
	return checkedValue(e-ln(T(2)), err)
}
