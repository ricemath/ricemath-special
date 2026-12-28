package special

// Riemann zeta and Hurwitz zeta of complex argument, the Hardy function, the zeros of zeta on the critical
// line, Stieltjes constants and Dirichlet L-functions. This is a translation of the Rust module
// src/zeta_complex/mod.rs. The method constants are in zeta_complex_consts.go. A complex result is a
// Complex[T]. The work is done in float64 and rounded to T.

import "math"

type zc = [2]float64

const (
	zcMaxImS       = 1.0e4
	zcMaxT         = 1.0e6
	zcMaxReS       = 200.0
	zcMaxImL       = 1.0e3
	zcMaxReL       = 100.0
	zcRSFrom       = 1.0e4
	zcThetaFrom    = 50.0
	zcMaxZero      = 10000
	zcMaxGram      = 10001
	zcMaxStieltjes = 20
)

func zcIsValue(a, b float64) bool { return math.Abs(a-b) < 0x1p-1022 }

func zcMul(a, b zc) zc { return zc{a[0]*b[0] - a[1]*b[1], a[0]*b[1] + a[1]*b[0]} }

func zcDiv(a, b zc) zc {
	d := b[0]*b[0] + b[1]*b[1]
	return zc{(a[0]*b[0] + a[1]*b[1]) / d, (a[1]*b[0] - a[0]*b[1]) / d}
}

func zcExp(a zc) zc {
	m := math.Exp(a[0])
	return zc{m * math.Cos(a[1]), m * math.Sin(a[1])}
}

func zcLog(a zc) zc { return zc{0.5 * math.Log(a[0]*a[0]+a[1]*a[1]), math.Atan2(a[1], a[0])} }

func zcPair[T Float](c zc) (Complex[T], error) {
	r := Complex[T]{Re: T(c[0]), Im: T(c[1])}
	if isFinite(r.Re) && isFinite(r.Im) {
		return r, nil
	}
	return Complex[T]{}, &NoValueError{Reason: "the result is not a finite value of the type"}
}

func zcScalar[T Float](v float64) (T, error) { return value(T(v)) }

// zcHurwitzEM is the Euler-Maclaurin sum of the Hurwitz zeta function for Re s >= 0, a > 0, s != 1.
func zcHurwitzEM(s zc, a float64) zc {
	mag := math.Hypot(s[0], s[1])
	n := math.Max(10, math.Ceil(0.8*mag))
	var sum zc
	for k := 0.0; k < n; k++ {
		l := math.Log(k + a)
		m := math.Exp(-s[0] * l)
		ph := -s[1] * l
		sum[0] += m * math.Cos(ph)
		sum[1] += m * math.Sin(ph)
	}
	x := n + a
	lx := math.Log(x)
	m := math.Exp(-s[0] * lx)
	xs := zc{m * math.Cos(s[1]*lx), -m * math.Sin(s[1]*lx)}
	t1 := zcDiv(zc{xs[0] * x, xs[1] * x}, zc{s[0] - 1, s[1]})
	sum[0] += t1[0] + 0.5*xs[0]
	sum[1] += t1[1] + 0.5*xs[1]
	w := zc{xs[0] / x, xs[1] / x}
	inv2 := 1 / (x * x)
	p := s
	k := 0.0
	for _, c := range zcEmC {
		k++
		t := zcMul(p, w)
		sum[0] += c * t[0]
		sum[1] += c * t[1]
		f1 := zc{s[0] + 2*k - 1, s[1]}
		f2 := zc{s[0] + 2*k, s[1]}
		p = zcMul(p, zcMul(f1, f2))
		w = zc{w[0] * inv2, w[1] * inv2}
	}
	return sum
}

