package special

import "math"

// zetaParts splits the sum of (q+n)^-s into R and z with sum = R + z^(1-s)/(s-1); it gives R, dR/ds and z.
func zetaParts(s, q float64) (r, dr, z float64) {
	sum, dsum := 0.0, 0.0
	n := 0.0
	for q+n < 10+s {
		w := q + n
		term := math.Pow(w, -s)
		sum += term
		dsum -= math.Log(w) * term
		if math.IsNaN(sum) || math.IsInf(sum, 0) || term == 0 {
			return sum, dsum, w
		}
		n++
	}
	z = q + n
	power := math.Pow(z, -s)
	dpower := -math.Log(z) * power
	r = sum + 0.5*power
	dr = dsum + 0.5*dpower
	term := power * (s / z / 2)
	dterm := dpower*(s/z/2) + power/(2*z)
	for j := 1; j <= len(trigammaAsymptotic); j++ {
		b := trigammaAsymptotic[j-1]
		r += b * term
		dr += b * dterm
		m := float64(2 * j)
		f1 := (s + m - 1) / z / (m + 1)
		dterm = dterm*f1 + term/z/(m+1)
		term *= f1
		f2 := (s + m) / z / (m + 2)
		dterm = dterm*f2 + term/z/(m+2)
		term *= f2
	}
	return r, dr, z
}

// dZetaSum is the derivative with respect to s of the plain Hurwitz sum.
func dZetaSum(s, q float64) float64 {
	pole := s - 1
	_, dr, z := zetaParts(s, q)
	t := math.Pow(z, 1-s)
	return dr - math.Log(z)*t/pole - t/(pole*pole)
}

// dZeta is the derivative of the Riemann zeta function.
func dZeta(s float64) float64 {
	if s >= 0 || math.Abs(s) < epsilon64 {
		return dZetaSum(s, 1)
	}
	sp := 1 - s
	zp := nan0(Zeta(sp))
	dzp := dZetaSum(sp, 1)
	c := math.Exp(s*math.Ln2+(s-1)*lnPi) * nan0(Gamma(sp))
	sn, cs := sinPi(s/2), cosPi(s/2)
	psi := nan0(Digamma(sp))
	return c * (math.Pi/2*cs*zp - sn*dzp + sn*zp*(math.Ln2+lnPi-psi))
}

const epsilon64 = 2.220446049250313e-16

// etaH is h(u) = (1 - 2^-u)/u and its derivative.
func etaH(u float64) (h, dh float64) {
	l := math.Ln2
	if math.Abs(u) < 0.1 {
		c := l
		pw, pwPrev := 1.0, 0.0
		for i := 0; i < 24; i++ {
			kf := float64(i)
			h += c * pw
			if i >= 1 {
				dh += c * kf * pwPrev
			}
			c *= -l / (kf + 2)
			pwPrev = pw
			pw *= u
		}
		return h, dh
	}
	f := -math.Expm1(-u * l)
	return f / u, (l*math.Exp(-u*l)*u - f) / (u * u)
}

// dEta is the derivative of the Dirichlet eta function.
func dEta(s float64) float64 {
	l := math.Ln2
	u := s - 1
	if s >= 0 && s < 1.5 {
		r, dr, z := zetaParts(s, 1)
		g := -math.Expm1(-u * l)
		dg := math.Exp(-u*l) * l
		h, dh := etaH(u)
		t := math.Pow(z, -u)
		dt := -math.Log(z) * t
		return dh*t + h*dt + dg*r + g*dr
	}
	e := math.Exp(-u * l)
	return e*l*nan0(Zeta(s)) + (1-e)*dZeta(s)
}

// zetaOrder is the order of a whole value from 0 to 64; 65 when it is none.
func zetaOrder(v float64) uint32 {
	for i := uint32(0); i <= 64; i++ {
		if sameBits(float64(i), v) {
			return i
		}
	}
	return 65
}

var (
	zetaRule  = unaryRule{plain: lift(Zeta[float64]), deriv: func(s, _ float64) float64 { return dZeta(s) }}
	zetacRule = unaryRule{plain: lift(Zetac[float64]), deriv: func(s, _ float64) float64 { return dZeta(s) }}
	etaRule   = unaryRule{plain: lift(DirichletEta[float64]), deriv: func(s, _ float64) float64 { return dEta(s) }}

	hurwitzRule = nRule{
		plain: lift2v(HurwitzZeta[float64]),
		rule:  Rule{Names: []string{"s", "q"}, Lo: []float64{1, 0}, Hi: inf2},
		grad: func(v []float64, _ float64) []float64 {
			s, q := v[0], v[1]
			return []float64{dZetaSum(s, q), -s * nan0(HurwitzZeta(s+1, q))}
		},
	}

	polygammaRule = nRule{
		plain: func(v []float64) (float64, error) { return Polygamma[float64](zetaOrder(v[0]), v[1]) },
		rule:  Rule{Names: []string{"n", "x"}, Lo: []float64{math.Inf(-1), 0}, Hi: inf2},
		grad: func(v []float64, _ float64) []float64 {
			n := zetaOrder(v[0])
			slope := math.NaN()
			if n < 64 {
				slope = nan0(Polygamma[float64](n+1, v[1]))
			}
			return []float64{0, slope}
		},
	}
)

