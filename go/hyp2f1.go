package special

import "math"

// The Gauss hypergeometric function F(a, b; c; x) and its regularized form. A native port of the
// Rust module hyp2f1: the direct series in double-double arithmetic (the type kdd of hyp1f1.go),
// the transformation x/(x-1) for x < 0 and the transformation with 1-x for 0.3 <= x <= 0.9. The
// work is done in float64 and the result is rounded to T.

const (
	gaussMaxSteps       = 20000.0
	gaussLossLimit      = 1e-15
	gaussXMax           = 0.9
	gaussXOneMinus      = 0.3
	gaussTransformLimit = 2e-14
)

func gaussNotSupported() error { return &NoValueError{Reason: "not supported"} }

func gaussTwoSum(a, b float64) kdd {
	s, e := kTwoSum(a, b)
	return kdd{s, e}
}

func gaussNonpositiveInteger(v kdd) (float64, bool) {
	if v.lo == 0 && v.hi <= 0 && v.hi-math.Floor(v.hi) == 0 && -v.hi <= gaussMaxSteps {
		return -v.hi, true
	}
	return 0, false
}

func gaussFirstEnd(p float64, pok bool, q float64, qok bool) (float64, bool) {
	switch {
	case pok && qok:
		return math.Min(p, q), true
	case pok:
		return p, true
	case qok:
		return q, true
	}
	return 0, false
}

func gaussSeries(a, b, c, x kdd, last float64, hasLast bool) (rv, rScale float64, rErr error) {
	absA, absB, absC := math.Abs(a.hi), math.Abs(b.hi), math.Abs(c.hi)
	s0 := 2*(absA+absB+absC) + 20
	term, sum := kdd{1, 0}, kdd{1, 0}
	absSum, n := 1.0, 0.0
	for {
		if hasLast {
			if n >= last {
				break
			}
		} else if n >= gaussMaxSteps {
			return 0, 0, gaussNotSupported()
		}
		s := n
		num := a.addF(s).mul(b.addF(s)).mul(x)
		den := c.addF(s).mul(kdd{s + 1, 0})
		term = term.mul(num).div(den)
		n++
		if !kFinite(term.hi) {
			return 0, 0, gaussNotSupported()
		}
		sum = sum.add(term)
		absSum += math.Abs(term.hi)
		if !hasLast && n >= s0 {
			m := n
			q := math.Abs(x.hi) * (m + absA) * (m + absB) / ((m - absC) * (m + 1))
			if q < 0.98 {
				tail := 2 * math.Abs(term.hi) * q / (1 - q)
				if tail <= 1e-19*math.Abs(sum.hi) {
					break
				}
			}
		}
	}
	total := sum.hi
	if !kFinite(total) || total == 0 || !kFinite(absSum) {
		return 0, 0, gaussNotSupported()
	}
	return total, absSum * (n + 10) * 1e-31 / math.Abs(total), nil
}

func gaussPfaff(a, b, c kdd, x float64) (rv, rScale float64, rErr error) {
	w := gaussTwoSum(1, -x)
	z := kdd{x, 0}.div(w.neg())
	cb := c.add(b.neg())
	pa, pok := gaussNonpositiveInteger(a)
	qa, qok := gaussNonpositiveInteger(cb)
	last, hasLast := gaussFirstEnd(pa, pok, qa, qok)
	s, loss, err := gaussSeries(a, cb, c, z, last, hasLast)
	if err != nil {
		return 0, 0, err
	}
	e := -a.hi * math.Log1p(-x)
	return math.Exp(e) * s, loss + 2.3e-16*(1+math.Abs(e)), nil
}

func gaussGammaError(v, lo float64) float64 {
	psi := math.Log(math.Abs(v) + 2)
	if v < 0 {
		psi += 1 / math.Max(math.Abs(v-math.Round(v)), 1e-300)
	}
	return math.Abs(lo) * psi
}

func gaussLg(v kdd) (l, sign, e float64, err error) {
	l, err = LnGamma(v.hi)
	if err != nil {
		return 0, 0, 0, gaussNotSupported()
	}
	sign, err = GammaSign(v.hi)
	if err != nil {
		return 0, 0, 0, gaussNotSupported()
	}
	return l, sign, 2.2e-16*(1+math.Abs(l)) + gaussGammaError(v.hi, v.lo), nil
}

