package special

import "math"

// pairRule is the Go form of the Rust NRule for a function of two inputs: the plain function, the
// input names and open limits, and the exact gradient from the inputs and the nominal output.
type pairRule struct {
	plain func(a, b float64) (float64, error)
	grad  func(a, b, y float64) (ga, gb float64)
	rule  Rule
}

func (r *pairRule) run(x []Measured, corr [][]float64) Result {
	for i, m := range x {
		if err := checkSD(r.rule.name(i), m.StdDev); err != nil {
			return Result{Err: err}
		}
	}
	if corr != nil {
		if len(corr) != 2 {
			return Result{Err: &BadCorrelationError{Reason: "has the wrong size"}}
		}
		if err := CheckCorrelation(corr); err != nil {
			return Result{Err: err}
		}
	}
	y, err := r.plain(x[0].Value, x[1].Value)
	if err != nil {
		return Result{Err: err}
	}
	ga, gb := r.grad(x[0].Value, x[1].Value, y)
	return r.combine(x, corr, y, []float64{ga, gb})
}

// combine is Propagate without the range check: as in Rust, the plain function decides the domain,
// and the open limits only produce the near_limit warning.
func (r *pairRule) combine(x []Measured, corr [][]float64, y float64, g []float64) Result {
	res := Result{Value: y, Gradient: g}
	for i, m := range x {
		if m.StdDev > 0 && (math.IsNaN(g[i]) || math.IsInf(g[i], 0)) {
			return Result{Err: &UnavailableError{Reason: noSlope}}
		}
		lo, hi := r.rule.limits(i)
		if res.Warning == nil && m.StdDev > 0 && (m.Value-2*m.StdDev <= lo || m.Value+2*m.StdDev >= hi) {
			res.Warning = &Warning{Kind: WarningNearLimit, Input: r.rule.name(i)}
		}
	}
	res.StdDev = math.Sqrt(math.Max(variance(x, corr, g), 0))
	if math.IsNaN(res.StdDev) || math.IsInf(res.StdDev, 0) {
		return Result{Err: &UnavailableError{Reason: noSlope}}
	}
	return res
}

func (r *pairRule) u(a, b Measured) Result { return r.run([]Measured{a, b}, nil) }

func (r *pairRule) propagate(value, stdDev []float64, corr [][]float64) Result {
	if len(value) != 2 || len(stdDev) != 2 {
		return Result{Err: &InvalidInputError{Name: r.rule.name(0), Reason: "expected exactly two values and two std_dev"}}
	}
	return r.run([]Measured{{value[0], stdDev[0]}, {value[1], stdDev[1]}}, corr)
}

func psiOrNaN(x float64) float64 { return nan0(Digamma(x)) }

func lift2[T Float](f func(a, b T) (T, error)) func(a, b float64) (float64, error) {
	return func(a, b float64) (float64, error) { y, err := f(T(a), T(b)); return float64(y), err }
}

