package special

import "math"

// nRule is the Go form of the Rust NRule: the plain function of n inputs, the open limits and the
// exact gradient from the inputs and the nominal output. It reuses pairRule.combine for the
// variance, the correlation matrix and the near_limit warning.
type nRule struct {
	plain func(v []float64) (float64, error)
	grad  func(v []float64, y float64) []float64
	rule  Rule
}

func (r *nRule) run(x []Measured, corr [][]float64) Result {
	for i, m := range x {
		if err := checkSD(r.rule.name(i), m.StdDev); err != nil {
			return Result{Err: err}
		}
	}
	if corr != nil {
		if len(corr) != len(x) {
			return Result{Err: &BadCorrelationError{Reason: "has the wrong size"}}
		}
		if err := CheckCorrelation(corr); err != nil {
			return Result{Err: err}
		}
	}
	v := make([]float64, len(x))
	for i, m := range x {
		v[i] = m.Value
	}
	y, err := r.plain(v)
	if err != nil {
		return Result{Err: err}
	}
	return (&pairRule{rule: r.rule}).combine(x, corr, y, r.grad(v, y))
}

func (r *nRule) u(x ...Measured) Result { return r.run(x, nil) }

func (r *nRule) propagate(value, stdDev []float64, corr [][]float64) Result {
	n := len(r.rule.Names)
	if len(value) != n || len(stdDev) != n {
		return Result{Err: &InvalidInputError{Name: r.rule.name(0), Reason: "expected exactly the right number of values and std_dev"}}
	}
	x := make([]Measured, n)
	for i := range x {
		x[i] = Measured{value[i], stdDev[i]}
	}
	return r.run(x, corr)
}

func lift3[T Float](f func(a, b, c T) (T, error)) func(v []float64) (float64, error) {
	return func(v []float64) (float64, error) { y, err := f(T(v[0]), T(v[1]), T(v[2])); return float64(y), err }
}

func lift2v[T Float](f func(a, b T) (T, error)) func(v []float64) (float64, error) {
	return func(v []float64) (float64, error) { y, err := f(T(v[0]), T(v[1])); return float64(y), err }
}

func lgOrNaN(x float64) float64 { return nan0(LnGamma(x)) }

func sameBits(a, b float64) bool { return math.Float64bits(a) == math.Float64bits(b) }

// ---- gamma density and the derivative of P(a, x) in a ----

func gammaDensity(a, x float64) float64 {
	if x == 0 {
		switch {
		case a < 1:
			return math.Inf(1)
		case a-1 == 0:
			return 1
		}
		return 0
	}
	return math.Exp((a-1)*math.Log(x) - x - lnGammaCore(a))
}

type dual1 struct{ v, d float64 }

func (p dual1) add(o dual1) dual1     { return dual1{p.v + o.v, p.d + o.d} }
func (p dual1) mul(o dual1) dual1     { return dual1{p.v * o.v, p.d*o.v + p.v*o.d} }
func (p dual1) scale(k float64) dual1 { return dual1{p.v * k, p.d * k} }

// gammaPDa is the exact derivative of P(a, x) with respect to a: the series for x < a+1, otherwise
// the continued fraction, each carried with a dual number.
func gammaPDa(a, x float64) float64 {
	if x == 0 {
		return 0
	}
	if x >= a+1 {
		return gammaPDaFraction(a, x)
	}
	return gammaPDaSeries(a, x)
}

func gammaPDaFraction(a, x float64) float64 {
	lx := math.Log(x)
	{
		pre := math.Exp(a*lx - x - lnGammaCore(a))
		dpre := pre * (lx - psiOrNaN(a))
		b0 := dual1{x + 1 - a, -1}
		aPrev, aCur := dual1{1, 0}, b0
		bPrev, bCur := dual1{0, 0}, dual1{1, 0}
		f := aCur.v / bCur.v
		df := aCur.d / bCur.v
		for j := 1; j < 200000; j++ {
			jf := float64(j)
			num := dual1{-jf * (jf - a), jf}
			den := dual1{x + 2*jf + 1 - a, -1}
			aNext := den.mul(aCur).add(num.mul(aPrev))
			bNext := den.mul(bCur).add(num.mul(bPrev))
			aPrev, bPrev, aCur, bCur = aCur, bCur, aNext, bNext
			scale := 1 / math.Max(math.Abs(bCur.v), 0x1p-1022)
			if math.IsNaN(scale) || math.IsInf(scale, 0) {
				return math.NaN()
			}
			if math.Abs(bCur.v) > 1e150 || math.Abs(bCur.v) < 1e-150 {
				aPrev, bPrev, aCur, bCur = aPrev.scale(scale), bPrev.scale(scale), aCur.scale(scale), bCur.scale(scale)
			}
			fNew := aCur.v / bCur.v
			dfNew := (aCur.d - fNew*bCur.d) / bCur.v
			done := math.Abs(fNew-f) <= 1e-17*math.Abs(fNew) &&
				math.Abs(dfNew-df) <= 1e-15*math.Max(math.Abs(dfNew), math.Abs(fNew))
			f, df = fNew, dfNew
			if done {
				break
			}
		}
		dq := dpre/f - pre*df/(f*f)
		return -dq
	}
}

