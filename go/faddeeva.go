package special

import "math"

// Faddeeva function w(z) of complex argument, the complex error functions and the Voigt line profile with
// its derivatives. This is a translation of the Rust module src/faddeeva.rs: trapezoidal rule with pole
// correction, Laplace continued fraction, Dawson function on the real axis. A complex number is a Complex
// value. Work is done in float64.

// Complex is a complex number as a pair of real and imaginary part.
type Complex[T Float] struct{ Re, Im T }

type fc = [2]float64

const (
	fdStep       = 0.3
	fdNMax       = 22
	fdFar        = 1e9
	fdLevels     = 80
	fdRadius     = 5.0
	fdAsymptoteX = 7.0
)

var fdSqrtPi = math.Sqrt(math.Pi)

func fdMul(a, b fc) fc { return fc{a[0]*b[0] - a[1]*b[1], a[0]*b[1] + a[1]*b[0]} }

func fdDiv(a, b fc) fc {
	if math.Abs(b[0]) >= math.Abs(b[1]) {
		r := b[1] / b[0]
		d := b[0] + b[1]*r
		return fc{(a[0] + a[1]*r) / d, (a[1] - a[0]*r) / d}
	}
	r := b[0] / b[1]
	d := b[0]*r + b[1]
	return fc{(a[0]*r + a[1]) / d, (a[1]*r - a[0]) / d}
}

func fdExp(a fc) fc {
	e := math.Exp(a[0])
	return fc{e * math.Cos(a[1]), e * math.Sin(a[1])}
}

func fdExpM1(a fc) fc {
	c, s := math.Cos(a[1]), math.Sin(a[1])
	h := math.Sin(0.5 * a[1])
	return fc{math.Expm1(a[0])*c - 2*h*h, math.Exp(a[0]) * s}
}

func fdExpNegSq(z fc) fc { return fdExp(fc{z[1]*z[1] - z[0]*z[0], -2 * z[0] * z[1]}) }

func fdG(u fc) fc {
	if math.Hypot(u[0], u[1]) < 0.5 {
		term, sum := fc{1, 0}, fc{1, 0}
		for k := 1; k < 16; k++ {
			f := float64(k + 1)
			term = fdMul(term, fc{-u[0] / f, -u[1] / f})
			sum = fc{sum[0] + term[0], sum[1] + term[1]}
		}
		return sum
	}
	m := fdExpM1(fc{-u[0], -u[1]})
	return fdDiv(fc{-m[0], -m[1]}, u)
}

func fdB(s fc) fc {
	if math.Hypot(s[0], s[1]) < 0.05 {
		s2 := fdMul(s, s)
		s3 := fdMul(s2, s)
		s5 := fdMul(s3, s2)
		s7 := fdMul(s5, s2)
		return fc{
			1 + s[0]/6 - s3[0]/360 + s5[0]/15120 - s7[0]/604_800,
			s[1]/6 - s3[1]/360 + s5[1]/15120 - s7[1]/604_800,
		}
	}
	m := fdExpM1(fc{-s[0], -s[1]})
	r := fdDiv(fc{1, 0}, m)
	t := fdDiv(fc{1, 0}, s)
	return fc{-2 * (r[0] + t[0]), -2 * (r[1] + t[1])}
}

// fdWUpper is w(x + iy) for y >= 0.
func fdWUpper(x, y float64) fc {
	if y == 0 {
		d, err := Dawson(x)
		if err != nil {
			d = 0 // non-finite x: Dawson returns 0 with the error; keep that value
		}
		return fc{math.Exp(-x * x), 2 * d / fdSqrtPi}
	}
	r := math.Hypot(x, y)
	if r >= fdFar {
		s := math.Max(math.Abs(x), y)
		xs, ys := x/s, y/s
		d := (xs*xs + ys*ys) * s * fdSqrtPi
		return fc{ys / d, xs / d}
	}
	if y >= 1 && r >= fdRadius {
		t := fc{x, y}
		for k := fdLevels; k >= 1; k-- {
			q := fdDiv(fc{0.5 * float64(k), 0}, t)
			t = fc{x - q[0], y - q[1]}
		}
		q := fdDiv(fc{1, 0}, t)
		return fc{-q[1] / fdSqrtPi, q[0] / fdSqrtPi}
	}
	return fdTrapezoid(x, y)
}

