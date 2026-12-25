package special

// Bessel functions of real order: I, K (plain and scaled), J and Y. Port of src/bessel_real.rs.
// Method: see docs/expansion/bessel-real-order-rs.md.

import "math"

const (
	besselRealMaxNu = 200.0
	besselRealMaxX  = 1.0e5
	besselRealCF    = 400000
)

var (
	errBesselNotSupported   = &NoValueError{Reason: "not supported: negative non-whole order at x = 0"}
	errBesselOverflow       = &NoValueError{Reason: "the result is not a finite value of the type"}
	errBesselJYNotSupported = &NoValueError{Reason: "not supported: the series loses digits here (x large, or nu near a whole number)"}
)

func besselRealCheck(nu, x float64) error {
	if math.IsNaN(nu) || math.IsInf(nu, 0) || math.Abs(nu) > besselRealMaxNu {
		return &InvalidInputError{Name: "nu", Reason: "must be finite with |nu| <= 200"}
	}
	if math.IsNaN(x) || math.IsInf(x, 0) || x < 0 || x > besselRealMaxX {
		return &InvalidInputError{Name: "x", Reason: "must be finite with 0 <= x <= 100000"}
	}
	return nil
}

// besselRealKBase returns e^x K_v(x) for v >= 0, x > 0 by the trapezoid rule.
func besselRealKBase(v, x float64) float64 {
	h := math.Min(0.45/math.Sqrt(x), 0.2)
	s0 := math.Sinh(0)
	sum := 0.5 * (math.Exp(-2*x*s0*s0) * math.Cosh(0))
	for k := 1.0; ; k++ {
		t := k * h
		s := math.Sinh(0.5 * t)
		e := 2 * x * s * s
		term := math.Exp(-e) * math.Cosh(v*t)
		sum += term
		if (e > v*t+3 && term < 1e-20*sum) || k > 1.0e6 {
			break
		}
	}
	return h * sum
}

func besselRealKPair(nu, x float64) (float64, float64) {
	n := math.Round(nu)
	mu := nu - n
	a := besselRealKBase(math.Abs(mu), x)
	b := besselRealKBase(mu+1, x)
	for j := 1.0; j <= n; j++ {
		w := 2 * (mu + j)
		p := w * b
		pe := math.FMA(w, b, -p)
		q := p / x
		c := a + (q + (math.FMA(-q, x, p)+pe)/x)
		a, b = b, c
	}
	return a, b
}

func besselRealIRatio(v, x float64) (float64, error) {
	const tiny = 1e-300
	f, c, d := tiny, tiny, 0.0
	for j := 1; j <= besselRealCF; j++ {
		b := 2 * (v + float64(j)) / x
		d += b
		if d == 0 {
			d = tiny
		}
		c = b + 1/c
		if c == 0 {
			c = tiny
		}
		d = 1 / d
		delta := c * d
		f *= delta
		if math.Abs(delta-1) < 1e-16 {
			return f, nil
		}
	}
	return 0, &NoConvergenceError{Reason: "the continued fraction of the Bessel ratio"}
}

func besselRealISeries(nu, x float64) float64 {
	half := 0.5 * x
	var t float64
	if nu >= 0 {
		n := math.Floor(nu)
		mu := nu - n
		t = math.Pow(half, mu) / gammaCore(1+mu)
		for j := 1.0; j <= n; j++ {
			t *= half / (mu + j)
		}
	} else {
		t = math.Pow(half, nu) / gammaCore(1+nu)
	}
	if math.IsNaN(t) || math.IsInf(t, 0) || t == 0 {
		return t
	}
	q := half * half
	sum := t
	for k := 1.0; ; k++ {
		t *= q / (k * (nu + k))
		sum += t
		if (k > -nu && math.Abs(t) < 1e-18*math.Abs(sum)) || k > 200 {
			break
		}
	}
	return sum
}

func besselRealWhole(v float64) bool { return math.Abs(math.Floor(v)-v) < 0x1p-1022 }

func besselRealIKScaled(nu, x float64, wantI bool) (float64, float64, error) {
	a := math.Abs(nu)
	if besselRealWhole(nu) {
		n := int32(a)
		ks, err := BesselKNe(n, x)
		if err != nil {
			ks = math.Inf(1)
		}
		is := 0.0
		if wantI {
			if is, err = BesselINe(n, x); err != nil {
				return 0, 0, err
			}
		}
		return is, ks, nil
	}
	ks, ks1 := besselRealKPair(a, x)
	if !wantI {
		return 0, ks, nil
	}
	neg := nu < 0
	var is float64
	switch {
	case !neg && x <= 2:
		is = besselRealISeries(a, x) * math.Exp(-x)
	case neg && x <= 2:
		is = besselRealISeries(nu, x) * math.Exp(-x)
	default:
		r, err := besselRealIRatio(a, x)
		if err != nil {
			return 0, 0, err
		}
		is = 1 / (x * (ks1 + r*ks))
		if neg {
			is += (2 / math.Pi) * sinPi(a) * math.Exp(-2*x) * ks
		}
	}
	return is, ks, nil
}