// zcLnGamma is ln Gamma(z) for Re z > 0, the imaginary part continuous in Im z.
func zcLnGamma(zr, zi float64) zc {
	sr, si := 0.0, 0.0
	x := zr
	for x < 20 {
		sr += 0.5 * math.Log(x*x+zi*zi)
		si += math.Atan2(zi, x)
		x++
	}
	z := zc{x, zi}
	lz := zcLog(z)
	r := zcMul(zc{z[0] - 0.5, z[1]}, lz)
	r[0] += -z[0] + 0.5*math.Log(2*math.Pi)
	r[1] += -z[1]
	inv := zcDiv(zc{1, 0}, z)
	inv2 := zcMul(inv, inv)
	pw := inv
	for _, c := range zcStirling {
		r[0] += c * pw[0]
		r[1] += c * pw[1]
		pw = zcMul(pw, inv2)
	}
	return zc{r[0] - sr, r[1] - si}
}

// zcLnSin is ln sin(w) modulo 2 pi i.
func zcLnSin(w zc) zc {
	if w[1] < 0 {
		r := zcLnSin(zc{-w[0], -w[1]})
		return zc{r[0], r[1] + math.Pi}
	}
	e := zcExp(zc{-2 * w[1], 2 * w[0]})
	l := zcLog(zc{1 - e[0], -e[1]})
	return zc{w[1] - math.Ln2 + l[0], -w[0] + 0.5*math.Pi + l[1]}
}

func zcZeta(s zc) zc {
	if s[0] >= 0 {
		return zcHurwitzEM(s, 1)
	}
	oneS := zc{1 - s[0], -s[1]}
	g := zcLnGamma(oneS[0], oneS[1])
	sn := zcLnSin(zc{0.5 * math.Pi * s[0], 0.5 * math.Pi * s[1]})
	lnPi := math.Log(math.Pi)
	l := zc{s[0]*math.Ln2 + (s[0]-1)*lnPi + sn[0] + g[0], s[1]*math.Ln2 + s[1]*lnPi + sn[1] + g[1]}
	return zcMul(zcExp(l), zcHurwitzEM(oneS, 1))
}

func zcCheckS(re, im float64) error {
	if math.Abs(re) > zcMaxReS {
		return &InvalidInputError{Name: "re", Reason: "must satisfy |re| <= 200 (the measured range)"}
	}
	if math.Abs(im) > zcMaxImS {
		return &InvalidInputError{Name: "im", Reason: "must satisfy |im| <= 10000 (the measured range)"}
	}
	if zcIsValue(re, 1) && zcIsValue(im, 0) {
		return &NoValueError{Reason: "zeta has a pole at s = 1"}
	}
	return nil
}

// ZetaComplex returns the Riemann zeta function of s = re + i im, dimensionless. It is valid for |re| <= 200
// and |im| <= 10^4. Negative even integers give exactly 0. InvalidInputError names a nonfinite or
// out-of-range argument; NoValueError reports the pole at s = 1 and an overflow.
func ZetaComplex[T Float](re, im T) (Complex[T], error) {
	if err := checkFinite("re", re); err != nil {
		return Complex[T]{}, err
	}
	if err := checkFinite("im", im); err != nil {
		return Complex[T]{}, err
	}
	r, i := float64(re), float64(im)
	if err := zcCheckS(r, i); err != nil {
		return Complex[T]{}, err
	}
	if i == 0 && r < 0 && zcIsValue(r, math.Floor(r)) && math.Mod(r, 2) == 0 {
		return zcPair[T](zc{})
	}
	return zcPair[T](zcZeta(zc{r, i}))
}

// HurwitzZetaComplex returns the sum of (n + a)^-s over n >= 0 for complex s and real a, continued
// analytically. It is valid for 0 <= re <= 200, |im| <= 10^4 and 0 < a <= 1000. InvalidInputError names
// an argument outside the range; NoValueError reports the pole at s = 1.
func HurwitzZetaComplex[T Float](re, im, a T) (Complex[T], error) {
	for _, c := range []struct {
		n string
		v T
	}{{"re", re}, {"im", im}, {"a", a}} {
		if err := checkFinite(c.n, c.v); err != nil {
			return Complex[T]{}, err
		}
	}
	r, i, q := float64(re), float64(im), float64(a)
	if q <= 0 || q > 1000 {
		return Complex[T]{}, &InvalidInputError{Name: "a", Reason: "must satisfy 0 < a <= 1000"}
	}
	if r < 0 {
		return Complex[T]{}, &InvalidInputError{Name: "re", Reason: "must be at least 0"}
	}
	if err := zcCheckS(r, i); err != nil {
		return Complex[T]{}, err
	}
	return zcPair[T](zcHurwitzEM(zc{r, i}, q))
}

