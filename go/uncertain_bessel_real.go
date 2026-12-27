package special

import "math"

// Real-order uncertainty forms use the series, integral, continued fraction and
// derivative recurrences documented in src/bessel_real.rs and
// docs/expansion/bessel-real-order-rs.md. Order is exact; only x is measured.
// The supported domain is |nu| <= 200, 0 < x <= 100000, with nu-1 >= -200.
// J and Y refuse series whose rounding bound exceeds the Rust method's aim.

func realBesselUnsupported() error {
	return &NoValueError{Reason: "not supported: the real-order value or slope is outside the supported region"}
}

func realBesselKBase(v, x float64) float64 {
	h := math.Min(0.45/math.Sqrt(x), 0.2)
	sum := 0.5
	for k := 1.0; ; k++ {
		t := k * h
		s := math.Sinh(0.5 * t)
		e := 2 * x * s * s
		term := math.Exp(-e) * math.Cosh(v*t)
		sum += term
		if (e > float64(v*t)+3 && term < 1e-20*sum) || k > 1e6 {
			return h * sum
		}
	}
}

func realBesselKPair(nu, x float64) (float64, float64) {
	n := math.Round(nu)
	mu := nu - n
	a, b := realBesselKBase(math.Abs(mu), x), realBesselKBase(mu+1, x)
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

func realBesselIRatio(nu, x float64) (float64, error) {
	const tiny = 1e-300
	f, c, d := tiny, tiny, 0.0
	for j := 1.0; j <= 400000; j++ {
		b := 2 * (nu + j) / x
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

func realBesselISeries(nu, x float64) float64 {
	h := 0.5 * x
	t := math.Pow(h, nu) / gammaCore(1+nu)
	if nu >= 0 {
		n := math.Floor(nu)
		mu := nu - n
		t = math.Pow(h, mu) / gammaCore(1+mu)
		for j := 1.0; j <= n; j++ {
			t *= h / (mu + j)
		}
	}
	if math.IsInf(t, 0) || math.IsNaN(t) || t == 0 {
		return t
	}
	q, sum := h*h, t
	for k := 1.0; ; k++ {
		t *= q / (k * (nu + k))
		sum += t
		if (k > -nu && math.Abs(t) < 1e-18*math.Abs(sum)) || k > 200 {
			return sum
		}
	}
}

func realBesselIK(kind int, nu, x float64) (float64, error) {
	a := math.Abs(nu)
	var is, ks float64
	if nu == math.Floor(nu) {
		var err error
		ks, err = BesselKNe(int32(a), x)
		if err != nil {
			ks = math.Inf(1)
		}
		if kind == 2 || kind == 4 {
			is, err = BesselINe(int32(a), x)
			if err != nil {
				return 0, err
			}
		}
	} else {
		var ks1 float64
		ks, ks1 = realBesselKPair(a, x)
		if kind == 2 || kind == 4 {
			var err error
			is, err = realBesselIScaled(nu, x, ks, ks1)
			if err != nil {
				return 0, err
			}
		}
	}
	switch kind {
	case 2:
		return value(besselExpUp(is, x))
	case 3:
		h := math.Exp(-0.5 * x)
		return value(ks * h * h)
	case 4:
		return value(is)
	default:
		return value(ks)
	}
}

func realBesselIScaled(nu, x, ks, ks1 float64) (float64, error) {
	if x <= 2 {
		return realBesselISeries(nu, x) * math.Exp(-x), nil
	}
	a := math.Abs(nu)
	r, err := realBesselIRatio(a, x)
	if err != nil {
		return 0, err
	}
	ip := 1 / (x * (ks1 + float64(r*ks)))
	if nu < 0 {
		ip += (2 / math.Pi) * sinPi(a) * math.Exp(-2*x) * ks
	}
	return ip, nil
}

func realBesselDDInv(a dd) dd {
	q := 1 / a.hi
	r := math.FMA(-q, a.hi, 1) - float64(q*a.lo)
	return dd{q, r * q}
}

func realBesselGamma1p(a float64) float64 {
	if a <= 0.25 {
		return math.Exp(lnGamma1p(a))
	}
	r := dd{1, 0}
	for j := 1.0; j < 20; j++ {
		r = ddMul(r, ddMul(dd{j, 0}, realBesselDDInv(ddTwoSum(a, j))))
	}
	return ddVal(r) * math.Exp(lnGammaDifference(20, a))
}

func realBesselJFirst(o, h float64) float64 {
	var t dd
	if o >= 0 {
		n := math.Floor(o)
		mu := o - n
		t = dd{math.Pow(h, mu) / realBesselGamma1p(mu), 0}
		for j := 1.0; j <= n; j++ {
			t = ddMul(t, ddMul(dd{h, 0}, realBesselDDInv(ddTwoSum(mu, j))))
		}
	} else {
		a := -o
		n := math.Floor(a)
		f := a - n
		g := math.Pow(h, -f) * realBesselGamma1p(f) * (-sinPi(o) / math.Pi)
		if n < 1 {
			g /= f
		}
		t = dd{g, 0}
		ih := realBesselDDInv(dd{h, 0})
		for j := 1.0; j < n; j++ {
			t = ddMul(t, ddMul(ddTwoSum(f, j), ih))
		}
		if n >= 1 {
			t = ddMul(t, ih)
		}
	}
	return ddVal(t)
}

func realBesselJSeries(o, x float64) (float64, float64) {
	h := 0.5 * x
	t := realBesselJFirst(o, h)
	if math.IsInf(t, 0) || math.IsNaN(t) || t == 0 {
		return t, math.Abs(t)
	}
	q, sum, big := -h*h, t, math.Abs(t)
	for k := 1.0; ; k++ {
		t *= q / (k * (o + k))
		sum += t
		big = math.Max(big, math.Abs(t))
		if (k > -o && math.Abs(t) < 1e-18*big) || k > 500 {
			return sum, big
		}
	}
}

func realBesselJY(kind int, nu, x float64) (float64, error) {
	if nu == math.Floor(nu) {
		if kind == 0 {
			return BesselJN(int32(nu), x)
		}
		return BesselYN(int32(nu), x)
	}
	j, big := realBesselJSeries(nu, x)
	const seriesErr = 2 * 0x1p-52
	jerr := seriesErr * big
	if math.IsInf(j, 0) || math.IsNaN(j) || !(jerr <= 2e-15*math.Abs(j) || jerr <= 2e-15) {
		return 0, realBesselUnsupported()
	}
	if kind == 0 {
		return j, nil
	}
	jn, bn := realBesselJSeries(-nu, x)
	s, c := sinPi(nu), cosPi(nu)
	y := (float64(j*c) - jn) / s
	yerr := seriesErr * (float64(big*math.Abs(c)) + bn) / math.Abs(s)
	if !(yerr <= 2e-15*math.Abs(y) || yerr <= 2e-15) {
		return 0, realBesselUnsupported()
	}
	return value(y)
}

func realBesselValue(kind int, nu, x float64) (float64, error) {
	if math.IsNaN(nu) || math.IsInf(nu, 0) || math.Abs(nu) > 200 {
		return 0, &InvalidInputError{Name: "nu", Reason: "must be finite with |nu| <= 200"}
	}
	if math.IsNaN(x) || math.IsInf(x, 0) || x < 0 || x > 100000 {
		return 0, &InvalidInputError{Name: "x", Reason: "must be finite with 0 <= x <= 100000"}
	}
	if x == 0 {
		return 0, realBesselUnsupported()
	}
	if kind < 2 {
		return realBesselJY(kind, nu, x)
	}
	return realBesselIK(kind, nu, x)
}

func realBesselU(kind int, nu float64, x Measured) Result {
	if err := checkSD("x", x.StdDev); err != nil {
		return Result{Err: err}
	}
	a, err := realBesselValue(kind, nu, x.Value)
	if err != nil {
		return Result{Err: err}
	}
	if nu-1 < -200 {
		return Result{Err: realBesselUnsupported()}
	}
	b, err := realBesselValue(kind, nu-1, x.Value)
	if err != nil {
		return Result{Err: realBesselUnsupported()}
	}
	r := nu / x.Value
	g := b - float64(r*a)
	switch kind {
	case 3:
		g = -b - float64(r*a)
	case 4:
		g = b - float64((r+1)*a)
	case 5:
		g = float64((1-r)*a) - b
	}
	if math.IsNaN(g) || math.IsInf(g, 0) {
		return Result{Err: &UnavailableError{Reason: noSlopeX}}
	}
	return Result{Value: a, StdDev: math.Abs(g) * x.StdDev, Gradient: []float64{g}}
}

// BesselJNuU returns J_nu(x) with uncertainty in x, using dJ/dx = J_(nu-1) - nu J_nu/x.
// The domain is |nu| <= 200, nu-1 >= -200, 0 < x <= 100000; unsupported series return NoValueError.
func BesselJNuU(nu float64, x Measured) Result { return realBesselU(0, nu, x) }

// BesselYNuU returns Y_nu(x) with uncertainty in x, using dY/dx = Y_(nu-1) - nu Y_nu/x.
// Its domain and series restrictions are those of BesselJNuU.
func BesselYNuU(nu float64, x Measured) Result { return realBesselU(1, nu, x) }

// BesselINuU returns I_nu(x) with uncertainty in x, using dI/dx = I_(nu-1) - nu I_nu/x.
// Its domain is that of BesselJNuU, without the J/Y series restriction; overflow returns NoValueError.
func BesselINuU(nu float64, x Measured) Result { return realBesselU(2, nu, x) }

// BesselKNuU returns K_nu(x) with uncertainty in x, using dK/dx = -K_(nu-1) - nu K_nu/x.
// Its domain is that of BesselINuU.
func BesselKNuU(nu float64, x Measured) Result { return realBesselU(3, nu, x) }

// BesselINuScaledU returns exp(-x) I_nu(x) with uncertainty in x and exact order nu.
// Its domain is that of BesselINuU; scaling avoids overflow at large x.
func BesselINuScaledU(nu float64, x Measured) Result { return realBesselU(4, nu, x) }

// BesselKNuScaledU returns exp(x) K_nu(x) with uncertainty in x and exact order nu.
// Its domain is that of BesselKNuU; scaling avoids underflow at large x.
func BesselKNuScaledU(nu float64, x Measured) Result { return realBesselU(5, nu, x) }
