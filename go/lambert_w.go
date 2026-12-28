package special

import "math"

// Lambert W function of real argument (branches 0 and -1), the Wright omega function, their derivatives and
// the forms of the argument as the distance p = x + 1/e from the branch point. This is a translation of the
// Rust module src/lambert_w.rs: series and Halley's method near the branch point, Halley's method on the
// logarithmic form elsewhere, Newton's method for omega. Work is done in float64.

// 1/e as a double-double pair: the same values as src/lambert_w_consts.rs (TestLambertConstantsMatchRust).
var lambertInvE = [2]float64{0.367_879_441_171_442_33, -1.242_875_367_278_836_3e-17}

const (
	lambertNearW0  = 0.3
	lambertNearWm1 = 0.1
	lambertSteps   = 60
)

// lwLog is the natural logarithm; Go math.Log is wrong for subnormal arguments, so they are scaled first.
func lwLog(x float64) float64 {
	if x > 0 && x < 0x1p-1022 {
		return math.Log(x*0x1p64) - 64*math.Ln2
	}
	return math.Log(x)
}

func lwTwoSum(a, b float64) (sum, errTerm float64) {
	s := a + b
	v := s - a
	return s, (a - (s - v)) + (b - v)
}

func lwDistance(x float64) float64 {
	s, e := lwTwoSum(x, lambertInvE[0])
	return s + (e + lambertInvE[1])
}

func lwFromDistance(p float64) float64 {
	s, e := lwTwoSum(p, -lambertInvE[0])
	return s + (e - lambertInvE[1])
}

func lwS(u float64) float64 {
	if math.Abs(u) < 1 {
		term := u * u / 2
		sum := term
		for k := 3; k < 40; k++ {
			term *= u / float64(k)
			add := float64(k-1) * term
			sum += add
			if math.Abs(add) <= 1e-18*math.Abs(sum) {
				break
			}
		}
		return sum
	}
	return (u-1)*math.Exp(u) + 1
}

func lwBranchU(p float64, upper bool) float64 {
	if p == 0 {
		return 0
	}
	s := math.E * p
	q := math.Sqrt(2 * s)
	if !upper {
		q = -q
	}
	u := q - q*q/3 + 11.0/72.0*q*q*q
	for i := 0; i < lambertSteps; i++ {
		eu := math.Exp(u)
		f := lwS(u) - s
		f1, f2 := u*eu, (u+1)*eu
		step := f / (f1 - 0.5*f*f2/f1)
		u -= step
		if math.Abs(step) <= 4*0x1p-52*math.Abs(u) {
			break
		}
	}
	return u
}

func lwLogForm(target, w float64) float64 {
	for i := 0; i < lambertSteps; i++ {
		g := w + lwLog(math.Abs(w)) - target
		g1, g2 := 1+1/w, -1/(w*w)
		step := g / (g1 - 0.5*g*g2/g1)
		w -= step
		if math.Abs(step) <= 4*0x1p-52*math.Abs(w) {
			break
		}
	}
	return w
}

func lwW0General(x float64) float64 {
	if x == 0 {
		return x
	}
	if x > 3 {
		l1 := lwLog(x)
		l2 := lwLog(l1)
		return lwLogForm(l1, l1-l2+l2/l1)
	}
	var w float64
	if math.Abs(x) < 0.25 {
		w = x - x*x + 1.5*x*x*x
	} else {
		w = lwLog(1 + x)
	}
	for i := 0; i < lambertSteps; i++ {
		ew := math.Exp(w)
		f := w*ew - x
		f1, f2 := ew*(w+1), ew*(w+2)
		step := f / (f1 - 0.5*f*f2/f1)
		w -= step
		if math.Abs(step) <= 4*0x1p-52*math.Abs(w) {
			break
		}
	}
	return w
}

