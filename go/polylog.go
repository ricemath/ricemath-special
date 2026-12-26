package special

import (
	"math"
)

// The polylogarithm, the Fermi-Dirac integrals and the Bose-Einstein integral. A native port of
// the Rust module polylog: the same series, expansion in mu, duplication formula and tanh-sinh
// quadrature. The work is done in float64 and the result is rounded to T.

const (
	plCancellation        = 512.0
	plCancellationInexact = 16.0
)

func plNotSupported() error {
	return &NoValueError{Reason: "not supported: no method reaches the stated tolerance for these arguments"}
}

func plNoConvergence() error {
	return &NoConvergenceError{Reason: "series or quadrature did not meet its stop rule"}
}

func plCheck(largest, sum, limit float64) (float64, error) {
	if largest > limit*math.Abs(sum) {
		return 0, plNotSupported()
	}
	return sum, nil
}

func plSeries(sigma, z float64) (float64, error) {
	sum, power, largest := z, z, math.Abs(z)
	for n := 2; n <= 1000; n++ {
		power *= z
		term := power / math.Pow(float64(n), sigma)
		largest = math.Max(largest, math.Abs(term))
		next := sum + term
		if next == sum {
			return plCheck(largest, sum, plCancellation)
		}
		sum = next
	}
	return 0, plNoConvergence()
}

func plSmallInteger(s float64) (int, bool) {
	for i := -15; i <= 64; i++ {
		if s == float64(i) {
			return i, true
		}
	}
	return 0, false
}

func plEulerianRow(n int) [16]float64 {
	var row [16]float64
	row[0] = 1
	for r := 2; r <= n; r++ {
		rf, older, mf := float64(r), 0.0, 0.0
		for i := range row {
			current := row[i]
			row[i] = (mf+1)*current + (rf-mf)*older
			older = current
			mf++
		}
	}
	return row
}

func plNegativeInteger(n int, x float64) float64 {
	if math.Abs(x) > 1 {
		sign := 1.0
		if n%2 == 0 {
			sign = -1
		}
		return sign * plNegativeInteger(n, 1/x)
	}
	row := plEulerianRow(n)
	poly := 0.0
	for i := len(row) - 1; i >= 0; i-- {
		poly = poly*x + row[i]
	}
	den := 1.0
	for i := 0; i <= n; i++ {
		den *= 1 - x
	}
	return x * poly / den
}

func plTanhSinh(a, b, scale float64, f func(float64) float64) (float64, error) {
	length := b - a
	half := length * 0.5
	quarterPi := math.Pi * 0.5
	tauMax := 6.0
	total := half * quarterPi * f(a+half)
	h, previous := 1.0, math.NaN()
	for level := 0; level <= 9; level++ {
		j, step := 1.0, 2.0
		if level == 0 {
			step = 1
		}
		for {
			tau := h * j
			if tau > tauMax {
				break
			}
			ePos, eNeg := math.Exp(tau), math.Exp(-tau)
			u := math.Pi * (ePos - eNeg) * 0.5
			ei := math.Exp(-u)
			den := 1 + ei
			dist := length * ei / den
			if dist <= 0 {
				break
			}
			weight := half * quarterPi * (ePos + eNeg) * 0.5 * 4 * ei / (den * den)
			pair := f(a+dist) + f(b-dist)
			if math.IsNaN(pair) || math.IsInf(pair, 0) {
				break
			}
			total += weight * pair
			j += step
		}
		current := total * h
		if level >= 3 && math.Abs(current-previous) <= 64*0x1p-52*math.Max(math.Abs(current), scale) {
			return current, nil
		}
		previous = current
		h *= 0.5
	}
	return 0, plNoConvergence()
}

func plFermiIntegral(s, x float64) (float64, error) {
	onePlusS := s + 1
	g := func(t float64) float64 { return 1 / (math.Exp(t-x) + 1) }
	g0 := g(0)
	analytic := g0 / onePlusS
	first, err := plTanhSinh(0, 1, analytic, func(t float64) float64 { return math.Pow(t, s) * (g(t) - g0) })
	if err != nil {
		return 0, err
	}
	acc := analytic + first
	weighted := func(v float64) float64 { return math.Pow(x+v, s) / (math.Exp(v) + 1) }
	acc, err = plFermiTail(acc, s, x, g, weighted)
	if err != nil {
		return 0, err
	}
	gam, err := Gamma(onePlusS)
	if err != nil {
		return 0, err
	}
	return finiteValue(acc/gam, nil)
}