func zcTheta(t float64) float64 {
	if t < 0 {
		return -zcTheta(-t)
	}
	if t >= zcThetaFrom {
		t2 := t * t
		return 0.5*t*math.Log(t/(2*math.Pi)) - 0.5*t - math.Pi/8 +
			1/(48*t) + 7/(5760*t2*t) + 31/(80640*t2*t2*t)
	}
	return zcLnGamma(0.25, 0.5*t)[1] - 0.5*t*math.Log(math.Pi)
}

func zcCheckT(t float64) error {
	if math.Abs(t) > zcMaxT {
		return &InvalidInputError{Name: "t", Reason: "must satisfy |t| <= 1e6 (the measured range)"}
	}
	return nil
}

// RiemannSiegelTheta returns theta(t) = Im ln Gamma(1/4 + i t/2) - (t/2) ln pi in radians, for |t| <= 10^6.
// InvalidInputError names a nonfinite t or |t| > 10^6.
func RiemannSiegelTheta[T Float](t T) (T, error) {
	if err := checkFinite("t", t); err != nil {
		return 0, err
	}
	if err := zcCheckT(float64(t)); err != nil {
		return 0, err
	}
	return zcScalar[T](zcTheta(float64(t)))
}

// zcPsiDeriv is the d-th derivative of Psi at p from the Taylor series about p = 1/2.
func zcPsiDeriv(p float64, d int) float64 {
	u := p - 0.5
	acc := 0.0
	for n := len(zcPsi) - 1; n >= d; n-- {
		ff := 1.0
		m := float64(n)
		for j := 0; j < d; j++ {
			ff *= m
			m--
		}
		acc = acc*u + zcPsi[n]*ff
	}
	return acc
}

func zcRiemannSiegelZ(t float64) float64 {
	bigT := t / (2 * math.Pi)
	a := math.Sqrt(bigT)
	nMax := math.Floor(a)
	p := a - nMax
	th := zcTheta(t)
	sum := 0.0
	for n := 1.0; n <= nMax; n++ {
		sum += math.Exp(-0.5*math.Log(n)) * math.Cos(th-t*math.Log(n))
	}
	pi2 := math.Pi * math.Pi
	c0 := zcPsiDeriv(p, 0)
	c1 := -zcPsiDeriv(p, 3) / (96 * pi2)
	c2 := zcPsiDeriv(p, 2)/(64*pi2) + zcPsiDeriv(p, 6)/(18432*pi2*pi2)
	sign := -1.0
	if math.Mod(nMax, 2) > 0.5 {
		sign = 1
	}
	r := sign * math.Pow(bigT, -0.25) * (c0 + c1/a + c2/bigT)
	return 2*sum + r
}

func zcHardy(t float64) float64 {
	t = math.Abs(t)
	if t >= zcRSFrom {
		return zcRiemannSiegelZ(t)
	}
	z := zcZeta(zc{0.5, t})
	th := zcTheta(t)
	return math.Cos(th)*z[0] - math.Sin(th)*z[1]
}

// HardyZ returns Z(t) = Re(exp(i theta(t)) zeta(1/2 + i t)), real and even in t, for |t| <= 10^6. Below
// t = 10^4 it uses the Euler-Maclaurin sum, above it the Riemann-Siegel sum. InvalidInputError names a
// nonfinite t or |t| > 10^6.
func HardyZ[T Float](t T) (T, error) {
	if err := checkFinite("t", t); err != nil {
		return 0, err
	}
	if err := zcCheckT(float64(t)); err != nil {
		return 0, err
	}
	return zcScalar[T](zcHardy(float64(t)))
}

