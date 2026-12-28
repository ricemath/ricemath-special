package special

import "math"

// Kummer's function M(a, b, x), its regularized and logarithmic forms, and Tricomi's U(a, b, x).
// A native port of the Rust module hyp1f1: the series is summed in double-double arithmetic
// (two float64 per number), scaled by a power of two. The work is done in float64 and the
// result is rounded to T.

const (
	kumA        = 50.0
	kumB        = 100.0
	kumX        = 700.0
	kumLoss     = 1e14
	kumMaxTerms = 20000
	uParamMax   = 30.0
	uXMax       = 700.0
	uLossLimit  = 50.0
)

type kdd struct{ hi, lo float64 }

func kTwoSum(a, b float64) (sum, errTerm float64) {
	s := a + b
	bb := s - a
	return s, (a - (s - bb)) + (b - bb)
}

func kQuick(a, b float64) kdd {
	s := a + b
	return kdd{s, b - (s - a)}
}

func kTwoProd(a, b float64) (prod, errTerm float64) {
	p := a * b
	return p, math.FMA(a, b, -p)
}

func (a kdd) add(o kdd) kdd {
	s, e := kTwoSum(a.hi, o.hi)
	t, f := kTwoSum(a.lo, o.lo)
	r := kQuick(s, e+t)
	return kQuick(r.hi, r.lo+f)
}

func (a kdd) neg() kdd           { return kdd{-a.hi, -a.lo} }
func (a kdd) addF(v float64) kdd { return a.add(kdd{v, 0}) }

func (a kdd) mul(o kdd) kdd {
	p, e := kTwoProd(a.hi, o.hi)
	return kQuick(p, e+(a.hi*o.lo+a.lo*o.hi))
}

func (a kdd) mulF(v float64) kdd {
	p, e := kTwoProd(a.hi, v)
	return kQuick(p, e+a.lo*v)
}

func (a kdd) div(o kdd) kdd {
	q1 := a.hi / o.hi
	r := a.add(o.mulF(q1).neg())
	q2 := r.hi / o.hi
	r = r.add(o.mulF(q2).neg())
	q3 := r.hi / o.hi
	return kQuick(q1, q2).addF(q3)
}

type kumSum struct {
	value  kdd
	k      int
	kummer bool
	loss   float64
	x      float64
}

func kScaledSeries(a kdd, b, x float64, n, k int) (kdd, float64, bool) {
	scale := math.Ldexp(1, -k)
	sum := kdd{}
	big := 0.0
	s, t := 0, kdd{scale, 0}
	if n >= 0 {
		for s0 := 0; s0 <= n+1; s0++ {
			u := kdd{scale, 0}
			for j := 0; j < s0; j++ {
				u = u.mul(a.addF(float64(j))).mulF(x).div(kdd{float64(j + 1), 0})
			}
			for j := s0; j <= n; j++ {
				u = u.mul(kdd{b, 0}.addF(float64(j)))
			}
			big = math.Max(big, math.Abs(u.hi))
			if s0 == n+1 {
				t, s = u, s0
			} else {
				sum = sum.add(u)
			}
		}
	}
	if n >= 0 && big == 0 && t.hi == 0 {
		return kdd{}, 1, true
	}
	for i := 0; i < kumMaxTerms; i++ {
		sum = sum.add(t)
		big = math.Max(big, math.Abs(t.hi))
		num := a.addF(float64(s)).mulF(x)
		den := kdd{b, 0}.addF(float64(s)).mulF(float64(s) + 1)
		ratio := num.div(den)
		t = t.mul(ratio)
		s++
		if t.hi == 0 {
			return sum, big / math.Abs(sum.hi), true
		}
		past := float64(s) > -a.hi+1 && math.Abs(ratio.hi) < 0.5
		if past && math.Abs(t.hi) <= 1e-36*math.Abs(sum.hi) {
			return sum, big / math.Abs(sum.hi), true
		}
	}
	return kdd{}, 0, false
}

func kFinite(f float64) bool { return !math.IsNaN(f) && !math.IsInf(f, 0) }

func kKummerSum(a, b, x float64, n int) (kumSum, error) {
	k := 0
	for float64(k+1) <= math.Abs(x)*math.Log2E {
		k++
	}
	k0 := k
	if x < 0 {
		k0 = 0
	}
	var best *kumSum
	if sum, loss, ok := kScaledSeries(kdd{a, 0}, b, x, n, k0); ok && kFinite(sum.hi) && kFinite(loss) {
		best = &kumSum{sum, k0, false, loss, x}
	}
	if x < 0 {
		a2 := kdd{b, 0}.add(kdd{a, 0}.neg())
		if sum, loss, ok := kScaledSeries(a2, b, -x, n, k); ok && kFinite(sum.hi) && kFinite(loss) {
			if best == nil || best.loss > loss {
				best = &kumSum{sum, k, true, loss, x}
			}
		}
	}
	if best == nil || best.loss > kumLoss {
		return kumSum{}, &NoValueError{Reason: "not supported: the series loses too many digits or does not stop"}
	}
	return *best, nil
}

