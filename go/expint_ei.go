package special

import "math"

// Ei, Ein, the scaled Ei and the logarithmic integral li. A native port of the Rust module
// expint_ei: the same series, Taylor step near the zero of Ei, and asymptotic series. The work
// is done in float64 and the result is rounded to T.

const (
	eiAsymptoticFrom = 40.0
	eiEps            = 0x1p-52
	// eiZeroHi and eiZeroLo are the zero of Ei in two parts; expEiZero is e^zero and
	// expEiZeroRel the relative error of the stored e^zero.
	eiZeroHi     = 0.3725074107813666
	eiZeroLo     = 1.3140183414386028e-17
	expEiZero    = 1.451369234883381
	expEiZeroRel = -3.325918939812855e-17
	li2          = 1.045163780117493
)

func noConvergeEi() error {
	return &NoConvergenceError{Reason: "the series of the exponential integral did not stop"}
}

func eiSeries(x float64) (float64, error) {
	t, s := 1.0, 0.0
	for k := 1; k < 2000; k++ {
		kf := float64(k)
		t *= x / kf
		term := t / kf
		s += term
		if term <= s*eiEps/4 {
			return s, nil
		}
	}
	return 0, noConvergeEi()
}

func einSeries(x float64) (float64, error) {
	t, s := 1.0, 0.0
	for k := 1; k < 200; k++ {
		kf := float64(k)
		t *= -x / kf
		term := -t / kf
		s += term
		if math.Abs(term) <= math.Abs(s)*eiEps/4 {
			return s, nil
		}
	}
	return 0, noConvergeEi()
}

func eiTaylorStep(a, ea, d float64) (float64, error) {
	c, invFact, dp, sum := 1/a, 1.0, d, 0.0
	for n := 0; n < 300; n++ {
		term := c * dp / float64(n+1)
		sum += term
		if n >= 2 && math.Abs(term) <= math.Abs(sum)*eiEps/8 {
			return ea * sum, nil
		}
		invFact /= float64(n + 1)
		c = (invFact - c) / a
		dp *= d
	}
	return 0, noConvergeEi()
}

func eiScaledAsymptotic(x float64) float64 {
	t, s := 1.0, 1.0
	for k := 1; k < 400; k++ {
		next := t * float64(k) / x
		if next >= t {
			break
		}
		t = next
		s += t
		if t <= s*eiEps/4 {
			break
		}
	}
	return s / x
}

func eiPositive(x float64) (float64, error) {
	if x >= 0.25 && x <= 0.5 {
		h := (x - eiZeroHi) - eiZeroLo
		return eiTaylorStep(eiZeroHi, expEiZero, h)
	}
	if x <= eiAsymptoticFrom {
		s, err := eiSeries(x)
		return eulerGamma + math.Log(x) + s, err
	}
	half := math.Exp(x / 2)
	return eiScaledAsymptotic(x) * half * half, nil
}

func e1Scaled(y float64) (float64, error) {
	if y < 1 {
		e1, err := ExpintE1(y)
		return math.Exp(y) * e1, err
	}
	f, err := continuedFraction(y+1, func(j uint32) (float64, float64) {
		jf := float64(j)
		return -jf * jf, y + 2*jf + 1
	}, 200000)
	if err != nil {
		return 0, err
	}
	return 1 / f, nil
}

func finiteValue(v float64, err error) (float64, error) {
	if err != nil {
		return 0, err
	}
	if math.IsInf(v, 0) || math.IsNaN(v) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return v, nil
}

func eiF64(x float64) (float64, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	if x == 0 {
		return math.Inf(-1), nil
	}
	if x < 0 {
		e1, err := ExpintE1(-x)
		return -e1, err
	}
	return finiteValue(eiPositive(x))
}

func einF64(x float64) (float64, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	if x == 0 {
		return 0, nil
	}
	if x > 0 {
		if x <= 2 {
			return einSeries(x)
		}
		e1, err := ExpintE1(x)
		return e1 + math.Log(x) + eulerGamma, err
	}
	y := -x
	if y <= eiAsymptoticFrom {
		s, err := eiSeries(y)
		return -s, err
	}
	p, err := eiPositive(y)
	return finiteValue(-(p - math.Log(y) - eulerGamma), err)
}

func eiScaledF64(x float64) (float64, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	if x == 0 {
		return math.Inf(-1), nil
	}
	if x < 0 {
		v, err := e1Scaled(-x)
		return -v, err
	}
	if x > eiAsymptoticFrom {
		return eiScaledAsymptotic(x), nil
	}
	p, err := eiPositive(x)
	return p * math.Exp(-x), err
}

func liF64(x float64) (float64, error) {
	if err := check("x", !math.IsNaN(x) && !math.IsInf(x, 0) && x >= 0, "must be finite and at least 0"); err != nil {
		return 0, err
	}
	if x == 0 {
		return 0, nil
	}
	if x == 1 {
		return math.Inf(-1), nil
	}
	if x >= 1.284 && x <= 1.6487 {
		h := math.Log1p((x-expEiZero)/expEiZero) - expEiZeroRel
		return eiTaylorStep(eiZeroHi, expEiZero*(1+expEiZeroRel), h)
	}
	if x > 1.7 {
		s, err := eiScaledF64(math.Log(x))
		return finiteValue(x*s, err)
	}
	return eiF64(math.Log(x))
}

func liOffsetF64(x float64) (float64, error) {
	if err := check("x", !math.IsNaN(x) && !math.IsInf(x, 0) && x >= 2, "must be finite and at least 2"); err != nil {
		return 0, err
	}
	if x <= 2.6 {
		d := math.Log1p((x - 2) / 2)
		if d == 0 {
			return 0, nil
		}
		return eiTaylorStep(math.Ln2, 2, d)
	}
	l, err := liF64(x)
	return finiteValue(l-li2, err)
}

func eiThrough[T Float](x T, f func(float64) (float64, error)) (T, error) {
	y, err := f(float64(x))
	if err != nil {
		return 0, err
	}
	if math.IsInf(y, -1) {
		return T(math.Inf(-1)), nil
	}
	return value(fromF64[T](y))
}

// ExpintEin returns the dimensionless entire function Ein(x) = integral from 0 to x of (1 - exp(-t))/t dt.
// An error InvalidInput "x" means that x is NaN or infinite; an error NoValue means overflow (x below about -710).
func ExpintEin[T Float](x T) (T, error) { return eiThrough(x, einF64) }

// ExpintEi returns the exponential integral Ei(x) (principal value) for finite x; Ei(0) is -Inf.
// An error InvalidInput "x" means that x is NaN or infinite; an error NoValue means overflow (x above about 709.7).
func ExpintEi[T Float](x T) (T, error) { return eiThrough(x, eiF64) }

// ExpintEiScaled returns exp(-x) Ei(x) for finite x; the value at 0 is -Inf.
// An error InvalidInput "x" means that x is NaN or infinite.
func ExpintEiScaled[T Float](x T) (T, error) { return eiThrough(x, eiScaledF64) }

// LogIntegral returns li(x), the integral from 0 to x of dt/ln t, for finite x >= 0; li(0) is 0 and li(1) is -Inf.
// An error InvalidInput "x" means that x is NaN, infinite or negative.
func LogIntegral[T Float](x T) (T, error) { return eiThrough(x, liF64) }

// LogIntegralOffset returns li(x) - li(2), the offset form of the prime-counting integral, for finite x >= 2.
// An error InvalidInput "x" means that x is NaN, infinite or below 2.
func LogIntegralOffset[T Float](x T) (T, error) { return eiThrough(x, liOffsetF64) }