func gammaPDaSeries(a, x float64) float64 {
	lx := math.Log(x)
	pre := math.Exp(a*lx - x - lnGammaCore(a+1))
	dpre := pre * (lx - psiOrNaN(a+1))
	t := dual1{1, 0}
	s := t
	for n := 1; n <= 200000; n++ {
		den := a + float64(n)
		t = dual1{t.v * x / den, t.d*x/den - t.v*x/(den*den)}
		s = s.add(t)
		if t.v <= s.v*1e-17 && math.Abs(t.d) <= s.v*1e-16 {
			break
		}
	}
	return dpre*s.v + pre*s.d
}

// ---- beta density and the derivatives of I_x(a, b) in a and b ----

func lnB(a, b float64) float64 { return lgOrNaN(a) + lgOrNaN(b) - lgOrNaN(a+b) }

func betaDensity(a, b, x, xc float64) float64 {
	if x <= 0 {
		switch {
		case a < 1:
			return math.Inf(1)
		case sameBits(a, 1):
			return b
		}
		return 0
	}
	if xc <= 0 {
		switch {
		case b < 1:
			return math.Inf(1)
		case sameBits(b, 1):
			return a
		}
		return 0
	}
	return math.Exp((a-1)*math.Log(x) + (b-1)*math.Log(xc) - lnB(a, b))
}

type dual2 struct {
	v float64
	d [2]float64
}

func d2var(v float64, i int) dual2 {
	r := dual2{v: v}
	r.d[i] = 1
	return r
}
func d2cst(v float64) dual2 { return dual2{v: v} }
func (p dual2) lift(v, slope float64) dual2 {
	return dual2{v, [2]float64{slope * p.d[0], slope * p.d[1]}}
}
func (p dual2) ln() dual2  { return p.lift(math.Log(p.v), 1/p.v) }
func (p dual2) exp() dual2 { e := math.Exp(p.v); return p.lift(e, e) }
func (p dual2) add(o dual2) dual2 {
	return dual2{p.v + o.v, [2]float64{p.d[0] + o.d[0], p.d[1] + o.d[1]}}
}

func (p dual2) sub(o dual2) dual2 {
	return dual2{p.v - o.v, [2]float64{p.d[0] - o.d[0], p.d[1] - o.d[1]}}
}

func (p dual2) mul(o dual2) dual2 {
	return dual2{p.v * o.v, [2]float64{p.d[0]*o.v + p.v*o.d[0], p.d[1]*o.v + p.v*o.d[1]}}
}

func (p dual2) div(o dual2) dual2 {
	q := p.v / o.v
	return dual2{q, [2]float64{(p.d[0] - q*o.d[0]) / o.v, (p.d[1] - q*o.d[1]) / o.v}}
}

// betaIncAB is the derivative of I_x(a, b) with respect to a and b (xc = 1-x), from forward-mode
// derivatives of the continued fraction that the plain call uses.
func betaIncAB(a, b, x, xc float64) [2]float64 {
	if x <= 0 || xc <= 0 {
		return [2]float64{}
	}
	da, db := d2var(a, 0), d2var(b, 1)
	pa, pb, pab := psiOrNaN(a), psiOrNaN(b), psiOrNaN(a+b)
	lnb := dual2{lnB(a, b), [2]float64{pa - pab, pb - pab}}
	swap := x >= (a+1)/(a+b+2)
	var p, q, y, pre dual2
	if swap {
		pre = db.mul(d2cst(math.Log(xc))).add(da.mul(d2cst(math.Log(x)))).sub(lnb).sub(db.ln()).exp()
		p, q, y = db, da, d2cst(xc)
	} else {
		pre = da.mul(d2cst(math.Log(x))).add(db.mul(d2cst(math.Log(xc)))).sub(lnb).sub(da.ln()).exp()
		p, q, y = da, db, d2cst(x)
	}
	one, zero := d2cst(1), d2cst(0)
	terms := 64
	last := math.NaN()
	f := one
	for terms <= 1<<17 {
		g := one
		for j := terms; j >= 1; j-- {
			m := d2cst(float64(j / 2))
			twoM := m.add(m)
			var t dual2
			if j%2 == 1 {
				t = zero.sub(p.add(m).mul(p.add(q).add(m))).mul(y).div(p.add(twoM).mul(p.add(twoM).add(one)))
			} else {
				t = m.mul(q.sub(m)).mul(y).div(p.add(twoM).sub(one).mul(p.add(twoM)))
			}
			g = one.add(t.div(g))
		}
		f = g
		if math.Abs(f.v-last) <= 1e-16*math.Abs(f.v) {
			break
		}
		last = f.v
		terms *= 2
	}
	v := pre.div(f)
	if swap {
		return [2]float64{-v.d[0], -v.d[1]}
	}
	return v.d
}