func fdTrapezoid(x, y float64) fc {
	n0 := math.Round(x / fdStep)
	t0 := n0 * fdStep
	delta := fc{x - t0, y}
	s := fc{-2 * math.Pi * delta[1] / fdStep, 2 * math.Pi * delta[0] / fdStep}
	near := math.Hypot(s[0], s[1]) < 0.5
	sum := fc{}
	for n := -fdNMax; n <= fdNMax; n++ {
		if near && math.Abs(float64(n)-n0) < 0.5 {
			continue
		}
		t := float64(n) * fdStep
		e := math.Exp(-t * t)
		a, d := x-t, (x-t)*(x-t)+y*y
		sum = fc{sum[0] + e*a/d, sum[1] - e*y/d}
	}
	ez := fdExpNegSq(fc{x, y})
	ih := func(c fc) fc { return fc{-c[1] * fdStep / math.Pi, c[0] * fdStep / math.Pi} }
	w := ih(sum)
	if near {
		e0 := math.Exp(-t0 * t0)
		g := fdG(fdMul(delta, fc{x + t0, y}))
		node := ih(fdMul(fc{e0 * (x + t0), e0 * y}, g))
		b := fdMul(ez, fdB(s))
		return fc{w[0] + node[0] + b[0], w[1] + node[1] + b[1]}
	}
	q := fdExp(s)
	f := fdDiv(q, fc{1 - q[0], -q[1]})
	c := fdMul(ez, f)
	return fc{w[0] - 2*c[0], w[1] - 2*c[1]}
}

// fdWAndPrime returns w(z) and w'(z) for y >= 0.
func fdWAndPrime(x, y float64) (wv, wPrime fc) {
	w := fdWUpper(x, y)
	iSqrtPi := fc{0, 1 / fdSqrtPi}
	if y >= 1 && math.Hypot(x, y) >= fdRadius {
		t, d := fc{x, y}, fc{1, 0}
		for k := fdLevels; k >= 1; k-- {
			t2 := fdMul(t, t)
			r := fdDiv(d, t2)
			d = fc{1 + 0.5*float64(k)*r[0], 0.5 * float64(k) * r[1]}
			q := fdDiv(fc{0.5 * float64(k), 0}, t)
			t = fc{x - q[0], y - q[1]}
		}
		t2 := fdMul(t, t)
		p := fdMul(iSqrtPi, fdDiv(d, t2))
		return w, fc{-p[0], -p[1]}
	}
	if math.Abs(x) >= fdAsymptoteX {
		u := fdDiv(fc{1, 0}, fc{x, y})
		u2 := fdMul(u, u)
		pow, c, sum := fdMul(u, u), 1.0, fc{}
		last := math.Inf(1)
		for k := 0; k < 60; k++ {
			f := float64(2*k + 1)
			term := fc{pow[0] * c * f, pow[1] * c * f}
			size := math.Hypot(term[0], term[1])
			if size > last {
				break
			}
			last = size
			sum = fc{sum[0] - term[0], sum[1] - term[1]}
			c *= f / 2
			pow = fdMul(pow, u2)
			if size < 1e-18*math.Hypot(sum[0], sum[1]) {
				break
			}
		}
		e := fdExpNegSq(fc{x, y})
		p := fdMul(iSqrtPi, sum)
		return w, fc{p[0] - 2*(x*e[0]-y*e[1]), p[1] - 2*(x*e[1]+y*e[0])}
	}
	return w, fc{-2 * (x*w[0] - y*w[1]), -2*(x*w[1]+y*w[0]) + 2/fdSqrtPi}
}

