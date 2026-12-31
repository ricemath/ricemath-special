package special

import "math"

// Bessel functions J, Y, I and K of integer order and real argument, their scaled forms,
// the spherical Bessel functions and the functions that fill all orders 0..n in one call.
// This is a translation of the Rust module: power series in double-double arithmetic for
// small x, Hankel asymptotic series, forward and backward (Miller) recurrences.
// Work is done in float64 and the result is rounded to the type.

// MaxBesselOrder is the largest |n| that the Bessel functions accept.
const MaxBesselOrder = 100000

const (
	besselSeriesLimit = 25.0
	besselRescaleBits = 500
)

func ddNeg(a dd) dd      { return dd{-a.hi, -a.lo} }
func ddVal(a dd) float64 { return a.hi + a.lo }

func besselFirstTerm(n uint32, h float64) dd {
	t := dd{1, 0}
	for j := uint32(1); j <= n; j++ {
		t = ddDiv(ddMul(t, dd{h, 0}), float64(j))
		if math.Abs(t.hi) < 1e-300 {
			return dd{}
		}
	}
	return t
}

func besselSeries(n uint32, x float64, alt bool, t dd) float64 {
	h := x * 0.5
	q := ddTwoProd(h, h)
	nf := float64(n)
	term, sum, big := t, t, math.Abs(t.hi)
	for k := uint32(1); k < 400; k++ {
		kf := float64(k)
		term = ddDiv(ddMul(term, q), kf*(nf+kf))
		if alt {
			term = ddNeg(term)
		}
		sum = ddAdd(sum, term)
		big = math.Max(big, math.Abs(term.hi))
		if kf > h && math.Abs(term.hi) <= 1e-34*big {
			break
		}
	}
	return ddVal(sum)
}

func besselY01Series(x float64) (rY0, rY1 float64) {
	h := x * 0.5
	q := ddTwoProd(h, h)
	lg := math.Log(h) + eulerGamma
	t0, j0, s0, hk := dd{1, 0}, dd{1, 0}, dd{}, dd{}
	u, j1, s1 := dd{h, 0}, dd{h, 0}, dd{}
	ha, hb := dd{}, dd{1, 0}
	s1 = ddAdd(s1, ddMul(ddAdd(ha, hb), u))
	big := 1.0
	for k := uint32(1); k < 400; k++ {
		kf := float64(k)
		t0 = ddNeg(ddDiv(ddMul(t0, q), kf*kf))
		hk = ddAdd(hk, ddDiv(dd{1, 0}, kf))
		s0 = ddAdd(s0, ddMul(hk, t0))
		j0 = ddAdd(j0, t0)
		u = ddNeg(ddDiv(ddMul(u, q), kf*(kf+1)))
		ha = hb
		hb = ddAdd(hb, ddDiv(dd{1, 0}, kf+1))
		s1 = ddAdd(s1, ddMul(ddAdd(ha, hb), u))
		j1 = ddAdd(j1, u)
		big = math.Max(big, math.Max(math.Abs(t0.hi), math.Abs(u.hi)))
		if kf > h && math.Max(math.Abs(t0.hi), math.Abs(u.hi)) <= 1e-34*big {
			break
		}
	}
	twoOverPi := 2.0 / math.Pi
	y0 := twoOverPi * (lg*ddVal(j0) - ddVal(s0))
	y1 := twoOverPi*(lg*ddVal(j1)-1.0/x) - (1.0/math.Pi)*ddVal(s1)
	return y0, y1
}

func besselHankelSums(n uint32, x float64) (p, q, a float64, ok bool) {
	mu := 4.0 * float64(n) * float64(n)
	t, p, q, a := 1.0, 1.0, 0.0, 1.0
	for k := uint32(1); k < 400; k++ {
		kf := float64(k)
		next := t * (mu - (2*kf-1)*(2*kf-1)) / (8 * kf * x)
		if k > n+1 && math.Abs(next) > math.Abs(t) {
			if math.Abs(t) > 1e-16 {
				return 0, 0, 0, false
			}
			break
		}
		t = next
		switch k % 4 {
		case 1:
			q += t
		case 2:
			p -= t
		case 3:
			q -= t
		default:
			p += t
		}
		if k%2 == 0 {
			a += t
		} else {
			a -= t
		}
		if math.Abs(t) < 1e-18 {
			break
		}
	}
	return p, q, a, true
}