func fGrad(v []float64) []float64 {
	d1, d2, x := v[0], v[1], v[2]
	a, b := d1/2, d2/2
	s := d1*x + d2
	w, wc := d1*x/s, d2/s
	dens := betaDensity(a, b, w, wc)
	if x <= 0 {
		return []float64{0, 0, dens * d1 / d2}
	}
	ab := betaIncAB(a, b, w, wc)
	s2 := s * s
	return []float64{0.5*ab[0] + dens*x*d2/s2, 0.5*ab[1] - dens*d1*x/s2, dens * d1 * d2 / s2}
}

var (
	inf3   = []float64{math.Inf(1), math.Inf(1), math.Inf(1)}
	ruleAX = Rule{Names: []string{"a", "x"}, Lo: []float64{0, 0}, Hi: inf2}
	ruleAP = Rule{Names: []string{"a", "p"}, Lo: []float64{0, 0}, Hi: []float64{math.Inf(1), 1}}
	ruleAQ = Rule{Names: []string{"a", "q"}, Lo: []float64{0, 0}, Hi: []float64{math.Inf(1), 1}}
	ruleBX = Rule{Names: []string{"a", "b", "x"}, Lo: []float64{0, 0, 0}, Hi: []float64{math.Inf(1), math.Inf(1), 1}}
	ruleBP = Rule{Names: []string{"a", "b", "p"}, Lo: []float64{0, 0, 0}, Hi: []float64{math.Inf(1), math.Inf(1), 1}}

	gammaPRule = nRule{plain: lift2v(GammaP[float64]), rule: ruleAX, grad: func(v []float64, _ float64) []float64 {
		return []float64{gammaPDa(v[0], v[1]), gammaDensity(v[0], v[1])}
	}}
	gammaQRule = nRule{plain: lift2v(GammaQ[float64]), rule: ruleAX, grad: func(v []float64, _ float64) []float64 {
		return []float64{-gammaPDa(v[0], v[1]), -gammaDensity(v[0], v[1])}
	}}
	gammaPInvRule = nRule{plain: lift2v(GammaPInv[float64]), rule: ruleAP, grad: func(v []float64, x float64) []float64 { return gammaInvGrad(1, v, x) }}
	gammaQInvRule = nRule{plain: lift2v(GammaQInv[float64]), rule: ruleAQ, grad: func(v []float64, x float64) []float64 { return gammaInvGrad(-1, v, x) }}

	betaIncRule = nRule{plain: lift3(BetaInc[float64]), rule: ruleBX, grad: func(v []float64, _ float64) []float64 {
		ab := betaIncAB(v[0], v[1], v[2], 1-v[2])
		return []float64{ab[0], ab[1], betaDensity(v[0], v[1], v[2], 1-v[2])}
	}}
	betaIncCRule = nRule{plain: lift3(BetaIncC[float64]), rule: ruleBX, grad: func(v []float64, _ float64) []float64 {
		ab := betaIncAB(v[0], v[1], v[2], 1-v[2])
		return []float64{-ab[0], -ab[1], -betaDensity(v[0], v[1], v[2], 1-v[2])}
	}}
	betaIncInvRule = nRule{plain: lift3(BetaIncInv[float64]), rule: ruleBP, grad: func(v []float64, x float64) []float64 {
		a, b := v[0], v[1]
		xc := 1 - x
		dens := betaDensity(a, b, x, xc)
		if math.IsInf(dens, 0) {
			return []float64{0, 0, 0}
		}
		if dens <= 0 || math.IsNaN(dens) {
			return []float64{math.Inf(1), math.Inf(1), math.Inf(1)}
		}
		ab := betaIncAB(a, b, x, xc)
		return []float64{-ab[0] / dens, -ab[1] / dens, 1 / dens}
	}}
	studentTRule = nRule{plain: lift2v(StudentTCdf[float64]), rule: Rule{Names: []string{"df", "t"}, Lo: []float64{0, math.Inf(-1)}, Hi: inf2}, grad: func(v []float64, _ float64) []float64 {
		df, t := v[0], v[1]
		h := (df + 1) / 2
		pdf := math.Exp(lgOrNaN(h) - lgOrNaN(df/2) - 0.5*math.Log(df*math.Pi) - h*math.Log1p(t*t/df))
		if sameBits(math.Abs(t), 0) {
			return []float64{0, pdf}
		}
		den := df + t*t
		z, zc := df/den, t*t/den
		da := betaIncAB(df/2, 0.5, z, zc)[0]
		dens := betaDensity(df/2, 0.5, z, zc)
		di := 0.5*da + dens*(t*t)/(den*den)
		s := 0.5
		if t > 0 {
			s = -0.5
		}
		return []float64{s * di, pdf}
	}}
	fCdfRule = nRule{plain: lift3(FCdf[float64]), rule: Rule{Names: []string{"d1", "d2", "x"}, Lo: []float64{0, 0, 0}, Hi: inf3}, grad: func(v []float64, _ float64) []float64 { return fGrad(v) }}
)