var errFaddeevaOverflow = &NoValueError{Reason: "exp(-z^2) is above the largest finite value"}

func fdWAll(x, y float64) (fc, error) {
	if y >= 0 {
		return fdWUpper(x, y), nil
	}
	if y*y-x*x > 709 {
		return fc{}, errFaddeevaOverflow
	}
	e := fdExpNegSq(fc{x, y})
	w := fdWUpper(-x, -y)
	return fc{2*e[0] - w[0], 2*e[1] - w[1]}, nil
}

func fdPair[T Float](c fc, err error) (Complex[T], error) {
	if err != nil {
		return Complex[T]{}, err
	}
	re, err := value(T(c[0]))
	if err != nil {
		return Complex[T]{}, err
	}
	im, err := value(T(c[1]))
	if err != nil {
		return Complex[T]{}, err
	}
	return Complex[T]{re, im}, nil
}

func fdCheckZ[T Float](re, im T) (x, y float64, err error) {
	if err = checkFinite("re", re); err != nil {
		return
	}
	if err = checkFinite("im", im); err != nil {
		return
	}
	return float64(re), float64(im), nil
}

func fdErf(x, y float64) (fc, error) {
	if x < 0 {
		r, err := fdErf(-x, -y)
		return fc{-r[0], -r[1]}, err
	}
	if math.Hypot(x, y) < 1 {
		z := fc{x, y}
		z2 := fdMul(z, z)
		term, sum := z, z
		for n := 1; n < 80; n++ {
			k := float64(n)
			term = fdMul(term, fc{-z2[0] / k, -z2[1] / k})
			add := fc{term[0] / (2*k + 1), term[1] / (2*k + 1)}
			sum = fc{sum[0] + add[0], sum[1] + add[1]}
			if math.Hypot(add[0], add[1]) <= 1e-18*math.Hypot(sum[0], sum[1]) {
				break
			}
		}
		return fc{2 * sum[0] / fdSqrtPi, 2 * sum[1] / fdSqrtPi}, nil
	}
	c, err := fdErfcPos(x, y)
	return fc{1 - c[0], -c[1]}, err
}

func fdErfcPos(x, y float64) (fc, error) {
	if y*y-x*x > 709 {
		return fc{}, errFaddeevaOverflow
	}
	return fdMul(fdExpNegSq(fc{x, y}), fdWUpper(-y, x)), nil
}

func fdErfc(x, y float64) (fc, error) {
	if x < 0 {
		r, err := fdErfc(-x, -y)
		return fc{2 - r[0], -r[1]}, err
	}
	if math.Hypot(x, y) < 1 {
		e, err := fdErf(x, y)
		return fc{1 - e[0], -e[1]}, err
	}
	return fdErfcPos(x, y)
}

// FaddeevaW returns w(z) = exp(-z^2) erfc(-iz). It has no value when exp(-z^2) overflows (Im z < 0).
func FaddeevaW[T Float](re, im T) (Complex[T], error) {
	x, y, err := fdCheckZ(re, im)
	if err != nil {
		return Complex[T]{}, err
	}
	return fdPair[T](fdWAll(x, y))
}

// ErfComplex returns erf(z) for complex z.
func ErfComplex[T Float](re, im T) (Complex[T], error) {
	x, y, err := fdCheckZ(re, im)
	if err != nil {
		return Complex[T]{}, err
	}
	return fdPair[T](fdErf(x, y))
}

// ErfcComplex returns erfc(z) for complex z.
func ErfcComplex[T Float](re, im T) (Complex[T], error) {
	x, y, err := fdCheckZ(re, im)
	if err != nil {
		return Complex[T]{}, err
	}
	return fdPair[T](fdErfc(x, y))
}

// ErfiComplex returns erfi(z) = -i erf(iz) for complex z.
func ErfiComplex[T Float](re, im T) (Complex[T], error) {
	x, y, err := fdCheckZ(re, im)
	if err != nil {
		return Complex[T]{}, err
	}
	e, err := fdErf(-y, x)
	return fdPair[T](fc{e[1], -e[0]}, err)
}

