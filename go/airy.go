package special

import "math"

// Airy functions Ai and Bi of real argument, their derivatives, the exponentially scaled forms for x >= 0,
// one call that gives all four values, and the zeros of Ai, Ai', Bi and Bi'.
// This is a translation of the Rust module: Maclaurin series in double-double arithmetic for |x| <= 9,
// asymptotic series beyond, Newton's method for the zeros. Work is done in float64.

// MaxAiryZeros is the largest number of zeros that one call fills.
const MaxAiryZeros = 100000

const airySwitch = 9.0

// AiryValues holds Ai(x), Ai'(x), Bi(x) and Bi'(x), or the scaled forms.
type AiryValues[T Float] struct{ Ai, Aip, Bi, Bip T }

type airyQuad struct{ ai, aip, bi, bip float64 }

func airySeries(x float64) [4]dd {
	x2 := ddTwoProd(x, x)
	x3 := ddMul(x2, dd{x, 0})
	first := ddDiv(x2, 2)
	term := [4]dd{{1, 0}, {x, 0}, first, {1, 0}}
	sum := term
	big := [4]float64{1, math.Abs(x), math.Abs(first.hi), 1}
	for k := uint32(1); k < 400; k++ {
		kf := float64(k)
		var third float64
		if k > 1 {
			third = 3 * (kf - 1) * (3*kf - 1)
		}
		divisors := [4]float64{(3*kf - 1) * (3 * kf), (3 * kf) * (3*kf + 1), third, (3*kf - 2) * (3 * kf)}
		done := k > 2
		for i, d := range divisors {
			if d == 0 {
				continue // the first term of f' is already in the sum
			}
			term[i] = ddDiv(ddMul(term[i], x3), d)
			sum[i] = ddAdd(sum[i], term[i])
			big[i] = math.Max(big[i], math.Abs(term[i].hi))
			done = done && math.Abs(term[i].hi) <= 1e-34*big[i]
		}
		if done && 3*kf > math.Abs(x)*1.5 {
			break
		}
	}
	return sum
}

func airySmall(x float64) airyQuad {
	s := airySeries(x)
	f, g, fp, gp := s[0], s[1], s[2], s[3]
	c1, c2 := airyAI0, airyAIP0
	s3 := math.Sqrt(3)
	return airyQuad{
		ai:  ddVal(ddAdd(ddMul(c1, f), ddNeg(ddMul(c2, g)))),
		aip: ddVal(ddAdd(ddMul(c1, fp), ddNeg(ddMul(c2, gp)))),
		bi:  s3 * ddVal(ddAdd(ddMul(c1, f), ddMul(c2, g))),
		bip: s3 * ddVal(ddAdd(ddMul(c1, fp), ddMul(c2, gp))),
	}
}

// airyZeta returns 2/3 z^(3/2) in double-double.
func airyZeta(z float64) dd {
	s := math.Sqrt(z)
	if z > 1e30 || z == 0 {
		return dd{2 * z * s / 3, 0}
	}
	p := ddTwoProd(s, s)
	lo := ((z - p.hi) - p.lo) / (2 * s)
	zs := ddMul(dd{z, 0}, dd{s, lo})
	return ddDiv(dd{2 * zs.hi, 2 * zs.lo}, 3)
}

type airyAsym struct{ altU, altV, posU, posV, pu, qu, pv, qv float64 }

func airyAsymptotic(zeta float64) airyAsym {
	a := airyAsym{altU: 1, altV: 1, posU: 1, posV: 1, pu: 1, pv: 1}
	t := 1.0
	for k := uint32(1); k < 200; k++ {
		kf := float64(k)
		next := t * (6*kf - 5) * (6*kf - 3) * (6*kf - 1) / (216 * kf * (2*kf - 1) * zeta)
		if next > t {
			break
		}
		t = next
		tv := -(6*kf + 1) / (6*kf - 1) * t
		s := -1.0
		if k%2 == 0 {
			s = 1
		}
		a.altU += s * t
		a.altV += s * tv
		a.posU += t
		a.posV += tv
		sg := 1.0
		if (k/2)%2 != 0 {
			sg = -1
		}
		if k%2 == 0 {
			a.pu += sg * t
			a.pv += sg * tv
		} else {
			a.qu += sg * t
			a.qv += sg * tv
		}
		if t <= 1e-20*math.Abs(a.posU) {
			break
		}
	}
	return a
}

func airyHalfExp(zeta dd, sign float64) float64 {
	return math.Exp(sign*0.5*zeta.hi) * (1 + sign*0.5*zeta.lo)
}

func airyEval(x float64, scaled bool) airyQuad {
	if math.Abs(x) <= airySwitch {
		q := airySmall(x)
		if scaled {
			z := airyZeta(x)
			hm, hp := airyHalfExp(z, -1), airyHalfExp(z, 1)
			q.ai *= hp * hp
			q.aip *= hp * hp
			q.bi *= hm * hm
			q.bip *= hm * hm
		}
		return q
	}
	z := math.Abs(x)
	zd := airyZeta(z)
	a := airyAsymptotic(zd.hi)
	q4 := math.Sqrt(math.Sqrt(z))
	sqrtPi := math.Sqrt(math.Pi)
	pref, dpref := 1/(sqrtPi*q4), q4/sqrtPi
	if x > 0 {
		ai, aip := 0.5*pref*a.altU, -0.5*dpref*a.altV
		bi, bip := pref*a.posU, dpref*a.posV
		if scaled {
			return airyQuad{ai, aip, bi, bip}
		}
		hm, hp := airyHalfExp(zd, -1), airyHalfExp(zd, 1)
		return airyQuad{ai * hm * hm, aip * hm * hm, bi * hp * hp, bip * hp * hp}
	}
	// angle theta = zeta - pi/4 with the low parts
	th := ddTwoSum(zd.hi, -math.Pi/4)
	lo := th.lo + zd.lo - 0.25*airyPiLow
	s0, c0 := math.Sin(th.hi), math.Cos(th.hi)
	h := 0.5 * lo * lo
	s, c := s0+lo*c0-h*s0, c0-lo*s0-h*c0
	return airyQuad{
		ai:  pref * (c*a.pu + s*a.qu),
		aip: dpref * (s*a.pv - c*a.qv),
		bi:  pref * (-s*a.pu + c*a.qu),
		bip: dpref * (c*a.pv + s*a.qv),
	}
}