func zcGram(n int) float64 {
	target := float64(n) * math.Pi
	lo, hi := 7.0, 20.0
	for zcTheta(hi) < target {
		hi *= 1.5
	}
	t := hi
	for iter := 0; iter < 200; iter++ {
		f := zcTheta(t) - target
		if f > 0 {
			hi = t
		} else {
			lo = t
		}
		h := 1e-4 * t
		d := (zcTheta(t+h) - zcTheta(t-h)) / (2 * h)
		tn := t - f/d
		if !(tn > lo && tn < hi) {
			tn = lo + (hi-lo)/2
		}
		done := math.Abs(tn-t) <= 4e-16*t || hi-lo <= 4e-16*t
		t = tn
		if done {
			break
		}
	}
	return t
}

// GramPoint returns the Gram point g_n, the solution of theta(t) = n pi with t > 6.3, in radians of
// 1/2 + i t. It needs -1 <= n <= 10001; InvalidInputError names n otherwise.
func GramPoint[T Float](n int) (T, error) {
	if n < -1 || n > zcMaxGram {
		return 0, &InvalidInputError{Name: "n", Reason: "must satisfy -1 <= n <= 10001"}
	}
	return zcScalar[T](zcGram(n))
}

func zcGoodGram(m int) (good bool, gram float64) {
	g := zcGram(m)
	z := zcHardy(g)
	if m%2 == 0 {
		return z > 0, g
	}
	return z < 0, g
}

// zcRefine is the Illinois refinement of a sign change of Z in [l, r].
func zcRefine(l, r float64) float64 {
	fl, fr := zcHardy(l), zcHardy(r)
	side := 0
	for iter := 0; iter < 100; iter++ {
		m := (l*fr - r*fl) / (fr - fl)
		fm := zcHardy(m)
		if fm == 0 || r-l <= 2e-15*r {
			return m
		}
		if fm*fr > 0 {
			r, fr = m, fm
			if side == -1 {
				fl *= 0.5
			}
			side = -1
		} else {
			l, fl = m, fm
			if side == 1 {
				fr *= 0.5
			}
			side = 1
		}
		if r-l <= 2e-15*r {
			return l + (r-l)/2
		}
	}
	return l + (r-l)/2
}

// zcScanBlock finds the k-th (from 1) sign change of Z in [lo, hi] when there are exactly want of them.
func zcScanBlock(lo, hi float64, want, k int) (zLo, zHi float64, found bool) {
	for _, perUnit := range []int{16, 128, 1024} {
		m := perUnit * want
		h := (hi - lo) / float64(m)
		count := 0
		var fl, fr float64
		found := false
		x0 := lo
		z0 := zcHardy(x0)
		for i := 1; i <= m; i++ {
			x1 := hi
			if i != m {
				x1 = lo + h*float64(i)
			}
			z1 := zcHardy(x1)
			if z0*z1 < 0 {
				count++
				if count == k {
					fl, fr, found = x0, x1, true
				}
			}
			x0, z0 = x1, z1
		}
		if count == want {
			return fl, fr, found
		}
		if count > want {
			return 0, 0, false
		}
	}
	return 0, 0, false
}

// ZetaZero returns the imaginary part t of the n-th non-trivial zero 1/2 + i t of zeta, for 1 <= n <= 10000.
// InvalidInputError names n out of range. NoConvergenceError reports a Gram block whose count of sign
// changes does not agree with n; it never returns a wrong index.
func ZetaZero[T Float](n int) (T, error) {
	if n < 1 || n > zcMaxZero {
		return 0, &InvalidInputError{Name: "n", Reason: "must satisfy 1 <= n <= 10000"}
	}
	a := n - 2
	ga := zcGram(a)
	for a > -1 {
		if ok, _ := zcGoodGram(a); ok {
			break
		}
		a--
		ga = zcGram(a)
	}
	b := n - 1
	var gb float64
	for {
		ok, g := zcGoodGram(b)
		gb = g
		if ok || b >= zcMaxGram {
			break
		}
		b++
	}
	want, k := b-a, n-a-1
	bad := &NoConvergenceError{Reason: "the sign changes of Z in the Gram block do not agree with n"}
	if b > zcMaxGram || k > want {
		return 0, bad
	}
	l, r, ok := zcScanBlock(ga, gb, want, k)
	if !ok {
		return 0, bad
	}
	return zcScalar[T](zcRefine(l, r))
}