func besselJYHankel(n uint32, x float64) (jv, yv float64, ok bool) {
	p, q, _, ok := besselHankelSums(n, x)
	if !ok {
		return 0, 0, false
	}
	c, s := math.Cos(x), math.Sin(x)
	r := math.Sqrt2 / 2
	var cp, sp float64
	switch n % 4 {
	case 0:
		cp, sp = 1, 1
	case 1:
		cp, sp = -1, 1
	case 2:
		cp, sp = -1, -1
	default:
		cp, sp = 1, -1
	}
	cosChi := r * (c*cp + s*sp)
	sinChi := r * (s*cp - c*sp)
	f := math.Sqrt(2.0 / (math.Pi * x))
	return f * (p*cosChi - q*sinChi), f * (p*sinChi + q*cosChi), true
}

func besselIHankel(n uint32, x float64) (float64, bool) {
	_, _, a, ok := besselHankelSums(n, x)
	if !ok {
		return 0, false
	}
	return a / math.Sqrt(2*math.Pi*x), true
}

func besselSmallOrder(n uint32, x float64) bool { return float64(n)*float64(n) <= 3*x }

func besselKScaled01(order1 bool, x float64) float64 {
	h := math.Min(0.5/math.Sqrt(x), 0.25)
	sum, prev := 0.5, math.MaxFloat64
	for k := uint32(1); k < 100000; k++ {
		t := float64(k) * h
		if t > 709 {
			break
		}
		s := math.Sinh(0.5 * t)
		term := math.Exp(-2 * x * s * s)
		if order1 {
			term *= math.Cosh(t)
		}
		sum += term
		if term < prev && term <= 1e-20*sum {
			break
		}
		prev = term
	}
	return sum * h
}

func besselForward(n uint32, x, y0, y1, shift, sign float64) float64 {
	if n == 0 {
		return y0
	}
	prev, cur := y0, y1
	for k := uint32(1); k < n; k++ {
		next := ((2*float64(k)+shift)/x)*cur + sign*prev
		prev, cur = cur, next
		if math.IsInf(cur, 0) || math.IsNaN(cur) {
			break
		}
	}
	return cur
}

type besselRef struct {
	v float64
	r int
}

func besselMiller(x float64, top, kref uint32, shift, sign float64, sink func(uint32, float64, int)) [2]besselRef {
	next, cur, r := 0.0, 1.0, 0
	var out [2]besselRef
	k := top
	for {
		sink(k, cur, r)
		if k == kref+1 {
			out[1] = besselRef{cur, r}
		}
		if k == kref {
			out[0] = besselRef{cur, r}
			break
		}
		lower := ((2*float64(k)+shift)/x)*cur + sign*next
		next, cur = cur, lower
		k--
		if math.Abs(cur) > 1e250 {
			f := math.Ldexp(1, -besselRescaleBits)
			cur *= f
			next *= f
			r++
		}
	}
	return out
}

type besselNorm struct {
	scale float64
	rRef  int
}

func besselNormalise(refs [2]besselRef, truth [2]float64) besselNorm {
	pick := 0
	if math.Abs(truth[1]) > math.Abs(truth[0]) {
		pick = 1
	}
	return besselNorm{scale: truth[pick] / refs[pick].v, rRef: refs[pick].r}
}

func (nm besselNorm) apply(v float64, r int) float64 {
	return math.Ldexp(v*nm.scale, besselRescaleBits*(r-nm.rRef))
}

func besselStart(n uint32, x float64, wide bool) uint32 {
	reach := x
	if wide {
		reach = math.Sqrt(80 * x)
	}
	m := math.Min(math.Max(float64(n), math.Ceil(reach)), 4.0e9)
	mi := uint32(m)
	return mi + 60 + uint32(math.Ceil(math.Sqrt(40*m)))
}

func besselJForwardLimit(x float64) float64 { return x - 3*math.Cbrt(x) }

// besselCapture returns a sink that remembers the value at order n.
func besselCapture(n uint32, hit *besselRef) func(uint32, float64, int) {
	return func(k uint32, v float64, r int) {
		if k == n {
			*hit = besselRef{v, r}
		}
	}
}