func airyRun[T Float](x T, scaled bool) (airyQuad, error) {
	var err error
	if scaled {
		err = checkNonNegative("x", x)
	} else {
		err = checkFinite("x", x)
	}
	if err != nil {
		return airyQuad{}, err
	}
	return airyEval(float64(x), scaled), nil
}

func airyOne[T Float](x T, scaled bool, pick func(airyQuad) float64) (T, error) {
	q, err := airyRun(x, scaled)
	if err != nil {
		return 0, err
	}
	return value(T(pick(q)))
}

func airyAll[T Float](x T, scaled bool) (AiryValues[T], error) {
	q, err := airyRun(x, scaled)
	if err != nil {
		return AiryValues[T]{}, err
	}
	var r AiryValues[T]
	for i, p := range []*T{&r.Ai, &r.Aip, &r.Bi, &r.Bip} {
		v, verr := value(T([]float64{q.ai, q.aip, q.bi, q.bip}[i]))
		if verr != nil {
			return AiryValues[T]{}, verr
		}
		*p = v
	}
	return r, nil
}

// AiryAi returns Ai(x).
func AiryAi[T Float](x T) (T, error) {
	return airyOne(x, false, func(q airyQuad) float64 { return q.ai })
}

// AiryAip returns Ai'(x).
func AiryAip[T Float](x T) (T, error) {
	return airyOne(x, false, func(q airyQuad) float64 { return q.aip })
}

// AiryBi returns Bi(x). It gives ErrNoValue when the result does not fit in the type.
func AiryBi[T Float](x T) (T, error) {
	return airyOne(x, false, func(q airyQuad) float64 { return q.bi })
}

// AiryBip returns Bi'(x).
func AiryBip[T Float](x T) (T, error) {
	return airyOne(x, false, func(q airyQuad) float64 { return q.bip })
}

// AiryAie returns exp(2/3 x^(3/2)) Ai(x) for x >= 0.
func AiryAie[T Float](x T) (T, error) {
	return airyOne(x, true, func(q airyQuad) float64 { return q.ai })
}

// AiryAipe returns exp(2/3 x^(3/2)) Ai'(x) for x >= 0.
func AiryAipe[T Float](x T) (T, error) {
	return airyOne(x, true, func(q airyQuad) float64 { return q.aip })
}

// AiryBie returns exp(-2/3 x^(3/2)) Bi(x) for x >= 0.
func AiryBie[T Float](x T) (T, error) {
	return airyOne(x, true, func(q airyQuad) float64 { return q.bi })
}

// AiryBipe returns exp(-2/3 x^(3/2)) Bi'(x) for x >= 0.
func AiryBipe[T Float](x T) (T, error) {
	return airyOne(x, true, func(q airyQuad) float64 { return q.bip })
}

// Airy returns Ai, Ai', Bi and Bi' at x.
func Airy[T Float](x T) (AiryValues[T], error) { return airyAll(x, false) }

// AiryScaled returns the four scaled values at x >= 0.
func AiryScaled[T Float](x T) (AiryValues[T], error) { return airyAll(x, true) }

type airyKind int

const (
	airyKindAi airyKind = iota
	airyKindAip
	airyKindBi
	airyKindBip
)

func airyZero[T Float](kind airyKind, k int) (T, error) {
	kf := float64(k) + 1
	quarter := 4*kf - 3
	if kind == airyKindAi || kind == airyKindBip {
		quarter = 4*kf - 1
	}
	zeta := quarter * math.Pi / 4
	x := -math.Pow(1.5*zeta, 2.0/3.0)
	for range 60 {
		q := airyEval(x, false)
		var dx float64
		switch kind {
		case airyKindAi:
			dx = q.ai / q.aip
		case airyKindAip:
			dx = q.aip / (x * q.ai)
		case airyKindBi:
			dx = q.bi / q.bip
		case airyKindBip:
			dx = q.bip / (x * q.bi)
		}
		x -= dx
		if math.Abs(dx) <= 2*0x1p-52*math.Abs(x) {
			return value(T(x))
		}
	}
	return 0, &NoConvergenceError{Reason: "Newton's method for a zero did not converge"}
}

func airyZeros[T Float](kind airyKind, out []T) error {
	if len(out) > MaxAiryZeros {
		return &InvalidInputError{Name: "out", Reason: "the slice is longer than 100000"}
	}
	for k := range out {
		z, err := airyZero[T](kind, k)
		if err != nil {
			return err
		}
		out[k] = z
	}
	return nil
}

// AiryAiZeros fills out with the zeros of Ai, nearest to 0 first (all negative).
func AiryAiZeros[T Float](out []T) error { return airyZeros(airyKindAi, out) }

// AiryAipZeros fills out with the zeros of Ai'.
func AiryAipZeros[T Float](out []T) error { return airyZeros(airyKindAip, out) }

// AiryBiZeros fills out with the zeros of Bi.
func AiryBiZeros[T Float](out []T) error { return airyZeros(airyKindBi, out) }

// AiryBipZeros fills out with the zeros of Bi'.
func AiryBipZeros[T Float](out []T) error { return airyZeros(airyKindBip, out) }
