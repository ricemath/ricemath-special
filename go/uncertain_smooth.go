package special

import (
	"math"
)

const (
	noSlopeX = "slope of the output with respect to x is not finite"
	poleText = "x is within 2 std_dev of a pole at a nonpositive integer"
)

// unaryRule mirrors the Rust Rule: the plain function, the slope from the input and the
// nominal output, an optional open range for the near_limit warning, and the pole check.
type unaryRule struct {
	plain    func(float64) (float64, error)
	deriv    func(x, y float64) float64
	name     string
	lo, hi   float64
	hasRange bool
	poles    bool
}

func (r unaryRule) slope(x, s float64) (y, g float64, err error) {
	y, err = r.plain(x)
	if err != nil {
		return 0, 0, err
	}
	if r.poles && s > 0 {
		n := math.Round(x)
		if n <= 0 && math.Abs(x-n) <= 2*s {
			return 0, 0, &UnavailableError{Reason: poleText}
		}
	}
	return y, r.deriv(x, y), nil
}

func (r unaryRule) u(x Measured) Result {
	if err := checkSD("x", x.StdDev); err != nil {
		return Result{Err: err}
	}
	y, g, err := r.slope(x.Value, x.StdDev)
	if err != nil {
		return Result{Err: err}
	}
	if x.StdDev == 0 {
		return Result{Value: y}
	}
	sd := math.Abs(g) * x.StdDev
	if math.IsNaN(g) || math.IsInf(g, 0) || math.IsInf(sd, 0) || math.IsNaN(sd) {
		return Result{Err: &UnavailableError{Reason: noSlopeX}}
	}
	res := Result{Value: y, StdDev: sd, Gradient: []float64{g}}
	if r.hasRange && (x.Value-2*x.StdDev <= r.lo || x.Value+2*x.StdDev >= r.hi) {
		res.Warning = &Warning{Kind: WarningNearLimit, Input: r.name}
	}
	return res
}

func (r unaryRule) propagate(value, stdDev []float64, corr [][]float64) Result {
	if len(value) != 1 || len(stdDev) != 1 {
		return Result{Err: &InvalidInputError{Name: "x", Reason: "expected exactly one value and one std_dev"}}
	}
	if err := checkSD("x", stdDev[0]); err != nil {
		return Result{Err: err}
	}
	if corr != nil {
		if len(corr) != 1 {
			return Result{Err: &BadCorrelationError{Reason: "has the wrong size"}}
		}
		if err := CheckCorrelation(corr); err != nil {
			return Result{Err: err}
		}
	}
	y, g, err := r.slope(value[0], stdDev[0])
	if err != nil {
		return Result{Err: err}
	}
	sd := math.Abs(g) * stdDev[0]
	if math.IsNaN(g) || math.IsInf(g, 0) || math.IsNaN(sd) || math.IsInf(sd, 0) {
		return Result{Err: &UnavailableError{Reason: noSlopeX}}
	}
	out := r.u(Measured{value[0], stdDev[0]})
	if out.Err != nil {
		return out
	}
	return Result{Value: y, StdDev: sd, Gradient: []float64{g}, Warning: out.Warning}
}

func lift[T Float](f func(T) (T, error)) func(float64) (float64, error) {
	return func(x float64) (float64, error) { y, err := f(T(x)); return float64(y), err }
}

func nan0(y float64, err error) float64 {
	if err != nil {
		return math.NaN()
	}
	return y
}

const (
	frac2SqrtPi = 2 / math.SqrtPi
	frac1Sqrt2  = math.Sqrt2 / 2
	frac2Pi     = 2 / math.Pi
)