func besselRealFinite(v float64) (float64, error) {
	if math.IsNaN(v) || math.IsInf(v, 0) {
		return 0, errBesselOverflow
	}
	return v, nil
}

func besselRealUp(v, x float64) float64 {
	h := math.Exp(0.5 * x)
	return v * h * h
}

func besselRealDown(v, x float64) float64 {
	h := math.Exp(-0.5 * x)
	return v * h * h
}

func besselRealIAtZero(nu float64) (float64, error) {
	switch {
	case nu == 0:
		return 1, nil
	case nu > 0 || besselRealWhole(nu):
		return 0, nil
	}
	return 0, errBesselNotSupported
}

// besselRealOut converts the float64 result to T.
func besselRealOut[T Float](v float64, err error) (T, error) {
	if err != nil {
		return 0, err
	}
	return T(v), nil
}

func besselRealI[T Float](nu, x T, scaled bool) (T, error) {
	n, xf := float64(nu), float64(x)
	if err := besselRealCheck(n, xf); err != nil {
		return 0, err
	}
	if xf == 0 {
		return besselRealOut[T](besselRealIAtZero(n))
	}
	is, _, err := besselRealIKScaled(n, xf, true)
	if err != nil {
		return 0, err
	}
	if !scaled {
		is = besselRealUp(is, xf)
	}
	return besselRealOut[T](besselRealFinite(is))
}

func besselRealK[T Float](nu, x T, scaled bool) (T, error) {
	n, xf := float64(nu), float64(x)
	if err := besselRealCheck(n, xf); err != nil {
		return 0, err
	}
	if xf == 0 {
		return T(math.Inf(1)), nil
	}
	_, ks, err := besselRealIKScaled(n, xf, false)
	if err != nil {
		return 0, err
	}
	if !scaled {
		ks = besselRealDown(ks, xf)
	}
	return besselRealOut[T](besselRealFinite(ks))
}

// BesselINu returns the modified Bessel function I_nu(x) of real order, |nu| <= 200, 0 <= x <= 100000.
func BesselINu[T Float](nu, x T) (T, error) { return besselRealI(nu, x, false) }

// BesselINuScaled returns exp(-x) I_nu(x).
func BesselINuScaled[T Float](nu, x T) (T, error) { return besselRealI(nu, x, true) }

// BesselKNu returns K_nu(x) of real order.
func BesselKNu[T Float](nu, x T) (T, error) { return besselRealK(nu, x, false) }

// BesselKNuScaled returns exp(x) K_nu(x).
func BesselKNuScaled[T Float](nu, x T) (T, error) { return besselRealK(nu, x, true) }

// IKPair holds I_nu(x) and K_nu(x) from one call.
type IKPair[T Float] struct{ I, K T }

// BesselIKNu returns I_nu(x) and K_nu(x) in one call.
func BesselIKNu[T Float](nu, x T) (IKPair[T], error) {
	n, xf := float64(nu), float64(x)
	if err := besselRealCheck(n, xf); err != nil {
		return IKPair[T]{}, err
	}
	if xf == 0 {
		i, err := besselRealIAtZero(n)
		return IKPair[T]{T(i), T(math.Inf(1))}, err
	}
	is, ks, err := besselRealIKScaled(n, xf, true)
	if err != nil {
		return IKPair[T]{}, err
	}
	i, err := besselRealFinite(besselRealUp(is, xf))
	if err != nil {
		return IKPair[T]{}, err
	}
	k, err := besselRealFinite(besselRealDown(ks, xf))
	if err != nil {
		return IKPair[T]{}, err
	}
	return IKPair[T]{T(i), T(k)}, nil
}

// ---- J and Y of real order ----

type dd struct{ hi, lo float64 }

func ddTwoSum(a, b float64) dd {
	s := a + b
	bb := s - a
	return dd{s, (a - (s - bb)) + (b - bb)}
}

func ddMulReal(a, b dd) dd {
	p := a.hi * b.hi
	e := math.FMA(a.hi, b.hi, -p) + (a.hi*b.lo + a.lo*b.hi)
	s := p + e
	return dd{s, e - (s - p)}
}

func ddInv(a dd) dd {
	q := 1 / a.hi
	r := math.FMA(-q, a.hi, 1) - q*a.lo
	return dd{q, r * q}
}

func besselRealGamma1p(a float64) float64 {
	if a <= 0.25 {
		return math.Exp(lnGamma1p(a))
	}
	r := dd{1, 0}
	for j := 1.0; j < 20; j++ {
		r = ddMulReal(r, ddMulReal(dd{j, 0}, ddInv(ddTwoSum(a, j))))
	}
	return (r.hi + r.lo) * math.Exp(lnGammaDifference(20.0, a))
}