func plFermiTail(acc, s, x float64, g, weighted func(float64) float64) (float64, error) {
	kneeLo := x - 12
	p := 1.0
	for p < kneeLo {
		q := math.Min(p*4, kneeLo)
		piece, err := plTanhSinh(p, q, 0, func(t float64) float64 { return math.Pow(t, s) * g(t) })
		if err != nil {
			return 0, err
		}
		acc += piece
		p = q
	}
	for p < x {
		q := math.Min(p+4, x)
		piece, err := plTanhSinh(p-x, q-x, 0, weighted)
		if err != nil {
			return 0, err
		}
		acc += piece
		p = q
	}
	upper := p + 45 + 4*math.Max(s, 0)
	length := 4.0
	for p < upper {
		q := math.Min(p+length, upper)
		piece, err := plTanhSinh(p-x, q-x, 0, weighted)
		if err != nil {
			return 0, err
		}
		acc += piece
		p = q
		length *= 2
	}
	return acc, nil
}

func plLogForm(sigma, mu float64) (float64, error) {
	if mu == 0 {
		return Zeta(sigma)
	}
	whole, isWhole := plSmallInteger(sigma)
	if isWhole && whole == 1 {
		return finiteValue(-math.Log(-math.Expm1(mu)), nil)
	}
	if isWhole && whole <= 0 {
		z := math.Exp(mu)
		if whole == 0 {
			return finiteValue(z/-math.Expm1(mu), nil)
		}
		return finiteValue(plNegativeInteger(-whole, z), nil)
	}
	if !isWhole && math.Abs(sigma-math.Round(sigma)) < 0.01 {
		return 0, plNotSupported()
	}
	sum, power, largest, small := 0.0, 1.0, 0.0, 0
	for k := 0; k < 80; k++ {
		kf := float64(k)
		var term float64
		if isWhole && whole-1 == k {
			harmonic := 0.0
			for i := 1; i < whole; i++ {
				harmonic += 1 / float64(i)
			}
			term = power * (harmonic - math.Log(-mu))
		} else {
			z, err := Zeta(sigma - kf)
			if err != nil {
				return 0, err
			}
			term = power * z
		}
		sum += term
		largest = math.Max(largest, math.Abs(term))
		if math.Abs(term) <= 0x1p-52*0.5*math.Abs(sum) {
			small++
			if small >= 2 {
				break
			}
		} else {
			small = 0
		}
		power = power * mu / (kf + 1)
	}
	if !isWhole {
		g, err := Gamma(1 - sigma)
		if err != nil {
			return 0, err
		}
		singular := g * math.Pow(-mu, sigma-1)
		largest = math.Max(largest, math.Abs(singular))
		sum += singular
	}
	r, err := plCheck(largest, sum, plCancellationInexact)
	if err != nil {
		return 0, err
	}
	return finiteValue(r, nil)
}

func plNegativeLogForm(s, x float64) (float64, error) {
	mu := math.Log(-x)
	sum, power, largest, small := 0.0, 1.0, 0.0, 0
	for k := 0; k < 80; k++ {
		kf := float64(k)
		eta, err := DirichletEta(s - kf)
		if err != nil {
			return 0, err
		}
		term := power * eta
		sum += term
		largest = math.Max(largest, math.Abs(term))
		if math.Abs(term) <= 0x1p-52*0.5*math.Abs(sum) {
			small++
			if small >= 2 {
				break
			}
		} else {
			small = 0
		}
		power = power * mu / (kf + 1)
	}
	r, err := plCheck(largest, -sum, plCancellationInexact)
	if err != nil {
		return 0, err
	}
	return finiteValue(r, nil)
}

func plDuplication(s, x float64) (float64, error) {
	y := -x
	at := func(u float64) (float64, error) {
		if u <= 0.5 {
			return plSeries(s, u)
		}
		return plLogForm(s, math.Log(u))
	}
	squared := y * y
	var twice float64
	var err error
	if squared <= 0.5 {
		twice, err = plSeries(s, squared)
	} else {
		twice, err = plLogForm(s, 2*math.Log(y))
	}
	if err != nil {
		return 0, err
	}
	scaled := math.Pow(2, 1-s) * twice
	single, err := at(y)
	if err != nil {
		return 0, err
	}
	r, err := plCheck(math.Max(math.Abs(scaled), math.Abs(single)), scaled-single, plCancellationInexact)
	if err != nil {
		return 0, err
	}
	return finiteValue(r, nil)
}

