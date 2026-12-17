package special

import "math"

// Struve functions of order 0 and 1, written from the series definitions.
// Work is done in float64 and the result is rounded to the type.

const (
	struveSeriesLimit = 36.0
	struveLLimit      = 720.0
)

type dd struct{ hi, lo float64 }

func ddQuick(a, b float64) dd {
	s := a + b
	return dd{s, b - (s - a)}
}

func ddTwoSum(a, b float64) dd {
	s := a + b
	v := s - a
	return dd{s, (a - (s - v)) + (b - v)}
}

func ddTwoProd(a, b float64) dd {
	split := func(x float64) (float64, float64) {
		c := float64(134217729.0 * x)
		hi := float64(c - float64(c-x))
		return hi, x - hi
	}
	p := float64(a * b)
	ah, al := split(a)
	bh, bl := split(b)
	e := float64(float64(ah*bh) - p)
	e += float64(ah * bl)
	e += float64(al * bh)
	e += float64(al * bl)
	return dd{p, e}
}

func ddAdd(a, b dd) dd {
	s := ddTwoSum(a.hi, b.hi)
	t := ddTwoSum(a.lo, b.lo)
	s = ddQuick(s.hi, s.lo+t.hi)
	return ddQuick(s.hi, s.lo+t.lo)
}

func ddMul(a, b dd) dd {
	p := ddTwoProd(a.hi, b.hi)
	return ddQuick(p.hi, p.lo+(float64(a.hi*b.lo)+float64(a.lo*b.hi)))
}

func ddDiv(a dd, d float64) dd {
	q1 := a.hi / d
	p := ddTwoProd(q1, d)
	return ddQuick(q1, (((a.hi-p.hi)-p.lo)+a.lo)/d)
}

// struveSeries sums the series with ratio -+x²/((2j+3)(2j+3+2 order)).
func struveSeries(x float64, order int, alt bool) float64 {
	x2 := ddTwoProd(x, x)
	term := dd{1, 0}
	sum := term
	j := 0.0
	for range 4000 {
		d := (2*j + 3) * (2*j + 3 + 2*float64(order))
		term = ddDiv(ddMul(term, x2), d)
		if alt {
			term = dd{-term.hi, -term.lo}
		}
		sum = ddAdd(sum, term)
		if j > x && math.Abs(term.hi) <= 1e-34*math.Abs(sum.hi) {
			break
		}
		j++
	}
	return sum.hi + sum.lo
}

// struveHLarge returns H_order(x) for x > 36.
func struveHLarge(x float64, order int) float64 {
	return struveHLargeY(x, order) + struveHLargeR(x, order)/math.Pi
}

// struveHLargeY returns the Bessel Y part of the large-x expansion.
func struveHLargeY(x float64, order int) float64 {
	mu := 4.0 * float64(order*order)
	p, q, a := 1.0, 0.0, 1.0
	last := math.Inf(1)
	xk := 1.0
	for k := 1; k < 80; k++ {
		odd := float64(2*k - 1)
		a *= (mu - odd*odd) / (float64(k) * 8)
		xk *= x
		t := a / xk
		if math.Abs(t) > last {
			break
		}
		last = math.Abs(t)
		switch k % 4 {
		case 0:
			p += t
		case 1:
			q += t
		case 2:
			p -= t
		default:
			q -= t
		}
		if last < 1e-18 {
			break
		}
	}
	chi := x - float64(order)*(math.Pi/2) - math.Pi/4
	return math.Sqrt(2/(math.Pi*x)) * (p*math.Sin(chi) + q*math.Cos(chi))
}

// struveHLargeR returns the asymptotic remainder series (before the 1/pi factor).
func struveHLargeR(x float64, order int) float64 {
	inv := 2 / x
	g, h := 1.0, -2.0
	pw := 1.0
	if order == 0 {
		pw = inv
	}
	r := 0.0
	prev := math.Inf(1)
	for k := 0; k < 80; k++ {
		t := -g * h * pw
		if order == 0 {
			t = g * g * pw
		}
		if k%2 == 1 {
			t = -t
		}
		if math.Abs(t) > prev {
			break
		}
		prev = math.Abs(t)
		r += t
		if prev < 1e-18*math.Abs(r) {
			break
		}
		h *= float64(k) - 0.5
		g *= float64(k) + 0.5
		pw *= inv * inv
	}
	return r
}

func struveH[T Float](x T, order int) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	xf := float64(x)
	ax := math.Abs(xf)
	var v float64
	switch {
	case ax > struveSeriesLimit:
		v = struveHLarge(ax, order)
	case order == 0:
		v = 2 * ax / math.Pi * struveSeries(ax, 0, true)
	default:
		v = 2 * ax * ax / (3 * math.Pi) * struveSeries(ax, 1, true)
	}
	if order == 0 && xf < 0 {
		v = -v
	}
	return value(T(v))
}

func struveL[T Float](x T, order int) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	xf := float64(x)
	ax := math.Abs(xf)
	if ax > struveLLimit {
		return value(T(math.Inf(1)))
	}
	var v float64
	if order == 0 {
		v = 2 * ax / math.Pi * struveSeries(ax, 0, false)
	} else {
		v = 2 * ax * ax / (3 * math.Pi) * struveSeries(ax, 1, false)
	}
	if order == 0 && xf < 0 {
		v = -v
	}
	return value(T(v))
}

// StruveH0 returns the Struve function H0(x), dimensionless, odd. Errors: InvalidInputError (nonfinite x).
func StruveH0[T Float](x T) (T, error) { return struveH(x, 0) }

// StruveH1 returns the Struve function H1(x), dimensionless, even. Errors: InvalidInputError (nonfinite x).
func StruveH1[T Float](x T) (T, error) { return struveH(x, 1) }

// StruveL0 returns the modified Struve function L0(x), dimensionless, odd. Errors: InvalidInputError (nonfinite x), NoValueError (overflow).
func StruveL0[T Float](x T) (T, error) { return struveL(x, 0) }

// StruveL1 returns the modified Struve function L1(x), dimensionless, even. Errors: InvalidInputError (nonfinite x), NoValueError (overflow).
func StruveL1[T Float](x T) (T, error) { return struveL(x, 1) }