func fdCheckVoigt[T Float](x, sigma, gamma T) (a, b, c float64, err error) {
	if err = checkFinite("x", x); err != nil {
		return
	}
	if err = checkNonNegative("sigma", sigma); err != nil {
		return
	}
	if err = checkNonNegative("gamma", gamma); err != nil {
		return
	}
	if sigma == 0 && gamma == 0 {
		err = &NoValueError{Reason: "sigma = 0 and gamma = 0 is a delta function"}
		return
	}
	return float64(x), float64(sigma), float64(gamma), nil
}

// fdVoigtAll returns V, dV/dx, dV/dsigma and dV/dgamma.
func fdVoigtAll(x, s, g float64) [4]float64 {
	if s == 0 || math.Abs(x)+g >= 2*fdFar*s {
		m := math.Max(math.Abs(x), g)
		xs, gs := x/m, g/m
		d := xs*xs + gs*gs
		l := gs / (math.Pi * m * d)
		dx := -2 * xs * gs / (math.Pi * m * m * d * d)
		dg := (xs*xs - gs*gs) / (math.Pi * m * m * d * d)
		l2 := gs * (6*xs*xs - 2*gs*gs) / (math.Pi * m * m * m * d * d * d)
		return [4]float64{l, dx, s * l2, dg}
	}
	zx, zy := x/(s*math.Sqrt2), g/(s*math.Sqrt2)
	w, wp := fdWAndPrime(zx, zy)
	v := w[0] / (s * (math.Sqrt2 * fdSqrtPi))
	k := 2 * s * s * fdSqrtPi
	dsigma := -(v + (zx*wp[0]-zy*wp[1])/(s*(math.Sqrt2*fdSqrtPi))) / s
	return [4]float64{v, wp[0] / k, dsigma, -wp[1] / k}
}

func fdVoigtPart[T Float](x, sigma, gamma T, i int) (T, error) {
	a, b, c, err := fdCheckVoigt(x, sigma, gamma)
	if err != nil {
		return 0, err
	}
	return value(T(fdVoigtAll(a, b, c)[i]))
}

// VoigtProfile returns the Voigt line profile of unit area for the Gaussian standard deviation sigma and the
// Lorentzian half width gamma. x, sigma and gamma share one unit; the result has the inverse unit.
func VoigtProfile[T Float](x, sigma, gamma T) (T, error) { return fdVoigtPart(x, sigma, gamma, 0) }

// VoigtProfileDx returns the derivative of the profile in x.
func VoigtProfileDx[T Float](x, sigma, gamma T) (T, error) { return fdVoigtPart(x, sigma, gamma, 1) }

// VoigtProfileDsigma returns the derivative of the profile in sigma.
func VoigtProfileDsigma[T Float](x, sigma, gamma T) (T, error) {
	return fdVoigtPart(x, sigma, gamma, 2)
}

// VoigtProfileDgamma returns the derivative of the profile in gamma.
func VoigtProfileDgamma[T Float](x, sigma, gamma T) (T, error) {
	return fdVoigtPart(x, sigma, gamma, 3)
}

// VoigtProfileU is VoigtProfile for measured inputs (uncorrelated): the value and its standard deviation.
func VoigtProfileU(x, sigma, gamma Measured) Result {
	in := []Measured{x, sigma, gamma}
	names := Rule{Names: []string{"x", "sigma", "gamma"}}
	for i, m := range in {
		if err := checkSD(names.name(i), m.StdDev); err != nil {
			return Result{Err: err}
		}
	}
	y, err := VoigtProfile(x.Value, sigma.Value, gamma.Value)
	if err != nil {
		return Result{Err: err}
	}
	all := fdVoigtAll(x.Value, sigma.Value, gamma.Value)
	return (&pairRule{rule: names}).combine(in, nil, y, all[1:])
}