func lwWm1General(x float64) float64 {
	l1 := lwLog(-x)
	l2 := lwLog(-l1)
	return lwLogForm(l1, l1-l2+l2/l1)
}

func lwOmega(x float64) float64 {
	if x > 1 {
		return lwLogForm(x, x-lwLog(x))
	}
	w := math.Exp(x)
	for i := 0; i < lambertSteps; i++ {
		h, l := lwTwoSum(x, -w)
		ex := math.Exp(h) * (1 + l)
		step := (w - ex) / (1 + ex)
		w -= step
		if step == 0 || math.Abs(step) <= 4*0x1p-52*math.Abs(w) {
			break
		}
	}
	return w
}

type lwSol struct {
	w, u float64
	near bool
}

func lwSol0(x, p float64) lwSol {
	if p < lambertNearW0 {
		u := lwBranchU(p, true)
		return lwSol{u - 1, u, true}
	}
	w := lwW0General(x)
	return lwSol{w, 1 + w, false}
}

func lwSolm1(x, p float64) lwSol {
	if p < lambertNearWm1 {
		u := lwBranchU(p, false)
		return lwSol{u - 1, u, true}
	}
	w := lwWm1General(x)
	return lwSol{w, 1 + w, false}
}

// slope returns W'(x); ok is false when the slope is infinite.
func (s lwSol) slope(x float64) (float64, bool) {
	switch {
	case s.u == 0:
		return 0, false
	case s.near:
		return 1 / (math.Exp(s.w) * s.u), true
	case x == 0:
		return 1, true
	}
	return (s.w / s.u) / x, true
}

var (
	errLambertMinusInf = &NoValueError{Reason: "W-1(0) is minus infinity"}
	errLambertNoSlope  = &NoValueError{Reason: "the derivative is not finite there"}
)

func lwFinish[T Float](v float64) (T, error) { return value(T(v)) }

func lwCheckX0[T Float](x T) (xv, p float64, err error) {
	if err = checkFinite("x", x); err != nil {
		return
	}
	xv = float64(x)
	p = lwDistance(xv)
	if p < 0 {
		err = &InvalidInputError{Name: "x", Reason: "must be at least -1/e"}
	}
	return
}

func lwCheckXm1[T Float](x T) (xv, p float64, err error) {
	if xv, p, err = lwCheckX0(x); err != nil {
		return
	}
	if xv > 0 {
		err = &InvalidInputError{Name: "x", Reason: "must be at most 0 for branch -1"}
	} else if xv == 0 {
		err = errLambertMinusInf
	}
	return
}

func lwCheckP[T Float](p T, upper bool) (float64, error) {
	if err := checkFinite("p", p); err != nil {
		return 0, err
	}
	v := float64(p)
	if v < 0 || (!upper && v > lambertInvE[0]) {
		return 0, &InvalidInputError{Name: "p", Reason: choose(upper, "must be at least 0", "must be between 0 and 1/e")}
	}
	return v, nil
}

func lwXOf(p, near float64) float64 {
	if p < near {
		return 0
	}
	return lwFromDistance(p)
}

// LambertW0 returns W0(x), the solution w >= -1 of w exp(w) = x, for x >= -1/e.
func LambertW0[T Float](x T) (T, error) {
	xv, p, err := lwCheckX0(x)
	if err != nil {
		return 0, err
	}
	return lwFinish[T](lwSol0(xv, p).w)
}

// LambertWm1 returns W-1(x), the solution w <= -1 of w exp(w) = x, for -1/e <= x < 0.
func LambertWm1[T Float](x T) (T, error) {
	xv, p, err := lwCheckXm1(x)
	if err != nil {
		return 0, err
	}
	return lwFinish[T](lwSolm1(xv, p).w)
}

// LambertW0Branch returns W0(p - 1/e) for the distance p >= 0 from the branch point.
func LambertW0Branch[T Float](p T) (T, error) {
	pv, err := lwCheckP(p, true)
	if err != nil {
		return 0, err
	}
	return lwFinish[T](lwSol0(lwXOf(pv, lambertNearW0), pv).w)
}