func besselJPos(n uint32, x float64) float64 {
	if x <= 0 {
		if n == 0 {
			return 1
		}
		return 0
	}
	if x <= besselSeriesLimit {
		return besselSeries(n, x, true, besselFirstTerm(n, 0.5*x))
	}
	if besselSmallOrder(n, x) {
		if j, _, ok := besselJYHankel(n, x); ok {
			return j
		}
		return math.NaN()
	}
	j0, _, ok0 := besselJYHankel(0, x)
	j1, _, ok1 := besselJYHankel(1, x)
	if !ok0 || !ok1 {
		return math.NaN()
	}
	if float64(n) <= besselJForwardLimit(x) {
		return besselForward(n, x, j0, j1, 0, -1)
	}
	kf := uint32(math.Floor(besselJForwardLimit(x)))
	a := besselForward(kf, x, j0, j1, 0, -1)
	b := besselForward(kf+1, x, j0, j1, 0, -1)
	var hit besselRef
	refs := besselMiller(x, besselStart(n, x, false), kf, 0, -1, besselCapture(n, &hit))
	return besselNormalise(refs, [2]float64{a, b}).apply(hit.v, hit.r)
}

func besselY01(x float64) (rY0, rY1 float64, ok bool) {
	if x <= besselSeriesLimit {
		a, b := besselY01Series(x)
		return a, b, true
	}
	_, a, ok0 := besselJYHankel(0, x)
	_, b, ok1 := besselJYHankel(1, x)
	return a, b, ok0 && ok1
}

func besselYPos(n uint32, x float64) float64 {
	y0, y1, ok := besselY01(x)
	if !ok {
		return math.NaN()
	}
	if x > besselSeriesLimit && besselSmallOrder(n, x) {
		if _, y, ok := besselJYHankel(n, x); ok {
			return y
		}
		return math.NaN()
	}
	return besselForward(n, x, y0, y1, 0, -1)
}

func besselIScaled(n uint32, x float64) float64 {
	if x <= besselSeriesLimit {
		return besselSeries(n, x, false, besselFirstTerm(n, 0.5*x)) * math.Exp(-x)
	}
	if besselSmallOrder(n, x) {
		if v, ok := besselIHankel(n, x); ok {
			return v
		}
		return math.NaN()
	}
	a, ok0 := besselIHankel(0, x)
	b, ok1 := besselIHankel(1, x)
	if !ok0 || !ok1 {
		return math.NaN()
	}
	var hit besselRef
	refs := besselMiller(x, besselStart(n, x, true), 0, 0, 1, besselCapture(n, &hit))
	return besselNormalise(refs, [2]float64{a, b}).apply(hit.v, hit.r)
}

func besselKScaled(n uint32, x float64) float64 {
	return besselForward(n, x, besselKScaled01(false, x), besselKScaled01(true, x), 0, 1)
}

func besselExpUp(v, x float64) float64 {
	h := math.Exp(0.5 * x)
	return v * h * h
}

func besselParity(m uint32) float64 {
	if m%2 == 0 {
		return 1
	}
	return -1
}

func besselAbsOrder(n int32) uint32 {
	if n < 0 {
		wide := -int64(n)
		if wide <= math.MaxUint32 {
			return uint32(wide)
		}
	}
	if n >= 0 {
		return uint32(n)
	}
	return 0
}

func besselJSign(n int32, x float64) float64 {
	m := besselAbsOrder(n)
	byX, byN := 1.0, 1.0
	if x < 0 {
		byX = besselParity(m)
	}
	if n < 0 {
		byN = besselParity(m)
	}
	return byX * byN
}

func besselCheckOrder(n int32) (uint32, error) {
	m := besselAbsOrder(n)
	if m > MaxBesselOrder {
		return 0, &InvalidInputError{Name: "n", Reason: "|n| must be at most 100000"}
	}
	return m, nil
}

func besselOpenPositive[T Float](x T) (float64, error) {
	if err := checkNonNegative("x", x); err != nil {
		return 0, err
	}
	if float64(x) <= 0 {
		return 0, &NoValueError{Reason: "x is 0, a pole of the function"}
	}
	return float64(x), nil
}

func besselFinish[T Float](v float64) (T, error) {
	if math.IsNaN(v) {
		return 0, &NoConvergenceError{Reason: "the asymptotic series did not converge"}
	}
	return value(T(v))
}

