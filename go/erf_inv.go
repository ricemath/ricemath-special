package special

import (
	"errors"
	"math"
)

func infiniteInverse() error {
	return &NoValueError{Reason: "the inverse is infinite at the end of the domain"}
}

func checkInverse[T Float](name string, p, lo, hi T) error {
	if err := checkRange(name, p, lo, hi); err != nil {
		return err
	}
	if p == lo || p == hi {
		return infiniteInverse()
	}
	return nil
}
func inverseConvergence() error { return &NoConvergenceError{Reason: "inverse root"} }
func newtonSolve[T Float](lo, hi, x T, rising bool, sample func(T) (T, T, error)) (T, error) {
	for step := 0; step < 100; step++ {
		if !isFinite(x) || lo >= x || x >= hi {
			return 0, inverseConvergence()
		}
		y, yp, err := sample(x)
		if err != nil || y == 0 {
			return checkedValue(x, err)
		}
		next := T(math.NaN())
		if isFinite(y) {
			hi, lo = choose((y > 0) == rising, x, hi), choose((y > 0) == rising, lo, x)
			if isFinite(yp) && yp != 0 {
				trial := x + (-y / yp)
				if trial == x || (isFinite(trial) && trial > lo && trial < hi) {
					next = trial
				}
			}
		}
		if !isFinite(next) {
			next = (lo + hi) * .5
			if next <= lo || next >= hi {
				return checkedValue(x, choose(isFinite(y), nil, inverseConvergence()))
			}
		}
		delta := abs(next - x)
		x = next
		if delta <= T(4*epsilon[T]())*abs(x) {
			return value(x)
		}
	}
	return 0, inverseConvergence()
}

func solveErf[T Float](p T) (T, error) {
	factor := fromF64[T](2 / math.SqrtPi)
	return newtonSolve(T(0), T(1), p/factor, true, func(x T) (T, T, error) { e, err := Erf(x); return e - p, factor * exp(-T(x*x)), err })
}

func solveErfc[T Float](q T) (T, error) {
	logQ := tailLog(q)
	s := sqrt(-logQ)
	return newtonSolve(T(0), T(2*s)+1, s, false, func(x T) (T, T, error) {
		e, err := Erfcx(x)
		a := x * x
		product := q * exp(a)
		if !isFinite(product) {
			product = exp(logQ + a)
		}
		g := e - product
		return g, T(T(2*x)*g) - fromF64[T](2/math.SqrtPi), err
	})
}

// ErfInv returns x such that erf(x) = p, dimensionless. Errors: InvalidInputError (p outside [-1,1] or nonfinite), NoValueError (endpoints), NoConvergenceError (iteration).
func ErfInv[T Float](p T) (T, error) { return inverseError(p, false) }

// ErfcInv returns x such that erfc(x) = q, dimensionless. Errors: InvalidInputError (q outside [0,2] or nonfinite), NoValueError (endpoints), NoConvergenceError (iteration).
func ErfcInv[T Float](q T) (T, error) { return inverseError(q, true) }

func inverseError[T Float](p T, complement bool) (T, error) {
	lo, hi, name := choose(complement, T(0), T(-1)), choose(complement, T(2), T(1)), choose(complement, "q", "p")
	if err := checkInverse(name, p, lo, hi); err != nil {
		return 0, err
	}
	if p == choose(complement, T(1), T(0)) {
		return value(T(0))
	}
	if (complement && p > 1) || (!complement && p < 0) {
		reflected := choose(complement, 2-p, -p)
		x, err := inverseError(reflected, complement)
		return checkedValue(-x, err)
	}
	if complement && p < .5 {
		return solveErfc(p)
	}
	if !complement && p <= .5 {
		return solveErf(p)
	}
	return inverseError(1-p, !complement)
}

// NormalQuantile returns x such that Phi(x) = p, dimensionless. Errors: InvalidInputError (p outside [0,1] or nonfinite), NoValueError (endpoints), NoConvergenceError (iteration).
func NormalQuantile[T Float](p T) (T, error) {
	if err := checkInverse("p", p, 0, 1); err != nil {
		return 0, err
	}
	if p < .5 {
		x, err := ErfcInv(2 * p)
		return checkedValue(-sqrt(T(2))*x, err)
	}
	x, err := ErfInv(T(2*p) - 1)
	return checkedValue(sqrt(T(2))*x, err)
}

// NormalQuantileUpper returns x such that 1 - Phi(x) = q, dimensionless. Errors: InvalidInputError (q outside [0,1] or nonfinite), NoValueError (endpoints), NoConvergenceError (iteration).
func NormalQuantileUpper[T Float](q T) (T, error) {
	if err := checkRange("q", q, 0, 1); err != nil {
		return 0, err
	}
	x, err := NormalQuantile(q)
	return checkedValue(-x, err)
}

// LnNormalQuantile returns x such that ln(Phi(x)) = lnP, dimensionless. Errors: InvalidInputError (ln_p positive or nonfinite), NoValueError (zero), NoConvergenceError (iteration).
func LnNormalQuantile[T Float](lnP T) (T, error) {
	maximum := fromF64[T](choose(is32[T](), float64(math.MaxFloat32), math.MaxFloat64))
	if err := checkRange("ln_p", lnP, -maximum, 0); err != nil {
		return 0, err
	}
	if lnP == 0 {
		return 0, infiniteInverse()
	}
	if lnP > -ln(T(2)) {
		return NormalQuantileUpper(-expM1(lnP))
	}
	p := exp(lnP)
	if p >= minPositive[T]() {
		return NormalQuantile(p)
	}
	s := sqrt(-lnP)
	return newtonSolve(T(-2*s)-1, T(0), -sqrt(T(2))*s, true, func(x T) (T, T, error) {
		logCDF, err := LnNormalCdf(x)
		if errors.Is(err, ErrNoValue) {
			return -maximum, 0, nil
		}
		if err != nil {
			return 0, 0, err
		}
		slope := exp(T(-T(x*.5)*x) - T(ln(T(2)*fromF64[T](math.Pi))*.5) - logCDF)
		return logCDF - lnP, slope, nil
	})
}

// Normalize subnormals before Go's logarithm, which can lose their exponent.
func tailLog[T Float](q T) T {
	if q > 0 && q < minPositive[T]() {
		fraction, exponent := math.Frexp(float64(q))
		return fromF64[T](math.Log(fraction) + float64(exponent)*math.Ln2)
	}
	return ln(q)
}