// StieltjesGamma returns the Stieltjes constant gamma_k of the Laurent series of zeta at s = 1, for
// 0 <= k <= 20. gamma_0 is the Euler-Mascheroni constant. InvalidInputError names k out of range.
func StieltjesGamma[T Float](k int) (T, error) {
	if k < 0 || k > zcMaxStieltjes {
		return 0, &InvalidInputError{Name: "k", Reason: "must satisfy 0 <= k <= 20"}
	}
	return T(zcStieltjes[k]), nil
}

type zcPart struct{ p, e, pe, g, n uint32 }

// DirichletCharacter is the Dirichlet character chi_q(., n) with the label of Conrey. It holds no
// allocation: at most four prime-power parts.
type DirichletCharacter struct {
	q, n  uint32
	parts [4]zcPart
	count int
	den   uint64
}

func zcGcd(a, b uint64) uint64 {
	for b != 0 {
		a, b = b, a%b
	}
	return a
}

func zcLcm(a, b uint64) uint64 { return a / zcGcd(a, b) * b }

func zcPowMod(g, e, md uint64) uint64 {
	r, b := uint64(1), g%md
	for ; e > 0; e >>= 1 {
		if e&1 == 1 {
			r = r * b % md
		}
		b = b * b % md
	}
	return r
}

// zcPrimitiveRoot is the smallest g that is a primitive root modulo p^2 (so of every power of odd p).
func zcPrimitiveRoot(p uint32) uint32 {
	p64 := uint64(p)
	for g := uint64(2); g < p64*p64; g++ {
		if g%p64 == 0 {
			continue
		}
		ok := true
		for d := uint64(2); d < p64 && ok; d++ {
			if (p64-1)%d == 0 && zcPowMod(g, (p64-1)/d, p64) == 1 {
				ok = false
			}
		}
		if ok && zcPowMod(g, p64-1, p64*p64) != 1 {
			return uint32(g)
		}
	}
	return 2
}

// NewDirichletCharacter returns the character chi_q(., n) of Conrey for 1 <= q <= 1000, n >= 1 and
// gcd(n, q) = 1. n is taken modulo q. InvalidInputError names q or n otherwise.
func NewDirichletCharacter(q, n uint32) (DirichletCharacter, error) {
	if q == 0 || q > 1000 {
		return DirichletCharacter{}, &InvalidInputError{Name: "q", Reason: "must satisfy 1 <= q <= 1000"}
	}
	if n == 0 || zcGcd(uint64(n), uint64(q)) != 1 {
		return DirichletCharacter{}, &InvalidInputError{Name: "n", Reason: "must satisfy n >= 1 and gcd(n, q) = 1"}
	}
	c := DirichletCharacter{q: q, n: n % q, den: 1}
	for i := range c.parts {
		c.parts[i] = zcPart{p: 1, pe: 1}
	}
	rest := q
	for p := uint32(2); rest > 1; p++ {
		if rest%p != 0 {
			continue
		}
		e, pe := uint32(0), uint32(1)
		for rest%p == 0 {
			rest /= p
			e++
			pe *= p
		}
		g := uint32(0)
		if p != 2 {
			g = zcPrimitiveRoot(p)
		}
		c.parts[c.count] = zcPart{p: p, e: e, pe: pe, g: g, n: n % pe}
		var d uint64
		switch {
		case p == 2 && e == 1:
			d = 1
		case p == 2 && e == 2:
			d = 2
		case p == 2:
			d = uint64(1) << (e - 2)
		default:
			d = uint64(pe / p * (p - 1))
		}
		c.den = zcLcm(c.den, d)
		c.count++
	}
	return c, nil
}