func kCheckAX(a, x float64) error {
	if math.IsNaN(a) || math.Abs(a) > kumA {
		return &InvalidInputError{Name: "a", Reason: "must be finite with |a| <= 50"}
	}
	if math.IsNaN(x) || math.Abs(x) > kumX {
		return &InvalidInputError{Name: "x", Reason: "must be finite with |x| <= 700"}
	}
	return nil
}

func kCheckB(b float64) error {
	if math.IsNaN(b) || math.Abs(b) < 1e-3 || math.Abs(b) > kumB {
		return &InvalidInputError{Name: "b", Reason: "must be finite with 1e-3 <= |b| <= 100"}
	}
	if b < 0 && math.Abs(b-math.Round(b)) < 1e-9 {
		return &InvalidInputError{Name: "b", Reason: "within 1e-9 of 0, -1, -2, ...: M has a pole"}
	}
	return nil
}

func kFinish(s kumSum, factor float64) (float64, error) {
	scale := math.Ldexp(1, s.k)
	if s.kummer {
		scale = math.Ldexp(math.Exp(s.x), s.k)
	}
	r := (s.value.hi + s.value.lo) * factor * scale
	if !kFinite(r) {
		return 0, &NoValueError{Reason: "overflow: the result is above the largest f64"}
	}
	return r, nil
}

func hyp1f1F64(a, b, x float64) (float64, error) {
	if err := kCheckAX(a, x); err != nil {
		return 0, err
	}
	if err := kCheckB(b); err != nil {
		return 0, err
	}
	s, err := kKummerSum(a, b, x, -1)
	if err != nil {
		return 0, err
	}
	return kFinish(s, 1)
}

func hyp1f1RegularizedF64(a, b, x float64) (float64, error) {
	if err := kCheckAX(a, x); err != nil {
		return 0, err
	}
	if math.IsNaN(b) || math.Abs(b) > kumB {
		return 0, &InvalidInputError{Name: "b", Reason: "must be finite with |b| <= 100"}
	}
	n, c := -1, b
	if b <= 0 {
		n = 0
		for float64(n+1) <= -b {
			n++
		}
		c = b + float64(n) + 1
	}
	sum, err := kKummerSum(a, b, x, n)
	if err != nil {
		return 0, err
	}
	g, err := Gamma(c)
	if err != nil {
		return 0, err
	}
	return kFinish(sum, 1/g)
}

func lnHyp1f1F64(a, b, x float64) (lnAbs, sign float64, rErr error) {
	if err := kCheckAX(a, x); err != nil {
		return 0, 0, err
	}
	if err := kCheckB(b); err != nil {
		return 0, 0, err
	}
	s, err := kKummerSum(a, b, x, -1)
	if err != nil {
		return 0, 0, err
	}
	h := s.value.hi + s.value.lo
	if h == 0 {
		return math.Inf(-1), 0, nil
	}
	l := math.Log(math.Abs(h)) + float64(s.k)*math.Ln2
	if s.kummer {
		l += s.x
	}
	if h > 0 {
		return l, 1, nil
	}
	return l, -1, nil
}

func uUnsupported() error {
	return &NoValueError{Reason: "not supported: no confirmed method reaches the tolerance here"}
}

func uPolynomial(m int, b, x float64) (float64, bool) {
	if m == 0 {
		return 1, true
	}
	if m+1 > 64 {
		return 0, false
	}
	length := m + 1
	p := make([]kdd, length)
	acc, s := kdd{1, 0}, float64(m)
	for i := length - 1; i >= 0; i-- {
		p[i] = acc
		s--
		acc = acc.mul(kdd{b, 0}.addF(s))
	}
	sum, big := kdd{}, 0.0
	xs, binom := kdd{1, 0}, kdd{1, 0}
	s, sign := 0.0, 1.0
	for _, ps := range p {
		t := ps.mul(xs).mul(binom).mulF(sign)
		sum = sum.add(t)
		big = math.Max(big, math.Abs(t.hi))
		xs = xs.mulF(x)
		binom = binom.mulF(float64(m) - s).div(kdd{s + 1, 0})
		s++
		sign = -sign
	}
	v := sum.hi + sum.lo
	if !kFinite(v) || v == 0 || big/math.Abs(v) > kumLoss {
		return 0, false
	}
	if m%2 != 0 {
		v = -v
	}
	return v, true
}

func uNegWhole(v float64) (int, bool) {
	if v > 0 || v-math.Round(v) != 0 {
		return 0, false
	}
	m := 0
	for float64(m) < -v {
		m++
	}
	return m, true
}

func uRecipGamma(z kdd) (float64, bool) {
	n := math.Round(z.hi)
	if n > 0 {
		g, err := Gamma(z.hi)
		return 1 / g, err == nil
	}
	e := (z.hi - n) + z.lo
	p, j := 1.0, 0.0
	for j <= -n {
		p *= e - j
		j++
	}
	g, err := Gamma(1 + e)
	return p / g, err == nil
}

