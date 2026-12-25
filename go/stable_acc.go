package special

import (
	"math"
	"math/big"
)

// Accurate float64 helpers for the stable functions. The Go standard library reduces the argument of
// Sin with too few digits near multiples of pi, and its Pow loses digits for large exponents. These
// helpers use pairs of float64 (double-double) so that the results meet the tolerance of the Rust tests.

type dbl struct{ hi, lo float64 }

func stTwoSum(a, b float64) dbl {
	s := a + b
	bb := s - a
	return dbl{s, (a - (s - bb)) + (b - bb)}
}

func stFast(hi, lo float64) dbl {
	s := hi + lo
	return dbl{s, lo - (s - hi)}
}

func dblAdd(a, b dbl) dbl {
	s := stTwoSum(a.hi, b.hi)
	return stFast(s.hi, s.lo+(a.lo+b.lo))
}

func dblMul(a, b dbl) dbl {
	p := a.hi * b.hi
	e := math.FMA(a.hi, b.hi, -p)
	return stFast(p, e+(a.hi*b.lo+a.lo*b.hi))
}

func dblDivD(a dbl, d float64) dbl {
	q := a.hi / d
	p := q * d
	pe := math.FMA(q, d, -p)
	return stFast(q, (((a.hi-p)-pe)+a.lo)/d)
}

// splitConst splits a decimal constant into n float64 parts whose sum holds about 53 n bits.
func splitConst(text string, n int) []float64 {
	f, ok := new(big.Float).SetPrec(400).SetString(text)
	if !ok {
		panic("bad constant")
	}
	parts := make([]float64, n)
	for i := range parts {
		parts[i], _ = f.Float64()
		f.Sub(f, big.NewFloat(parts[i]))
	}
	return parts
}

var (
	halfPiParts = splitConst("1.57079632679489661923132169163975144209858469968755291048747229615", 3)
	ln2Parts    = splitConst("0.693147180559945309417232121458176568075500134360255254120680009493", 2)
)

func sinAcc(x float64) float64 {
	if math.IsNaN(x) || math.IsInf(x, 0) || math.Abs(x) > 1e6 {
		return math.Sin(x)
	}
	k := math.Round(x / halfPiParts[0])
	s := dbl{x, 0}
	for _, p := range halfPiParts {
		s = dblAdd(s, dblMul(dbl{p, 0}, dbl{-k, 0}))
	}
	sn, cs := math.Sin(s.hi), math.Cos(s.hi)
	sr := sn + cs*s.lo
	cr := cs - sn*s.lo
	switch q := int64(k) & 3; q {
	case 0:
		return sr
	case 1:
		return cr
	case 2:
		return -sr
	}
	return -cr
}

func expDD(t dbl) dbl {
	k := math.Round(t.hi / ln2Parts[0])
	r := dblAdd(t, dblMul(dbl{ln2Parts[0], ln2Parts[1]}, dbl{-k, 0}))
	p := dbl{1, 0}
	for n := 26.0; n >= 1; n-- {
		p = dblAdd(dbl{1, 0}, dblDivD(dblMul(r, p), n))
	}
	if k > 1020 {
		return dbl{math.Ldexp(p.hi, int(k)), 0}
	}
	return dbl{math.Ldexp(p.hi, int(k)), math.Ldexp(p.lo, int(k))}
}

func lnDD(x float64) dbl {
	l := math.Log(x)
	y := dblMul(expDD(dbl{-l, 0}), dbl{x, 0})
	return dblAdd(dbl{l, 0}, dblAdd(y, dbl{-1, 0}))
}

// powm1Acc returns x^y - 1 for finite x != 0 and finite y outside the small-logarithm range.
func powm1Acc(x, y float64) float64 {
	ax := math.Abs(x)
	if ax < 1e-290 || ax > 1e290 || math.Abs(y) > 1e12 {
		return math.Pow(x, y) - 1
	}
	t := dblMul(lnDD(ax), dbl{y, 0})
	if t.hi > 709 || t.hi < -740 {
		return math.Pow(x, y) - 1
	}
	e := expDD(t)
	if x < 0 && math.Mod(y, 2) != 0 {
		e = dbl{-e.hi, -e.lo}
	}
	s := dblAdd(e, dbl{-1, 0})
	return s.hi + s.lo
}