// zcSplit2 returns (delta, a) with x = (-1)^delta 5^a modulo 2^e.
func zcSplit2(x, e, pe uint32) (first, second uint32) {
	for delta := uint32(0); delta < 2; delta++ {
		y := x
		if delta == 1 {
			y = pe - x
		}
		v := uint32(1)
		for a := uint32(0); a < uint32(1)<<(e-2); a++ {
			if v == y {
				return delta, a
			}
			v = v * 5 % pe
		}
	}
	return 0, 0
}

// zcDlog is the discrete logarithm of x to the base g modulo pe.
func zcDlog(x, g, pe, phi uint32) uint32 {
	v := uint32(1)
	for k := uint32(0); k < phi; k++ {
		if v == x%pe {
			return k
		}
		v = v * g % pe
	}
	return 0
}

// phase returns the numerator of the phase of chi(m) over c.den (in turns), and false for gcd(m, q) > 1.
func (c DirichletCharacter) phase(m uint32) (uint64, bool) {
	if zcGcd(uint64(m), uint64(c.q)) != 1 {
		return 0, false
	}
	num := uint64(0)
	for _, part := range c.parts[:c.count] {
		mi := m % part.pe
		if part.p == 2 {
			if part.e == 2 && mi == 3 && part.n == 3 {
				num += c.den / 2
			} else if part.e >= 3 {
				da, a := zcSplit2(mi, part.e, part.pe)
				db, b := zcSplit2(part.n, part.e, part.pe)
				m2 := uint64(1) << (part.e - 2)
				if da == 1 && db == 1 {
					num += c.den / 2
				}
				num += uint64(a) * uint64(b) % m2 * (c.den / m2)
			}
		} else {
			phi := part.pe / part.p * (part.p - 1)
			a := zcDlog(mi, part.g, part.pe, phi)
			b := zcDlog(part.n, part.g, part.pe, phi)
			num += uint64(a) * uint64(b) % uint64(phi) * (c.den / uint64(phi))
		}
	}
	return num % c.den, true
}

func (c DirichletCharacter) value64(m uint32) zc {
	num, ok := c.phase(m)
	if !ok {
		return zc{}
	}
	if (4*num)%c.den == 0 {
		switch 4 * num / c.den {
		case 0:
			return zc{1, 0}
		case 1:
			return zc{0, 1}
		case 2:
			return zc{-1, 0}
		default:
			return zc{0, -1}
		}
	}
	ang := 2 * math.Pi * float64(num) / float64(c.den)
	return zc{math.Cos(ang), math.Sin(ang)}
}

// DirichletValue returns chi(m) of the character. It is 0 when gcd(m, q) > 1. Values at multiples of a
// quarter turn are exact.
func DirichletValue[T Float](chi DirichletCharacter, m uint32) Complex[T] {
	v := chi.value64(m)
	return Complex[T]{Re: T(v[0]), Im: T(v[1])}
}

// IsPrincipal reports whether the character is the principal character (n = 1).
func (c DirichletCharacter) IsPrincipal() bool { return c.n%c.q == 1%c.q }

// IsEven reports whether chi(-1) = 1. The test is exact.
func (c DirichletCharacter) IsEven() bool {
	num, ok := c.phase(c.q - 1)
	return ok && num == 0
}

// Modulus returns q.
func (c DirichletCharacter) Modulus() uint32 { return c.q }

// Order returns the smallest k with chi^k principal, computed exactly from the prime-power parts.
func (c DirichletCharacter) Order() uint32 {
	ord := uint64(1)
	for _, part := range c.parts[:c.count] {
		var o uint64
		switch {
		case part.p == 2 && part.e == 1:
			o = 1
		case part.p == 2 && part.e == 2:
			o = 1
			if part.n == 3 {
				o = 2
			}
		case part.p == 2:
			d, b := zcSplit2(part.n, part.e, part.pe)
			m2 := uint64(1) << (part.e - 2)
			o = zcLcm(uint64(d)+1, m2/zcGcd(m2, uint64(b)))
		default:
			phi := part.pe / part.p * (part.p - 1)
			b := zcDlog(part.n, part.g, part.pe, phi)
			o = uint64(phi) / zcGcd(uint64(phi), uint64(b))
		}
		ord = zcLcm(ord, o)
	}
	return uint32(ord)
}