// BesselJN returns the Bessel function J of integer order n, |n| at most 100000.
func BesselJN[T Float](n int32, x T) (T, error) {
	m, err := besselCheckOrder(n)
	if err != nil {
		return 0, err
	}
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	xf := float64(x)
	return besselFinish[T](besselJSign(n, xf) * besselJPos(m, math.Abs(xf)))
}

// BesselJ0 returns J of order 0.
func BesselJ0[T Float](x T) (T, error) { return BesselJN(0, x) }

// BesselJ1 returns J of order 1.
func BesselJ1[T Float](x T) (T, error) { return BesselJN(1, x) }

// BesselYN returns the Bessel function Y of integer order n for x > 0.
func BesselYN[T Float](n int32, x T) (T, error) {
	m, err := besselCheckOrder(n)
	if err != nil {
		return 0, err
	}
	xf, err := besselOpenPositive(x)
	if err != nil {
		return 0, err
	}
	byN := 1.0
	if n < 0 {
		byN = besselParity(m)
	}
	return besselFinish[T](byN * besselYPos(m, xf))
}

// BesselY0 returns Y of order 0.
func BesselY0[T Float](x T) (T, error) { return BesselYN(0, x) }

// BesselY1 returns Y of order 1.
func BesselY1[T Float](x T) (T, error) { return BesselYN(1, x) }

func besselInValue(m uint32, x float64, scaled bool) float64 {
	if x <= 0 {
		if m == 0 {
			return 1
		}
		return 0
	}
	s := besselIScaled(m, x)
	if scaled {
		return s
	}
	return besselExpUp(s, x)
}

func besselISign(m uint32, x float64) float64 {
	if x < 0 {
		return besselParity(m)
	}
	return 1
}

func besselI[T Float](n int32, x T, scaled bool) (T, error) {
	m, err := besselCheckOrder(n)
	if err != nil {
		return 0, err
	}
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	xf := float64(x)
	return besselFinish[T](besselISign(m, xf) * besselInValue(m, math.Abs(xf), scaled))
}

// BesselIN returns the modified Bessel function I of integer order n.
func BesselIN[T Float](n int32, x T) (T, error) { return besselI(n, x, false) }

// BesselINe returns exp(-|x|) I_n(x).
func BesselINe[T Float](n int32, x T) (T, error) { return besselI(n, x, true) }

// BesselI0 returns I of order 0.
func BesselI0[T Float](x T) (T, error) { return BesselIN(0, x) }

// BesselI1 returns I of order 1.
func BesselI1[T Float](x T) (T, error) { return BesselIN(1, x) }

// BesselI0e returns exp(-|x|) I_0(x).
func BesselI0e[T Float](x T) (T, error) { return BesselINe(0, x) }

// BesselI1e returns exp(-|x|) I_1(x).
func BesselI1e[T Float](x T) (T, error) { return BesselINe(1, x) }

func besselK[T Float](n int32, x T, scaled bool) (T, error) {
	m, err := besselCheckOrder(n)
	if err != nil {
		return 0, err
	}
	xf, err := besselOpenPositive(x)
	if err != nil {
		return 0, err
	}
	s := besselKScaled(m, xf)
	if !scaled {
		s *= math.Exp(-xf)
	}
	return besselFinish[T](s)
}

// BesselKN returns the modified Bessel function K of integer order n for x > 0.
func BesselKN[T Float](n int32, x T) (T, error) { return besselK(n, x, false) }

// BesselKNe returns exp(x) K_n(x).
func BesselKNe[T Float](n int32, x T) (T, error) { return besselK(n, x, true) }

// BesselK0 returns K of order 0.
func BesselK0[T Float](x T) (T, error) { return BesselKN(0, x) }

// BesselK1 returns K of order 1.
func BesselK1[T Float](x T) (T, error) { return BesselKN(1, x) }

// BesselK0e returns exp(x) K_0(x).
func BesselK0e[T Float](x T) (T, error) { return BesselKNe(0, x) }

// BesselK1e returns exp(x) K_1(x).
func BesselK1e[T Float](x T) (T, error) { return BesselKNe(1, x) }

func besselSphSeries(n uint32, x float64) float64 {
	t := 1.0
	for j := uint32(1); j <= n; j++ {
		t *= x / (2*float64(j) + 1)
	}
	term, sum := t, t
	nf := float64(n)
	for k := uint32(1); k < 60; k++ {
		kf := float64(k)
		term *= -0.5 * x * x / (kf * (2*nf + 2*kf + 1))
		sum += term
		if math.Abs(term) <= 1e-18*math.Abs(sum) {
			break
		}
	}
	return sum
}