func besselRealJSeries(o, x float64) (float64, float64) {
	h := 0.5 * x
	ih := ddInv(dd{h, 0})
	var t dd
	if o >= 0 {
		n := math.Floor(o)
		mu := o - n
		t = dd{math.Pow(h, mu) / besselRealGamma1p(mu), 0}
		for j := 1.0; j <= n; j++ {
			t = ddMulReal(t, ddMulReal(dd{h, 0}, ddInv(ddTwoSum(mu, j))))
		}
	} else {
		a := -o
		n := math.Floor(a)
		f := a - n
		g := math.Pow(h, -f) * besselRealGamma1p(f) * (-sinPi(o) / math.Pi)
		if n < 1 {
			g /= f
		}
		t = dd{g, 0}
		for j := 1.0; j < n; j++ {
			t = ddMulReal(t, ddMulReal(ddTwoSum(f, j), ih))
		}
		if n >= 1 {
			t = ddMulReal(t, ih)
		}
	}
	tv := t.hi + t.lo
	if math.IsNaN(tv) || math.IsInf(tv, 0) || tv == 0 {
		return tv, math.Abs(tv)
	}
	q := -h * h
	sum := tv
	big := math.Abs(tv)
	for k := 1.0; ; k++ {
		tv *= q / (k * (o + k))
		sum += tv
		big = math.Max(big, math.Abs(tv))
		if (k > -o && math.Abs(tv) < 1e-18*big) || k > 500 {
			break
		}
	}
	return sum, big
}

const besselRealSeriesErr = 2 * 0x1p-52

func besselRealJYCore(nu, x float64, wantY bool) (float64, float64, error) {
	if besselRealWhole(nu) {
		n := int32(nu)
		j, err := BesselJN(n, x)
		if err != nil {
			return 0, 0, err
		}
		y := 0.0
		if wantY {
			if y, err = BesselYN(n, x); err != nil {
				return 0, 0, err
			}
		}
		return j, y, nil
	}
	j, jbig := besselRealJSeries(nu, x)
	jerr := besselRealSeriesErr * jbig
	if !(!math.IsNaN(j) && !math.IsInf(j, 0) && (jerr <= 2e-15*math.Abs(j) || jerr <= 2e-15)) {
		return 0, 0, errBesselJYNotSupported
	}
	if !wantY {
		return j, 0, nil
	}
	jneg, jnegbig := besselRealJSeries(-nu, x)
	s := sinPi(nu)
	y := (j*cosPi(nu) - jneg) / s
	if math.IsNaN(y) || math.IsInf(y, 0) {
		return 0, 0, errBesselOverflow
	}
	yerr := besselRealSeriesErr * (jbig*math.Abs(cosPi(nu)) + jnegbig) / math.Abs(s)
	if !(yerr <= 2e-15*math.Abs(y) || yerr <= 2e-15) {
		return 0, 0, errBesselJYNotSupported
	}
	return j, y, nil
}

func besselRealYAtZero(nu float64) (float64, error) {
	if besselRealWhole(nu) {
		odd := math.Abs(math.Mod(math.Abs(nu), 2)) > 0.5
		if nu < 0 && odd {
			return math.Inf(1), nil
		}
		return math.Inf(-1), nil
	}
	if nu > 0 {
		return math.Inf(-1), nil
	}
	return 0, errBesselNotSupported
}

func besselRealJAtZero(nu float64) (float64, error) { return besselRealIAtZero(nu) }

// BesselJNu returns J_nu(x) of real order. Some non-whole orders with large x answer ErrNoValue ("not supported").
func BesselJNu[T Float](nu, x T) (T, error) {
	n, xf := float64(nu), float64(x)
	if err := besselRealCheck(n, xf); err != nil {
		return 0, err
	}
	if xf == 0 {
		return besselRealOut[T](besselRealJAtZero(n))
	}
	j, _, err := besselRealJYCore(n, xf, false)
	return besselRealOut[T](j, err)
}

// BesselYNu returns Y_nu(x) of real order.
func BesselYNu[T Float](nu, x T) (T, error) {
	n, xf := float64(nu), float64(x)
	if err := besselRealCheck(n, xf); err != nil {
		return 0, err
	}
	if xf == 0 {
		return besselRealOut[T](besselRealYAtZero(n))
	}
	_, y, err := besselRealJYCore(n, xf, true)
	return besselRealOut[T](y, err)
}

// JYPair holds J_nu(x) and Y_nu(x) from one call.
type JYPair[T Float] struct{ J, Y T }

// BesselJYNu returns J_nu(x) and Y_nu(x) in one call.
func BesselJYNu[T Float](nu, x T) (JYPair[T], error) {
	n, xf := float64(nu), float64(x)
	if err := besselRealCheck(n, xf); err != nil {
		return JYPair[T]{}, err
	}
	if xf == 0 {
		j, err := besselRealJAtZero(n)
		if err != nil {
			return JYPair[T]{}, err
		}
		y, err := besselRealYAtZero(n)
		return JYPair[T]{T(j), T(y)}, err
	}
	j, y, err := besselRealJYCore(n, xf, true)
	if err != nil {
		return JYPair[T]{}, err
	}
	return JYPair[T]{T(j), T(y)}, nil
}