// Conductor returns the smallest inducing modulus; it is 1 for the principal character.
func (c DirichletCharacter) Conductor() uint32 {
	for d := uint32(1); d <= c.q; d++ {
		if c.q%d != 0 {
			continue
		}
		trivial := true
		for m := uint32(1); m <= c.q && trivial; m++ {
			if m%d == 1%d {
				if ph, ok := c.phase(m); ok && ph != 0 {
					trivial = false
				}
			}
		}
		if trivial {
			return d
		}
	}
	return c.q
}

// DirichletL returns L(s, chi) for s = re + i im, 0 <= re <= 100 and |im| <= 1000. At s = 1 and a
// character that is not principal it uses the digamma form. InvalidInputError names an argument out of
// range; NoValueError reports the pole at s = 1 for the principal character.
func DirichletL[T Float](re, im T, chi DirichletCharacter) (Complex[T], error) {
	if err := checkFinite("re", re); err != nil {
		return Complex[T]{}, err
	}
	if err := checkFinite("im", im); err != nil {
		return Complex[T]{}, err
	}
	r, i := float64(re), float64(im)
	if !(r >= 0 && r <= zcMaxReL) {
		return Complex[T]{}, &InvalidInputError{Name: "re", Reason: "must satisfy 0 <= re <= 100"}
	}
	if math.Abs(i) > zcMaxImL {
		return Complex[T]{}, &InvalidInputError{Name: "im", Reason: "must satisfy |im| <= 1000"}
	}
	q := float64(chi.q)
	var acc zc
	if zcIsValue(r, 1) && zcIsValue(i, 0) {
		if chi.IsPrincipal() {
			return Complex[T]{}, &NoValueError{Reason: "L(s, chi) has a pole at s = 1 for the principal character"}
		}
		for a := uint32(1); a <= chi.q; a++ {
			c := chi.value64(a)
			if c != (zc{}) {
				d, err := Digamma(float64(a) / q)
				if err != nil {
					d = math.NaN()
				}
				acc[0] -= c[0] * d / q
				acc[1] -= c[1] * d / q
			}
		}
		return zcPair[T](acc)
	}
	for a := uint32(1); a <= chi.q; a++ {
		c := chi.value64(a)
		if c != (zc{}) {
			t := zcMul(c, zcHurwitzEM(zc{r, i}, float64(a)/q))
			acc[0] += t[0]
			acc[1] += t[1]
		}
	}
	lq := math.Log(q)
	f := zc{math.Exp(-r*lq) * math.Cos(i*lq), -math.Exp(-r*lq) * math.Sin(i*lq)}
	return zcPair[T](zcMul(f, acc))
}

func zcStep(t float64) float64 { return 1e-4 * math.Max(1, math.Abs(t)) }

var (
	riemannSiegelThetaRule = unaryRule{plain: lift(RiemannSiegelTheta[float64]), deriv: func(t, _ float64) float64 {
		h := zcStep(t)
		return (zcTheta(t+h) - zcTheta(t-h)) / (2 * h)
	}}
	hardyZRule = unaryRule{plain: lift(HardyZ[float64]), deriv: func(t, _ float64) float64 {
		h := zcStep(t)
		return (zcHardy(t+h) - zcHardy(t-h)) / (2 * h)
	}}
)

// RiemannSiegelThetaU is RiemannSiegelTheta for a measured input: the plain value and its standard
// deviation from a central-difference slope.
func RiemannSiegelThetaU(t Measured) Result { return riemannSiegelThetaRule.u(t) }

// HardyZU is HardyZ for a measured input: the plain value and its standard deviation from a
// central-difference slope.
func HardyZU(t Measured) Result { return hardyZRule.u(t) }