func besselSphJPos(n uint32, x float64) float64 {
	if x <= 0 {
		if n == 0 {
			return 1
		}
		return 0
	}
	if x <= 2.0 {
		return besselSphSeries(n, x)
	}
	s, c := math.Sin(x), math.Cos(x)
	j0, j1 := s/x, s/(x*x)-c/x
	if float64(n) <= besselJForwardLimit(x) || n < 2 {
		return besselForward(n, x, j0, j1, 1, -1)
	}
	var hit besselRef
	refs := besselMiller(x, besselStart(n, x, false), 0, 1, -1, besselCapture(n, &hit))
	return besselNormalise(refs, [2]float64{j0, j1}).apply(hit.v, hit.r)
}

func besselSphYPos(n uint32, x float64) float64 {
	s, c := math.Sin(x), math.Cos(x)
	return besselForward(n, x, -c/x, -c/(x*x)-s/x, 1, -1)
}

func besselSphOrder(n uint32) (uint32, error) {
	if n > MaxBesselOrder {
		return 0, &InvalidInputError{Name: "n", Reason: "|n| must be at most 100000"}
	}
	return n, nil
}

// SphericalBesselJ returns the spherical Bessel function j_n(x).
func SphericalBesselJ[T Float](n uint32, x T) (T, error) {
	m, err := besselSphOrder(n)
	if err != nil {
		return 0, err
	}
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	xf := float64(x)
	return besselFinish[T](besselISign(m, xf) * besselSphJPos(m, math.Abs(xf)))
}

// SphericalBesselY returns the spherical Bessel function y_n(x) for x > 0.
func SphericalBesselY[T Float](n uint32, x T) (T, error) {
	m, err := besselSphOrder(n)
	if err != nil {
		return 0, err
	}
	xf, err := besselOpenPositive(x)
	if err != nil {
		return 0, err
	}
	return besselFinish[T](besselSphYPos(m, xf))
}

// ---- all orders in one call ----

func besselCheckFill[T Float](x T, length int) error {
	if length > MaxBesselOrder+1 {
		return &InvalidInputError{Name: "out", Reason: "at most 100001 orders"}
	}
	return checkFinite("x", x)
}

func besselPut[T Float](slot *T, v float64) error {
	r, err := besselFinish[T](v)
	if err != nil {
		return err
	}
	*slot = r
	return nil
}

func besselFillSeries[T Float](x float64, out []T, alt bool, scale float64) error {
	h := 0.5 * x
	t := dd{1, 0}
	for k := range out {
		if k > 0 {
			t = ddDiv(ddMul(t, dd{h, 0}), float64(k))
		}
		if err := besselPut(&out[k], besselSeries(uint32(k), x, alt, t)*scale); err != nil {
			return err
		}
	}
	return nil
}

func besselFillBackward[T Float](x float64, out []T, from, kref uint32, sign float64, truth [2]float64, post float64) error {
	last := uint32(0)
	if len(out) > 0 {
		last = uint32(len(out) - 1) //nolint:gosec // len(out) is at most 100001, checked by the caller.
	}
	top := besselStart(last, x, sign > 0)
	refs := besselMiller(x, top, kref, 0, sign, func(uint32, float64, int) {})
	nm := besselNormalise(refs, truth)
	var status error
	besselMiller(x, top, kref, 0, sign, func(k uint32, v float64, r int) {
		if k >= from && int(k) < len(out) {
			if err := besselPut(&out[k], nm.apply(v, r)*post); err != nil {
				status = err
			}
		}
	})
	return status
}

func besselNegateOdd[T Float](out []T) {
	for i := 1; i < len(out); i += 2 {
		out[i] = -out[i]
	}
}