func gaussOneMinus(a, b, c, x float64) (rv, rScale float64, rErr error) {
	y := gaussTwoSum(1, -x)
	ca := kdd{c, 0}.add(kdd{-a, 0})
	cb := kdd{c, 0}.add(kdd{-b, 0})
	d := ca.add(kdd{-b, 0})
	if math.Abs(d.hi-math.Round(d.hi)) < 1e-9 {
		return 0, 0, gaussNotSupported()
	}
	if _, ok := gaussNonpositiveInteger(ca); ok {
		return 0, 0, gaussNotSupported()
	}
	if _, ok := gaussNonpositiveInteger(cb); ok {
		return 0, 0, gaussNotSupported()
	}
	f1, l1, err := gaussSeries(kdd{a, 0}, kdd{b, 0}, kdd{1, 0}.add(d.neg()), y, 0, false)
	if err != nil {
		return 0, 0, err
	}
	f2, l2, err := gaussSeries(ca, cb, kdd{1, 0}.add(d), y, 0, false)
	if err != nil {
		return 0, 0, err
	}
	args := []kdd{{c, 0}, d, d.neg(), ca, cb, {a, 0}, {b, 0}}
	var gl, gs, ge [7]float64
	for i, v := range args {
		gl[i], gs[i], ge[i], err = gaussLg(v)
		if err != nil {
			return 0, 0, err
		}
	}
	ly := d.hi * math.Log1p(-x)
	lq1 := gl[0] + gl[1] - gl[3] - gl[4]
	lq2 := ly + gl[0] + gl[2] - gl[5] - gl[6]
	eq1 := ge[0] + ge[1] + ge[3] + ge[4] + 1.2e-16*(1+math.Abs(lq1))
	eq2 := ge[0] + ge[2] + ge[5] + ge[6] + 2.3e-16*(1+math.Abs(ly)) + 1.2e-16*(1+math.Abs(lq2))
	if math.Abs(lq1) > 700 || math.Abs(lq2) > 700 {
		return 0, 0, gaussNotSupported()
	}
	t1 := gs[0] * gs[1] * gs[3] * gs[4] * math.Exp(lq1) * f1
	t2 := gs[0] * gs[2] * gs[5] * gs[6] * math.Exp(lq2) * f2
	total := t1 + t2
	if !kFinite(total) || total == 0 {
		return 0, 0, gaussNotSupported()
	}
	e := (math.Abs(t1)*(eq1+l1) + math.Abs(t2)*(eq2+l2)) / math.Abs(total)
	return total, e + 2.3e-16, nil
}

type gaussBest struct {
	v, e float64
	ok   bool
}

func (b *gaussBest) consider(v, e float64, err error, limit float64) {
	if err == nil && e <= limit && kFinite(v) && (!b.ok || e < b.e) {
		*b = gaussBest{v, e, true}
	}
}

func gaussCore(a, b, c, x float64) (float64, error) {
	nearest := math.Round(c)
	if nearest <= 0 && math.Abs(c-nearest) <= 1e-9 {
		return 0, &InvalidInputError{Name: "c", Reason: "must not be within 1e-9 of 0, -1, -2, ..."}
	}
	if x == 0 {
		return 1, nil
	}
	ad, bd, cd := kdd{a, 0}, kdd{b, 0}, kdd{c, 0}
	pa, pok := gaussNonpositiveInteger(ad)
	qa, qok := gaussNonpositiveInteger(bd)
	last, hasLast := gaussFirstEnd(pa, pok, qa, qok)
	if hasLast {
		v, loss, err := gaussSeries(ad, bd, cd, kdd{x, 0}, last, true)
		if err != nil {
			return 0, err
		}
		if loss > gaussLossLimit {
			return 0, gaussNotSupported()
		}
		return v, nil
	}
	var best gaussBest
	if x > -1 && x <= gaussXMax {
		v, e, err := gaussSeries(ad, bd, cd, kdd{x, 0}, 0, false)
		best.consider(v, e, err, gaussLossLimit)
	}
	if x >= -1 && x < 0 {
		v, e, err := gaussPfaff(ad, bd, cd, x)
		best.consider(v, e, err, gaussTransformLimit)
		v, e, err = gaussPfaff(bd, ad, cd, x)
		best.consider(v, e, err, gaussTransformLimit)
	}
	if x >= gaussXOneMinus && x <= gaussXMax {
		v, e, err := gaussOneMinus(a, b, c, x)
		best.consider(v, e, err, gaussTransformLimit)
	}
	if !best.ok {
		return 0, gaussNotSupported()
	}
	return best.v, nil
}

func gaussChecked[T Float](a, b, c, x T) error {
	for _, p := range []struct {
		n string
		v T
	}{{"a", a}, {"b", b}, {"c", c}, {"x", x}} {
		if err := checkFinite(p.n, p.v); err != nil {
			return err
		}
	}
	return nil
}

// Hyp2F1 returns the Gauss hypergeometric function F(a, b; c; x) for real a, b, c and x, all without
// unit. The region is -1 <= x <= 0.9, |a| <= 30, |b| <= 30 and 1e-3 <= |c| <= 60; when a or b is a
// whole number <= 0 the finite sum is used for every x. InvalidInputError names an argument that is
// not finite, or c within 1e-9 of 0, -1, -2, ... NoValueError "not supported" is returned where no
// method reaches a relative error of 1e-13.
func Hyp2F1[T Float](a, b, c, x T) (T, error) {
	if err := gaussChecked(a, b, c, x); err != nil {
		return 0, err
	}
	v, err := gaussCore(float64(a), float64(b), float64(c), float64(x))
	if err != nil {
		return 0, err
	}
	return value(T(v))
}

// Hyp2F1Regularized returns F(a, b; c; x) / Gamma(c). The region and the errors are those of Hyp2F1;
// a Gamma(c) with no finite value gives NoValueError "not supported".
func Hyp2F1Regularized[T Float](a, b, c, x T) (T, error) {
	if err := gaussChecked(a, b, c, x); err != nil {
		return 0, err
	}
	f, err := gaussCore(float64(a), float64(b), float64(c), float64(x))
	if err != nil {
		return 0, err
	}
	g, err := Gamma(float64(c))
	if err != nil {
		return 0, gaussNotSupported()
	}
	return value(T(f / g))
}