// zetaPole gives Unavailable when s is within 2 std_dev of the pole at 1.
func zetaPole(s Measured) error {
	if s.StdDev > 0 && s.Value-1 != 0 && math.Abs(s.Value-1) <= 2*s.StdDev {
		return &UnavailableError{Reason: "s is within 2 std_dev of the pole at 1"}
	}
	return nil
}

// ZetaU is Zeta for a measured input: the plain value and its standard deviation.
func ZetaU(s Measured) Result {
	if err := zetaPole(s); err != nil {
		return Result{Err: err}
	}
	return zetaRule.u(s)
}

// ZetaPropagate is Zeta for slices of values and standard deviations.
func ZetaPropagate(value, stdDev []float64, corr [][]float64) Result {
	if len(value) == 1 && len(stdDev) == 1 {
		if err := zetaPole(Measured{value[0], stdDev[0]}); err != nil {
			return Result{Err: err}
		}
	}
	return zetaRule.propagate(value, stdDev, corr)
}

// ZetacU is Zetac for a measured input.
func ZetacU(s Measured) Result {
	if err := zetaPole(s); err != nil {
		return Result{Err: err}
	}
	return zetacRule.u(s)
}

// ZetacPropagate is Zetac for slices of values and standard deviations.
func ZetacPropagate(value, stdDev []float64, corr [][]float64) Result {
	if len(value) == 1 && len(stdDev) == 1 {
		if err := zetaPole(Measured{value[0], stdDev[0]}); err != nil {
			return Result{Err: err}
		}
	}
	return zetacRule.propagate(value, stdDev, corr)
}

// DirichletEtaU is DirichletEta for a measured input.
func DirichletEtaU(s Measured) Result { return etaRule.u(s) }

// DirichletEtaPropagate is DirichletEta for slices of values and standard deviations.
func DirichletEtaPropagate(value, stdDev []float64, corr [][]float64) Result {
	return etaRule.propagate(value, stdDev, corr)
}

// HurwitzZetaU is HurwitzZeta for measured inputs.
func HurwitzZetaU(s, q Measured) Result { return hurwitzRule.u(s, q) }

// HurwitzZetaPropagate is HurwitzZeta for slices of values and standard deviations.
func HurwitzZetaPropagate(value, stdDev []float64, corr [][]float64) Result {
	return hurwitzRule.propagate(value, stdDev, corr)
}

// exactFirst runs a rule whose first input (an order or a count) is exact and gives the gradient of the rest.
func exactFirst(r nRule, exact []float64, value, stdDev []float64, corr [][]float64) Result {
	k := len(exact)
	n := len(r.rule.Names) - k
	if len(value) != n || len(stdDev) != n {
		return Result{Err: &InvalidInputError{Name: r.rule.name(k), Reason: "expected exactly the right number of values and std_dev"}}
	}
	x := make([]Measured, 0, k+n)
	for _, e := range exact {
		x = append(x, Measured{e, 0})
	}
	for i := range value {
		x = append(x, Measured{value[i], stdDev[i]})
	}
	var c [][]float64
	if corr != nil || true {
		c = make([][]float64, k+n)
		for i := range c {
			c[i] = make([]float64, k+n)
			c[i][i] = 1
		}
		if corr != nil {
			if len(corr) != n {
				return Result{Err: &BadCorrelationError{Reason: "has the wrong size"}}
			}
			for i := range corr {
				if len(corr[i]) != n {
					return Result{Err: &BadCorrelationError{Reason: "has the wrong size"}}
				}
				for j := range corr[i] {
					c[k+i][k+j] = corr[i][j]
				}
			}
		}
	}
	res := r.run(x, c)
	if res.Err == nil && len(res.Gradient) == k+n {
		res.Gradient = res.Gradient[k:]
	}
	return res
}

// PolygammaU is Polygamma for a measured x; the order n is exact.
func PolygammaU(n uint32, x Measured) Result {
	switch n {
	case 0:
		return DigammaU(x)
	case 1:
		return TrigammaU(x)
	}
	return exactFirst(polygammaRule, []float64{float64(n)}, []float64{x.Value}, []float64{x.StdDev}, nil)
}

// PolygammaPropagate is Polygamma for one-element slices for x, with an optional 1x1 correlation.
func PolygammaPropagate(n uint32, value, stdDev []float64, corr [][]float64) Result {
	switch n {
	case 0:
		return DigammaPropagate(value, stdDev, corr)
	case 1:
		return TrigammaPropagate(value, stdDev, corr)
	}
	return exactFirst(polygammaRule, []float64{float64(n)}, value, stdDev, corr)
}