var (
	erfRule  = unaryRule{plain: lift(Erf[float64]), deriv: func(x, _ float64) float64 { return frac2SqrtPi * math.Exp(-x*x) }}
	erfcRule = unaryRule{plain: lift(Erfc[float64]), deriv: func(x, _ float64) float64 { return -frac2SqrtPi * math.Exp(-x*x) }}

	erfInvRule = unaryRule{
		plain: lift(ErfInv[float64]), name: "p", lo: -1, hi: 1, hasRange: true,
		deriv: func(_, y float64) float64 { return math.Exp(y*y) / frac2SqrtPi },
	}
	erfcInvRule = unaryRule{
		plain: lift(ErfcInv[float64]), name: "q", lo: 0, hi: 2, hasRange: true,
		deriv: func(_, y float64) float64 { return -math.Exp(y*y) / frac2SqrtPi },
	}
	normalQuantileRule = unaryRule{
		plain: lift(NormalQuantile[float64]), name: "p", lo: 0, hi: 1, hasRange: true,
		deriv: func(_, y float64) float64 { return math.Sqrt(2*math.Pi) * math.Exp(y*y/2) },
	}
	normalQuantileUpperRule = unaryRule{
		plain: lift(NormalQuantileUpper[float64]), name: "q", lo: 0, hi: 1, hasRange: true,
		deriv: func(_, y float64) float64 { return -math.Sqrt(2*math.Pi) * math.Exp(y*y/2) },
	}
	lnNormalQuantileRule = unaryRule{
		plain: lift(LnNormalQuantile[float64]), name: "ln_p", lo: -math.MaxFloat64, hi: 0, hasRange: true,
		deriv: func(_, y float64) float64 {
			e, err := Erfcx(-y * frac1Sqrt2)
			if err != nil {
				return math.NaN()
			}
			return math.Sqrt(math.Pi/2) * e
		},
	}

	erfcxRule  = unaryRule{plain: lift(Erfcx[float64]), deriv: func(x, y float64) float64 { return 2*x*y - frac2SqrtPi }}
	dawsonRule = unaryRule{plain: lift(Dawson[float64]), deriv: func(x, y float64) float64 { return 1 - 2*x*y }}
	erfiRule   = unaryRule{plain: lift(Erfi[float64]), deriv: func(x, _ float64) float64 { return frac2SqrtPi * math.Exp(x*x) }}
	lnErfcRule = unaryRule{plain: lift(LnErfc[float64]), deriv: func(x, _ float64) float64 {
		e, err := Erfcx(x)
		if err != nil {
			return math.NaN()
		}
		return -frac2SqrtPi / e
	}}
	normalCdfRule = unaryRule{plain: lift(NormalCdf[float64]), deriv: func(x, _ float64) float64 {
		return frac1Sqrt2 * frac2SqrtPi / 2 * math.Exp(-x*x/2)
	}}
	lnNormalCdfRule = unaryRule{plain: lift(LnNormalCdf[float64]), deriv: func(x, _ float64) float64 {
		e, err := Erfcx(-x * frac1Sqrt2)
		if err != nil {
			return math.NaN()
		}
		return frac2SqrtPi * frac1Sqrt2 / e
	}}

	gammaRule = unaryRule{plain: lift(Gamma[float64]), poles: true, deriv: func(x, y float64) float64 {
		d, err := Digamma(x)
		if err != nil {
			return math.NaN()
		}
		return y * d
	}}
	lnGammaRule  = unaryRule{plain: lift(LnGamma[float64]), poles: true, deriv: func(x, _ float64) float64 { return nan0(Digamma(x)) }}
	digammaRule  = unaryRule{plain: lift(Digamma[float64]), poles: true, deriv: func(x, _ float64) float64 { return nan0(Trigamma(x)) }}
	trigammaRule = unaryRule{plain: lift(Trigamma[float64]), poles: true, deriv: func(x, _ float64) float64 { return psi2(x) }}
	dilogRule    = unaryRule{
		plain: lift(Dilog[float64]), name: "x", lo: math.Inf(-1), hi: 1, hasRange: true,
		deriv: func(x, _ float64) float64 {
			switch {
			case x == 0:
				return 1
			case x-1 == 0:
				return math.Inf(1)
			}
			return -math.Log1p(-x) / x
		},
	}

	struveH0Rule = unaryRule{plain: lift(StruveH0[float64]), deriv: func(x, _ float64) float64 { return frac2Pi - nan0(StruveH1(x)) }}
	struveH1Rule = unaryRule{plain: lift(StruveH1[float64]), deriv: func(x, y float64) float64 {
		if x == 0 {
			return 0
		}
		return nan0(StruveH0(x)) - y/x
	}}
	struveL0Rule = unaryRule{plain: lift(StruveL0[float64]), deriv: func(x, _ float64) float64 { return frac2Pi + nan0(StruveL1(x)) }}
	struveL1Rule = unaryRule{plain: lift(StruveL1[float64]), deriv: func(x, y float64) float64 {
		if x == 0 {
			return 0
		}
		return nan0(StruveL0(x)) - y/x
	}}
)

// psi2 is the second polygamma function, reflected for negative x.
func psi2(x float64) float64 {
	if x >= 0 {
		return nan0(Polygamma(2, x))
	}
	sn, cs := sinPi(x), cosPi(x)
	return nan0(Polygamma(2, 1-x)) - 2*math.Pi*math.Pi*math.Pi*cs/(sn*sn*sn)
}