func uMValue(a kdd, b, x float64) (float64, bool) {
	k := 0
	for float64(k+1) <= x*math.Log2E {
		k++
	}
	sum, loss, ok := kScaledSeries(a, b, x, -1, k)
	if !ok || !kFinite(sum.hi) || !kFinite(loss) || loss > kumLoss {
		return 0, false
	}
	r := math.Ldexp(sum.hi+sum.lo, k)
	return r, kFinite(r)
}

func hyperUCheck(a, b, x float64) error {
	if math.IsNaN(a) || math.Abs(a) > uParamMax {
		return &InvalidInputError{Name: "a", Reason: "must be finite with |a| <= 30"}
	}
	if math.IsNaN(b) || math.Abs(b) > uParamMax {
		return &InvalidInputError{Name: "b", Reason: "must be finite with |b| <= 30"}
	}
	if math.IsNaN(x) || x <= 0 || x > uXMax {
		return &InvalidInputError{Name: "x", Reason: "must satisfy 0 < x <= 700"}
	}
	return nil
}

// hyperUReflected handles a - b + 1 equal to a non-positive integer.
func hyperUReflected(m int, b, x float64) (float64, error) {
	v, ok := uPolynomial(m, 2-b, x)
	if !ok {
		return 0, uUnsupported()
	}
	r := math.Pow(x, 1-b) * v
	if !kFinite(r) {
		return 0, uUnsupported()
	}
	return r, nil
}

func hyperUF64(a, b, x float64) (float64, error) {
	if err := hyperUCheck(a, b, x); err != nil {
		return 0, err
	}
	if m, ok := uNegWhole(a); ok {
		if v, ok := uPolynomial(m, b, x); ok {
			return v, nil
		}
		return 0, uUnsupported()
	}
	cd := kdd{a, 0}.add(kdd{b, 0}.neg()).addF(1)
	if m, ok := uNegWhole(cd.hi); ok && cd.lo == 0 {
		return hyperUReflected(m, b, x)
	}
	if b-math.Round(b) == 0 {
		return 0, uUnsupported()
	}
	g1, err1 := Gamma(1 - b)
	rg1, ok1 := uRecipGamma(cd)
	g2, err2 := Gamma(b - 1)
	rg2, ok2 := uRecipGamma(kdd{a, 0})
	if err1 != nil || err2 != nil || !ok1 || !ok2 {
		return 0, uUnsupported()
	}
	m1, ok1 := uMValue(kdd{a, 0}, b, x)
	m2, ok2 := uMValue(cd, 2-b, x)
	if !ok1 || !ok2 {
		return 0, uUnsupported()
	}
	t1 := g1 * rg1 * m1
	t2 := g2 * rg2 * math.Pow(x, 1-b) * m2
	u := t1 + t2
	if !kFinite(u) || u == 0 || (math.Abs(t1)+math.Abs(t2))/math.Abs(u) > uLossLimit {
		return 0, uUnsupported()
	}
	return u, nil
}

func kThrough[T Float](a, b, x T, f func(float64, float64, float64) (float64, error)) (T, error) {
	v, err := f(float64(a), float64(b), float64(x))
	if err != nil {
		return 0, err
	}
	return value(T(v))
}

// Hyp1F1 returns M(a, b, x), Kummer's confluent hypergeometric function. All inputs and the result
// are dimensionless. The region is |a| <= 50, 1e-3 <= |b| <= 100 (b not within 1e-9 of 0, -1, -2, ...)
// and |x| <= 700. InvalidInputError names a, b or x outside the region. NoValueError reports "not
// supported" where the series loses more than 1e14 in size, or an overflow.
func Hyp1F1[T Float](a, b, x T) (T, error) { return kThrough(a, b, x, hyp1f1F64) }

// Hyp1F1Regularized returns M(a, b, x) / Gamma(b), finite also at b = 0, -1, -2, ... The region is
// |a| <= 50, |b| <= 100 and |x| <= 700. The errors are those of Hyp1F1, without the pole error.
func Hyp1F1Regularized[T Float](a, b, x T) (T, error) { return kThrough(a, b, x, hyp1f1RegularizedF64) }

// LnHyp1F1 returns ln|M(a, b, x)| and the sign of M (1, -1 or 0; for 0 the logarithm is -Inf). The
// region and the errors are those of Hyp1F1, without the overflow error.
func LnHyp1F1[T Float](a, b, x T) (logAbs, sign T, err error) {
	l, s, err := lnHyp1f1F64(float64(a), float64(b), float64(x))
	if err != nil {
		return 0, 0, err
	}
	return T(l), T(s), nil
}

// HyperU returns U(a, b, x), Tricomi's confluent hypergeometric function, for 0 < x <= 700,
// |a| <= 30 and |b| <= 30. All values are dimensionless. InvalidInputError names a, b or x outside
// the region. NoValueError "not supported" is returned where the two-term form loses more than a
// factor of 50.
func HyperU[T Float](a, b, x T) (T, error) { return kThrough(a, b, x, hyperUF64) }
