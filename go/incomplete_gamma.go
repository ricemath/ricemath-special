package special

import "math"

// ExpintEn returns the dimensionless E_n(x) = integral_1^infinity exp(-x*t)/t^n dt.
// Errors: InvalidInputError for n > 1000 or nonfinite/negative x; NoValueError for poles or overflow; NoConvergenceError at iteration limits.
func ExpintEn[T Float](n uint32, x T) (T, error) {
	if n > 1000 {
		return 0, &InvalidInputError{Name: "n", Reason: "must be at most 1000"}
	}
	if err := checkNonNegative("x", x); err != nil {
		return 0, err
	}
	if x == 0 {
		if n <= 1 {
			return 0, &NoValueError{Reason: "the argument is a pole of the function"}
		}
		return 1 / T(n-1), nil
	}
	if n == 0 {
		return value(exp(-x) / x)
	}
	if x <= 1 {
		y, err := expintSeries(n, x)
		if err != nil {
			return 0, err
		}
		return value(y)
	}
	order := T(n)
	f, err := continuedFraction(x+order, func(j uint32) (T, T) {
		index := T(j)
		return -index * (order + index - 1), x + order + T(2*index)
	}, 200_000)
	if err != nil {
		return 0, err
	}
	return value(exp(-x) / f)
}

// ExpintE1 returns dimensionless E_1(x) = integral_x^infinity exp(-t)/t dt,
// with the input, pole, overflow and iteration errors of ExpintEn(1,x).
func ExpintE1[T Float](x T) (T, error) { return ExpintEn(1, x) }

func expintSeries[T Float](n uint32, x T) (T, error) {
	order := T(n - 1)
	psi, lead := -T(eulerGamma), T(1)
	for m := uint32(1); m < n; m++ {
		psi += 1 / T(m)
		lead *= -x / T(m)
	}
	sum, power := T(0), T(1)
	for k := uint32(0); k < 200; k++ {
		index := T(k)
		if k > 0 {
			power *= -x / index
		}
		if k == n-1 {
			continue
		}
		term := power / (index - order)
		sum += term
		if abs(term) <= T(epsilon[T]()*abs(sum)) {
			return T(lead*(psi-gammaLog(x))) - sum, nil
		}
	}
	return 0, &NoConvergenceError{Reason: "the exponential integral series reached its term limit"}
}

// GammaP returns dimensionless lower integral P(a,x) = integral_0^x t^(a-1)*exp(-t) dt / Gamma(a).
// Errors: InvalidInputError for nonfinite inputs, a <= 0 or x < 0 (including -0); NoValueError for nonfinite results; NoConvergenceError at iteration limits.
func GammaP[T Float](a, x T) (T, error) { return gammaTail(a, x, true) }

// GammaQ returns dimensionless upper integral Q(a,x) = integral_x^infinity t^(a-1)*exp(-t) dt / Gamma(a).
// Errors: InvalidInputError for nonfinite inputs, a <= 0 or x < 0 (including -0); NoValueError for nonfinite results; NoConvergenceError at iteration limits.
func GammaQ[T Float](a, x T) (T, error) { return gammaTail(a, x, false) }

func gammaPQ[T Float](a, x T) (p, q T, err error) {
	if checkErr := checkPositive("a", a); checkErr != nil {
		return 0, 0, checkErr
	}
	if checkErr := checkNonNegative("x", x); checkErr != nil {
		return 0, 0, checkErr
	}
	if checkErr := check("x", copysign(T(1), x) >= 0, rNonneg); checkErr != nil {
		return 0, 0, checkErr
	}
	if x == 0 {
		return 0, 1, nil
	}
	large := a + 1
	switch {
	case x >= large:
		pre := exp(T(a*gammaLog(x)) - x - lnGammaCore(a))
		var f T
		f, err = continuedFraction(x+1-a, func(j uint32) (T, T) {
			index := T(j)
			return -index * (index - a), x + T(2*index) + 1 - a
		}, 200_000)
		q = pre / f
		p = 1 - q
	case a >= 1:
		p, err = gammaPowerSeries(a, x)
		q = 1 - p
	default:
		p, q, err = gammaSmallSeries(a, x)
	}
	if err != nil {
		return 0, 0, err
	}
	p, err = value(p)
	if err != nil {
		return 0, 0, err
	}
	q, err = value(q)
	if err != nil {
		return 0, 0, err
	}
	return p, q, nil
}

func gammaPowerSeries[T Float](a, x T) (T, error) {
	pre := exp(T(a*gammaLog(x)) - x - lnGammaCore(a+1))
	s, term := T(1), T(1)
	for n := 1; n <= 200_000; n++ {
		term = term * x / (a + T(n))
		s += term
		if term <= T(s*epsilon[T]())/4 {
			return pre * s, nil
		}
	}
	return 0, &NoConvergenceError{Reason: "the incomplete gamma power series reached its term limit"}
}

func gammaSmallSeries[T Float](a, x T) (p, q T, err error) {
	e := T(a*gammaLog(x)) - lnGamma1p(a)
	u := exp(e)
	r, term := T(0), T(1)
	for n := 1; n <= 200_000; n++ {
		term = -term * x / T(n)
		add := term / (a + T(n))
		r += add
		if abs(add) <= T(abs(r)*epsilon[T]())/4 {
			return u * (1 + T(a*r)), -expM1(e) - T(u*a*r), nil
		}
	}
	return 0, 0, &NoConvergenceError{Reason: "the incomplete gamma small-a series reached its term limit"}
}

// Normalize binary64 subnormals before the platform logarithm.
func gammaLog[T Float](x T) T {
	v := float64(x)
	if v > 0 && v < 0x1p-1022 {
		return T(math.Log(v*0x1p52) - 52*math.Ln2)
	}
	return ln(x)
}