func gammaInvGrad(sign float64, v []float64, x float64) []float64 {
	dens := gammaDensity(v[0], x)
	if math.IsInf(dens, 0) {
		return []float64{0, 0}
	}
	if dens <= 0 || math.IsNaN(dens) {
		return []float64{math.Inf(1), math.Inf(1)}
	}
	return []float64{-gammaPDa(v[0], x) / dens, sign / dens}
}

// GammaPU is GammaP for measured inputs: the plain value and its standard deviation.
func GammaPU(a, x Measured) Result { return gammaPRule.u(a, x) }

// GammaPPropagate is GammaP for slices of values and standard deviations, with an optional correlation.
func GammaPPropagate(value, stdDev []float64, corr [][]float64) Result {
	return gammaPRule.propagate(value, stdDev, corr)
}

// GammaQU is GammaQ for measured inputs.
func GammaQU(a, x Measured) Result { return gammaQRule.u(a, x) }

// GammaQPropagate is GammaQ for slices of values and standard deviations.
func GammaQPropagate(value, stdDev []float64, corr [][]float64) Result {
	return gammaQRule.propagate(value, stdDev, corr)
}

// GammaPInvU is GammaPInv for measured inputs.
func GammaPInvU(a, p Measured) Result { return gammaPInvRule.u(a, p) }

// GammaPInvPropagate is GammaPInv for slices of values and standard deviations.
func GammaPInvPropagate(value, stdDev []float64, corr [][]float64) Result {
	return gammaPInvRule.propagate(value, stdDev, corr)
}

// GammaQInvU is GammaQInv for measured inputs.
func GammaQInvU(a, q Measured) Result { return gammaQInvRule.u(a, q) }

// GammaQInvPropagate is GammaQInv for slices of values and standard deviations.
func GammaQInvPropagate(value, stdDev []float64, corr [][]float64) Result {
	return gammaQInvRule.propagate(value, stdDev, corr)
}

// BetaIncU is BetaInc for measured inputs.
func BetaIncU(a, b, x Measured) Result { return betaIncRule.u(a, b, x) }

// BetaIncPropagate is BetaInc for slices of values and standard deviations.
func BetaIncPropagate(value, stdDev []float64, corr [][]float64) Result {
	return betaIncRule.propagate(value, stdDev, corr)
}

// BetaIncCU is BetaIncC for measured inputs.
func BetaIncCU(a, b, x Measured) Result { return betaIncCRule.u(a, b, x) }

// BetaIncCPropagate is BetaIncC for slices of values and standard deviations.
func BetaIncCPropagate(value, stdDev []float64, corr [][]float64) Result {
	return betaIncCRule.propagate(value, stdDev, corr)
}

// BetaIncInvU is BetaIncInv for measured inputs.
func BetaIncInvU(a, b, p Measured) Result { return betaIncInvRule.u(a, b, p) }

// BetaIncInvPropagate is BetaIncInv for slices of values and standard deviations.
func BetaIncInvPropagate(value, stdDev []float64, corr [][]float64) Result {
	return betaIncInvRule.propagate(value, stdDev, corr)
}

// StudentTCdfU is StudentTCdf for measured inputs.
func StudentTCdfU(df, t Measured) Result { return studentTRule.u(df, t) }

// StudentTCdfPropagate is StudentTCdf for slices of values and standard deviations.
func StudentTCdfPropagate(value, stdDev []float64, corr [][]float64) Result {
	return studentTRule.propagate(value, stdDev, corr)
}

// FCdfU is FCdf for measured inputs.
func FCdfU(d1, d2, x Measured) Result { return fCdfRule.u(d1, d2, x) }

// FCdfPropagate is FCdf for slices of values and standard deviations.
func FCdfPropagate(value, stdDev []float64, corr [][]float64) Result {
	return fCdfRule.propagate(value, stdDev, corr)
}