// LambertWm1Branch returns W-1(p - 1/e) for 0 <= p <= 1/e.
func LambertWm1Branch[T Float](p T) (T, error) {
	pv, err := lwCheckP(p, false)
	if err != nil {
		return 0, err
	}
	x := lwXOf(pv, lambertNearWm1)
	if pv >= lambertNearWm1 && x >= 0 {
		return 0, errLambertMinusInf
	}
	return lwFinish[T](lwSolm1(x, pv).w)
}

func lwSlope[T Float](s lwSol, x float64) (T, error) {
	g, ok := s.slope(x)
	if !ok {
		return 0, errLambertNoSlope
	}
	return lwFinish[T](g)
}

// LambertW0Prime returns the derivative of W0 at x. It has no value at x = -1/e.
func LambertW0Prime[T Float](x T) (T, error) {
	xv, p, err := lwCheckX0(x)
	if err != nil {
		return 0, err
	}
	return lwSlope[T](lwSol0(xv, p), xv)
}

// LambertWm1Prime returns the derivative of W-1 at x.
func LambertWm1Prime[T Float](x T) (T, error) {
	xv, p, err := lwCheckXm1(x)
	if err != nil {
		return 0, err
	}
	return lwSlope[T](lwSolm1(xv, p), xv)
}

// LambertW0PrimeBranch returns the derivative of W0 at p - 1/e.
func LambertW0PrimeBranch[T Float](p T) (T, error) {
	pv, err := lwCheckP(p, true)
	if err != nil {
		return 0, err
	}
	x := lwXOf(pv, lambertNearW0)
	return lwSlope[T](lwSol0(x, pv), x)
}

// LambertWm1PrimeBranch returns the derivative of W-1 at p - 1/e.
func LambertWm1PrimeBranch[T Float](p T) (T, error) {
	pv, err := lwCheckP(p, false)
	if err != nil {
		return 0, err
	}
	x := lwXOf(pv, lambertNearWm1)
	if pv >= lambertNearWm1 && x >= 0 {
		return 0, errLambertNoSlope
	}
	return lwSlope[T](lwSolm1(x, pv), x)
}

// WrightOmega returns omega(x) = W0(exp(x)) without overflow of exp.
func WrightOmega[T Float](x T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	return lwFinish[T](lwOmega(float64(x)))
}

// WrightOmegaPrime returns the derivative omega / (1 + omega).
func WrightOmegaPrime[T Float](x T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	w := lwOmega(float64(x))
	return lwFinish[T](w / (1 + w))
}

func lwSlopeOrInf(s lwSol, x float64) float64 {
	if g, ok := s.slope(x); ok {
		return g
	}
	return math.Inf(1)
}

var (
	lambertW0Rule = unaryRule{plain: lift(LambertW0[float64]), deriv: func(x, _ float64) float64 {
		return lwSlopeOrInf(lwSol0(x, lwDistance(x)), x)
	}}
	lambertWm1Rule = unaryRule{plain: lift(LambertWm1[float64]), deriv: func(x, _ float64) float64 {
		return lwSlopeOrInf(lwSolm1(x, lwDistance(x)), x)
	}}
	wrightOmegaRule = unaryRule{plain: lift(WrightOmega[float64]), deriv: func(_, y float64) float64 { return y / (1 + y) }}
)

// LambertW0U is LambertW0 for a measured input: the value and its standard deviation.
func LambertW0U(x Measured) Result { return lambertW0Rule.u(x) }

// LambertWm1U is LambertWm1 for a measured input.
func LambertWm1U(x Measured) Result { return lambertWm1Rule.u(x) }

// WrightOmegaU is WrightOmega for a measured input.
func WrightOmegaU(x Measured) Result { return wrightOmegaRule.u(x) }