// BesselJFill sets out[k] to J_k(x) for every k < len(out).
func BesselJFill[T Float](x T, out []T) error {
	if err := besselCheckFill(x, len(out)); err != nil {
		return err
	}
	xf := float64(x)
	ax := math.Abs(xf)
	if ax <= besselSeriesLimit {
		if err := besselFillSeries(ax, out, true, 1); err != nil {
			return err
		}
	} else {
		j0, _, ok0 := besselJYHankel(0, ax)
		j1, _, ok1 := besselJYHankel(1, ax)
		if !ok0 || !ok1 {
			_, err := besselFinish[T](math.NaN())
			return err
		}
		kf := uint32(math.Floor(besselJForwardLimit(ax)))
		prev, cur := j0, j1
		for k := range out {
			if k >= int(kf)+2 {
				break
			}
			var v float64
			switch k {
			case 0:
				v = j0
			case 1:
				v = j1
			default:
				next := (2*float64(k-1)/ax)*cur - prev
				prev, cur = cur, next
				v = next
			}
			if err := besselPut(&out[k], v); err != nil {
				return err
			}
		}
		if len(out) > 0 && len(out)-1 > int(kf)+1 {
			a := besselForward(kf, ax, j0, j1, 0, -1)
			b := besselForward(kf+1, ax, j0, j1, 0, -1)
			if err := besselFillBackward(ax, out, kf+2, kf, -1, [2]float64{a, b}, 1); err != nil {
				return err
			}
		}
	}
	if xf < 0 {
		besselNegateOdd(out)
	}
	return nil
}

func besselRecurFill[T Float](x float64, out []T, y0, y1, shift, sign, post float64) error {
	prev, cur := y0, y1
	for k := range out {
		var v float64
		switch k {
		case 0:
			v = prev
		case 1:
			v = cur
		default:
			next := ((2*float64(k-1)+shift)/x)*cur + sign*prev
			prev, cur = cur, next
			v = next
		}
		if err := besselPut(&out[k], v*post); err != nil {
			return err
		}
	}
	return nil
}

// BesselYFill sets out[k] to Y_k(x) for x > 0.
func BesselYFill[T Float](x T, out []T) error {
	if err := besselCheckFill(x, len(out)); err != nil {
		return err
	}
	xf, err := besselOpenPositive(x)
	if err != nil {
		return err
	}
	y0, y1, ok := besselY01(xf)
	if !ok {
		_, err := besselFinish[T](math.NaN())
		return err
	}
	return besselRecurFill(xf, out, y0, y1, 0, -1, 1)
}

func besselIFill[T Float](x T, out []T, scaled bool) error {
	if err := besselCheckFill(x, len(out)); err != nil {
		return err
	}
	xf := float64(x)
	ax := math.Abs(xf)
	if ax <= besselSeriesLimit {
		if err := besselFillSeries(ax, out, false, math.Exp(-ax)); err != nil {
			return err
		}
	} else {
		a, ok0 := besselIHankel(0, ax)
		b, ok1 := besselIHankel(1, ax)
		if !ok0 || !ok1 {
			_, err := besselFinish[T](math.NaN())
			return err
		}
		if err := besselFillBackward(ax, out, 0, 0, 1, [2]float64{a, b}, 1); err != nil {
			return err
		}
	}
	if !scaled {
		for i := range out {
			if err := besselPut(&out[i], besselExpUp(float64(out[i]), ax)); err != nil {
				return err
			}
		}
	}
	if xf < 0 {
		besselNegateOdd(out)
	}
	return nil
}

// BesselIFill sets out[k] to I_k(x).
func BesselIFill[T Float](x T, out []T) error { return besselIFill(x, out, false) }

// BesselIeFill sets out[k] to exp(-|x|) I_k(x).
func BesselIeFill[T Float](x T, out []T) error { return besselIFill(x, out, true) }

func besselKFill[T Float](x T, out []T, scaled bool) error {
	if err := besselCheckFill(x, len(out)); err != nil {
		return err
	}
	xf, err := besselOpenPositive(x)
	if err != nil {
		return err
	}
	post := 1.0
	if !scaled {
		post = math.Exp(-xf)
	}
	k0, k1 := besselKScaled01(false, xf), 0.0
	if len(out) > 1 {
		k1 = besselKScaled01(true, xf)
	}
	return besselRecurFill(xf, out, k0, k1, 0, 1, post)
}

// BesselKFill sets out[k] to K_k(x) for x > 0.
func BesselKFill[T Float](x T, out []T) error { return besselKFill(x, out, false) }

// BesselKeFill sets out[k] to exp(x) K_k(x) for x > 0.
func BesselKeFill[T Float](x T, out []T) error { return besselKFill(x, out, true) }