func polylogF64(s, x float64) (float64, error) {
	if err := checkFinite("s", s); err != nil {
		return 0, err
	}
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	if x > 1 {
		return 0, &InvalidInputError{Name: "x", Reason: "must be at most 1 (the value is complex above 1)"}
	}
	if x == 1 {
		if s > 1 {
			return Zeta(s)
		}
		return 0, &InvalidInputError{Name: "s", Reason: "must be above 1 when x is 1"}
	}
	if x == 0 {
		return 0, nil
	}
	if x == -1 {
		e, err := DirichletEta(s)
		return -e, err
	}
	if m, ok := plSmallInteger(s); ok {
		switch {
		case m == 1:
			return finiteValue(-math.Log1p(-x), nil)
		case m == 0:
			return finiteValue(x/(1-x), nil)
		case m < 0:
			return finiteValue(plNegativeInteger(-m, x), nil)
		case m == 2 && x > 0.5:
			return Dilog(x)
		}
	}
	if math.Abs(x) <= 0.5 {
		return plSeries(s, x)
	}
	if x > 0 {
		return plLogForm(s, math.Log(x))
	}
	if s > 0 {
		f, err := fermiDiracF64(s-1, math.Log(-x))
		return -f, err
	}
	if x >= -1 && math.Round(s) != s {
		v, err := plNegativeLogForm(s, x)
		if err != nil {
			return plDuplication(s, x)
		}
		return v, nil
	}
	return 0, plNotSupported()
}

func fermiDiracF64(s, x float64) (float64, error) {
	if err := checkFinite("s", s); err != nil {
		return 0, err
	}
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	if s <= -1 {
		return 0, &InvalidInputError{Name: "s", Reason: "must be above -1"}
	}
	if x <= -math.Ln2 {
		v, err := plSeries(s+1, -math.Exp(x))
		return finiteValue(-v, err)
	}
	return plFermiIntegral(s, x)
}

func boseEinsteinF64(s, x float64) (float64, error) {
	if err := checkFinite("s", s); err != nil {
		return 0, err
	}
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	if s <= -1 {
		return 0, &InvalidInputError{Name: "s", Reason: "must be above -1"}
	}
	if x > 0 {
		return 0, &InvalidInputError{Name: "x", Reason: "must be at most 0"}
	}
	if x == 0 {
		if s > 0 {
			return Zeta(s + 1)
		}
		return 0, &InvalidInputError{Name: "s", Reason: "must be above 0 when x is 0"}
	}
	if x <= -math.Ln2 {
		return plSeries(s+1, math.Exp(x))
	}
	return plLogForm(s+1, x)
}

func plThrough[T Float](s, x T, f func(float64, float64) (float64, error)) (T, error) {
	v, err := f(float64(s), float64(x))
	if err != nil {
		return 0, err
	}
	return value(T(v))
}

// Polylog returns Li_s(x), the sum of x^n / n^s for n from 1, for real s and real x <= 1. Both
// inputs are dimensionless. At x = 1 the value is zeta(s) and needs s > 1. InvalidInputError
// names s or x for a nonfinite value, for x > 1 and for x = 1 with s <= 1. NoValueError reports
// an overflow, or "not supported" where no method reaches the tolerance.
func Polylog[T Float](s, x T) (T, error) { return plThrough(s, x, polylogF64) }

// FermiDirac returns F_s(x), the integral of t^s / (e^(t-x) + 1) over t from 0 to infinity,
// divided by Gamma(s+1). The order s > -1 and x are dimensionless. InvalidInputError names s or x;
// NoValueError reports an overflow; NoConvergenceError reports a quadrature that did not settle.
func FermiDirac[T Float](s, x T) (T, error) { return plThrough(s, x, fermiDiracF64) }

// FermiDiracMinusHalf returns F_{-1/2}(x). The errors are those of FermiDirac.
func FermiDiracMinusHalf[T Float](x T) (T, error) { return FermiDirac(T(-0.5), x) }

// FermiDiracHalf returns F_{1/2}(x). The errors are those of FermiDirac.
func FermiDiracHalf[T Float](x T) (T, error) { return FermiDirac(T(0.5), x) }

// FermiDiracThreeHalves returns F_{3/2}(x). The errors are those of FermiDirac.
func FermiDiracThreeHalves[T Float](x T) (T, error) { return FermiDirac(T(1.5), x) }

// BoseEinstein returns G_s(x), the integral of t^s / (e^(t-x) - 1) over t from 0 to infinity,
// divided by Gamma(s+1), for s > -1 and x < 0 (x = 0 needs s > 0). Both are dimensionless.
// InvalidInputError names s or x; NoValueError reports "not supported" or an overflow.
func BoseEinstein[T Float](s, x T) (T, error) { return plThrough(s, x, boseEinsteinF64) }