var (
	inf2   = []float64{math.Inf(1), math.Inf(1)}
	pairAB = Rule{Names: []string{"a", "b"}, Lo: []float64{0, 0}, Hi: inf2}
	pairXN = Rule{Names: []string{"x", "n"}, Lo: []float64{0, 0}, Hi: inf2}
	pairNK = Rule{Names: []string{"n", "k"}, Lo: []float64{-1, -1}, Hi: inf2}

	betaRule = pairRule{plain: lift2(Beta[float64]), rule: pairAB, grad: func(a, b, y float64) (float64, float64) {
		d := psiOrNaN(a + b)
		return y * (psiOrNaN(a) - d), y * (psiOrNaN(b) - d)
	}}
	lnBetaRule = pairRule{plain: lift2(LnBeta[float64]), rule: pairAB, grad: func(a, b, _ float64) (float64, float64) {
		d := psiOrNaN(a + b)
		return psiOrNaN(a) - d, psiOrNaN(b) - d
	}}
	gammaRatioRule = pairRule{plain: lift2(GammaRatio[float64]), rule: pairAB, grad: func(a, b, y float64) (float64, float64) {
		return y * psiOrNaN(a), -y * psiOrNaN(b)
	}}
	pochhammerRule = pairRule{plain: lift2(Pochhammer[float64]), rule: pairXN, grad: func(x, n, y float64) (float64, float64) {
		top := psiOrNaN(x + n)
		return y * (top - psiOrNaN(x)), y * top
	}}
	lnPochhammerRule = pairRule{plain: lift2(LnPochhammer[float64]), rule: pairXN, grad: func(x, n, _ float64) (float64, float64) {
		top := psiOrNaN(x + n)
		return top - psiOrNaN(x), top
	}}
	binomialRule = pairRule{plain: lift2(Binomial[float64]), rule: pairNK, grad: func(n, k, y float64) (float64, float64) {
		rest := psiOrNaN(n - k + 1)
		return y * (psiOrNaN(n+1) - rest), y * (rest - psiOrNaN(k+1))
	}}
	lnBinomialRule = pairRule{plain: lift2(LnBinomial[float64]), rule: pairNK, grad: func(n, k, _ float64) (float64, float64) {
		rest := psiOrNaN(n - k + 1)
		return psiOrNaN(n+1) - rest, rest - psiOrNaN(k+1)
	}}
)

// BetaU is Beta for measured inputs: the plain value and its standard deviation.
func BetaU(a, b Measured) Result { return betaRule.u(a, b) }

// BetaPropagate is Beta for slices of values and standard deviations, with an optional 2x2 correlation.
func BetaPropagate(value, stdDev []float64, corr [][]float64) Result {
	return betaRule.propagate(value, stdDev, corr)
}

// LnBetaU is LnBeta for measured inputs.
func LnBetaU(a, b Measured) Result { return lnBetaRule.u(a, b) }

// LnBetaPropagate is LnBeta for slices of values and standard deviations.
func LnBetaPropagate(value, stdDev []float64, corr [][]float64) Result {
	return lnBetaRule.propagate(value, stdDev, corr)
}

// GammaRatioU is GammaRatio for measured inputs.
func GammaRatioU(a, b Measured) Result { return gammaRatioRule.u(a, b) }

// GammaRatioPropagate is GammaRatio for slices of values and standard deviations.
func GammaRatioPropagate(value, stdDev []float64, corr [][]float64) Result {
	return gammaRatioRule.propagate(value, stdDev, corr)
}

// PochhammerU is Pochhammer for measured inputs.
func PochhammerU(x, n Measured) Result { return pochhammerRule.u(x, n) }

// PochhammerPropagate is Pochhammer for slices of values and standard deviations.
func PochhammerPropagate(value, stdDev []float64, corr [][]float64) Result {
	return pochhammerRule.propagate(value, stdDev, corr)
}

// LnPochhammerU is LnPochhammer for measured inputs.
func LnPochhammerU(x, n Measured) Result { return lnPochhammerRule.u(x, n) }

// LnPochhammerPropagate is LnPochhammer for slices of values and standard deviations.
func LnPochhammerPropagate(value, stdDev []float64, corr [][]float64) Result {
	return lnPochhammerRule.propagate(value, stdDev, corr)
}

// BinomialU is Binomial for measured inputs.
func BinomialU(n, k Measured) Result { return binomialRule.u(n, k) }

// BinomialPropagate is Binomial for slices of values and standard deviations.
func BinomialPropagate(value, stdDev []float64, corr [][]float64) Result {
	return binomialRule.propagate(value, stdDev, corr)
}

// LnBinomialU is LnBinomial for measured inputs.
func LnBinomialU(n, k Measured) Result { return lnBinomialRule.u(n, k) }

// LnBinomialPropagate is LnBinomial for slices of values and standard deviations.
func LnBinomialPropagate(value, stdDev []float64, corr [][]float64) Result {
	return lnBinomialRule.propagate(value, stdDev, corr)
}
