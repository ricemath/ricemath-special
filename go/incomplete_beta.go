package special

// BetaInc returns the dimensionless regularized integral
// I_x(a,b) = integral_0^x t^(a-1)(1-t)^(b-1) dt / B(a,b).
// InvalidInputError checks finite a > 0, b > 0, then x in [0,1].
// Evaluation may return NoConvergenceError or NoValueError; underflow rounds.
func BetaInc[T Float](a, b, x T) (T, error) {
	v, swap, err := betaIncParts(a, b, x)
	if err != nil {
		return 0, err
	}
	return value(choose(swap, 1-v, v))
}

// BetaIncC returns the dimensionless upper tail 1-I_x(a,b), preserving small tails.
// InvalidInputError checks finite a > 0, b > 0, then x in [0,1].
// Evaluation may return NoConvergenceError or NoValueError; underflow rounds.
func BetaIncC[T Float](a, b, x T) (T, error) {
	v, swap, err := betaIncParts(a, b, x)
	if err != nil {
		return 0, err
	}
	return value(choose(swap, v, 1-v))
}

func betaIncParts[T Float](a, b, x T) (T, bool, error) {
	if err := checkPositive("a", a); err != nil {
		return 0, false, err
	}
	if err := checkPositive("b", b); err != nil {
		return 0, false, err
	}
	if err := checkRange("x", x, 0, 1); err != nil {
		return 0, false, err
	}
	if x == 0 {
		return 0, false, nil
	}
	if x == 1 {
		return 0, true, nil
	}
	if a == b && x == 0.5 {
		return 0.5, false, nil
	}
	lnb := lnGammaCore(a) + lnGammaCore(b) - lnGammaCore(a+b)
	swap := x >= (a+1)/(a+b+2)
	p, q, y := a, b, x
	var pre T
	if swap {
		pre = exp(T(b*ln1p(-x)) + T(a*ln(x)) - lnb - ln(b))
		p, q, y = b, a, 1-x
	} else {
		pre = exp(T(a*ln(x)) + T(b*ln1p(-x)) - lnb - ln(a))
	}
	f, err := continuedFraction(T(1), func(j uint32) (T, T) {
		m := T(j / 2)
		twiceM := 2 * m
		if j%2 == 1 {
			return -(p + m) * (p + q + m) * y / ((p + twiceM) * (p + twiceM + 1)), 1
		}
		return m * (q - m) * y / ((p + twiceM - 1) * (p + twiceM)), 1
	}, 200_000)
	if err != nil {
		return 0, false, err
	}
	return pre / f, swap, nil
}

// StudentTCdf returns the dimensionless probability P(T <= t) for Student's t
// distribution, using I_(df/(df+t^2))(df/2,1/2) on the smaller tail.
// InvalidInputError checks finite df > 0, then finite t.
// Beta evaluation may return NoConvergenceError or NoValueError.
func StudentTCdf[T Float](df, t T) (T, error) {
	if err := checkPositive("df", df); err != nil {
		return 0, err
	}
	if err := checkFinite("t", t); err != nil {
		return 0, err
	}
	s := abs(t) / sqrt(df)
	var h T
	var err error
	if s < 1 {
		r := s * s
		h, err = BetaIncC(T(0.5), df/2, r/(1+r))
	} else {
		r := (1 / s) * (1 / s)
		h, err = BetaInc(df/2, T(0.5), r/(1+r))
	}
	if err != nil {
		return 0, err
	}
	h /= 2
	return choose(t <= 0, h, 1-h), nil
}

// FCdf returns the dimensionless probability P(F <= x),
// I_(d1*x/(d2+d1*x))(d1/2,d2/2), using a stable coordinate.
// InvalidInputError checks finite positive d1, d2, then finite x >= 0.
// Beta evaluation may return NoConvergenceError or NoValueError.
func FCdf[T Float](d1, d2, x T) (T, error) {
	a, b, z, swap, err := fCoordinate(d1, d2, x)
	if err != nil {
		return 0, err
	}
	if swap {
		return BetaIncC(b, a, z)
	}
	return BetaInc(a, b, z)
}

// FSf returns the dimensionless probability P(F > x),
// 1-I_(d1*x/(d2+d1*x))(d1/2,d2/2), preserving the upper tail.
// InvalidInputError checks finite positive d1, d2, then finite x >= 0.
// Beta evaluation may return NoConvergenceError or NoValueError.
func FSf[T Float](d1, d2, x T) (T, error) {
	a, b, z, swap, err := fCoordinate(d1, d2, x)
	if err != nil {
		return 0, err
	}
	if swap {
		return BetaInc(b, a, z)
	}
	return BetaIncC(a, b, z)
}

func fCoordinate[T Float](d1, d2, x T) (T, T, T, bool, error) {
	if err := checkPositive("d1", d1); err != nil {
		return 0, 0, 0, false, err
	}
	if err := checkPositive("d2", d2); err != nil {
		return 0, 0, 0, false, err
	}
	if err := checkNonNegative("x", x); err != nil {
		return 0, 0, 0, false, err
	}
	var r T
	if x <= 1 {
		r = (d1 * x) / d2
	} else {
		r = d1 / (d2 / x)
	}
	if x > 0 && (r == 0 || !isFinite(r)) {
		r = exp(ln(d1) + ln(x) - ln(d2))
	}
	swap := r > 1
	if swap {
		r = 1 / r
	}
	return d1 / 2, d2 / 2, r / (1 + r), swap, nil
}

// BinomialCdf returns the dimensionless probability P(X <= k),
// 1-I_p(k+1,n-k) within the support, zero below it and one at or above n.
// InvalidInputError checks finite whole k, finite whole n >= 0, then p in [0,1].
// Beta evaluation may return NoConvergenceError or NoValueError.
func BinomialCdf[T Float](k, n, p T) (T, error) {
	if err := checkFinite("k", k); err != nil {
		return 0, err
	}
	if err := checkRange("k", k, floor(k), floor(k)); err != nil {
		return 0, err
	}
	if err := checkNonNegative("n", n); err != nil {
		return 0, err
	}
	if err := checkRange("n", n, floor(n), floor(n)); err != nil {
		return 0, err
	}
	if err := checkRange("p", p, 0, 1); err != nil {
		return 0, err
	}
	if k < 0 {
		return 0, nil
	}
	if k >= n {
		return 1, nil
	}
	return BetaIncC(k+1, n-k, p)
}
