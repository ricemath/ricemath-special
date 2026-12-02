package special

import "math"

// GammaPInv returns the dimensionless x satisfying P(a,x)=p.
// InvalidInputError checks finite a > 0, then finite p in [0,1].
// NoValueError marks p=1 or overflow; NoConvergenceError marks iteration limits.
// At p=0 the result is zero; tiny roots may round to zero.
func GammaPInv[T Float](a, p T) (T, error) { return gammaInverse(a, p, true) }

// GammaQInv returns the dimensionless x satisfying Q(a,x)=q.
// InvalidInputError checks finite a > 0, then finite q in [0,1].
// NoValueError marks q=0 or overflow; NoConvergenceError marks iteration limits.
// At q=1 the result is zero; tiny roots may round to zero.
func GammaQInv[T Float](a, q T) (T, error) { return gammaInverse(a, q, false) }

func gammaInverse[T Float](a, probability T, lower bool) (T, error) {
	if err := checkPositive("a", a); err != nil {
		return 0, err
	}
	if err := checkRange(choose(lower, "p", "q"), probability, 0, 1); err != nil {
		return 0, err
	}
	if probability == choose(lower, T(0), T(1)) {
		return 0, nil
	}
	if probability == choose(lower, T(1), T(0)) {
		return 0, &NoValueError{Reason: "the inverse is infinite at this endpoint"}
	}
	target := probability
	if probability > 0.5 {
		target, lower = 1-probability, !lower
	}
	tiny := float64(minPositive[T]() * epsilon[T]())
	x, err := gammaInvSolve(float64(a), float64(target), lower, tiny)
	if err != nil {
		return 0, err
	}
	return value(T(x))
}

func gammaTail(a, x float64, lower bool) (float64, error) {
	p, q, err := gammaPQ(a, x)
	return choose(lower, p, q), err
}

func gammaResidual(a, x, logTarget float64, lower bool) (float64, error) {
	v, err := gammaTail(a, x, lower)
	r := gammaLog(v) - logTarget
	return choose(lower, r, -r), err
}

// Equal endpoints represent an exact root, including a root rounded below minX.
func gammaInvBracket(a, logTarget float64, lower bool, minX float64) (float64, float64, error) {
	x := fmax(a, 1)
	r, err := gammaResidual(a, x, logTarget, lower)
	if err != nil {
		return 0, 0, err
	}
	if r == 0 {
		return x, x, nil
	}
	lo, hi := x, x
	for range 2000 {
		if r < 0 {
			hi = fmin(hi*4, math.MaxFloat64)
			var residual float64
			residual, err = gammaResidual(a, hi, logTarget, lower)
			if err != nil {
				return 0, 0, err
			}
			if residual >= 0 {
				return lo, hi, nil
			}
			if hi == math.MaxFloat64 {
				return 0, 0, &NoValueError{Reason: "the inverse exceeds the finite range"}
			}
			lo = hi
		} else {
			lo = fmax(lo/4, minX)
			var residual float64
			residual, err = gammaResidual(a, lo, logTarget, lower)
			if err != nil {
				return 0, 0, err
			}
			if lo == minX && residual > 0 {
				return 0, 0, nil
			}
			if residual == 0 {
				return lo, lo, nil
			}
			if residual < 0 {
				return lo, hi, nil
			}
			hi = lo
		}
	}
	return 0, 0, &NoConvergenceError{Reason: "the inverse gamma bracket reached its step limit"}
}

func gammaInvSolve(a, target float64, lower bool, minX float64) (float64, error) {
	logTarget := gammaLog(target)
	lo, hi, err := gammaInvBracket(a, logTarget, lower, minX)
	if err != nil {
		return 0, err
	}
	if lo == hi {
		return value(lo)
	}
	lt, ht := gammaLog(lo), gammaLog(hi)
	t := (lt + ht) * 0.5
	lg := lnGammaCore(a)
	bestX, bestError := exp(t), math.Inf(1)
	for range 200 {
		x := exp(t)
		v, e := gammaTail(a, x, lower)
		if e != nil {
			return 0, e
		}
		logV := gammaLog(v)
		r := choose(lower, logV-logTarget, -(logV - logTarget))
		if abs(r) < bestError {
			bestError, bestX = abs(r), x
		}
		if r == 0 {
			return value(x)
		}
		if r < 0 {
			lt = t
		} else {
			ht = t
		}
		derivative := exp(float64(a*t) - x - lg - logV)
		step := r / derivative
		if isFinite(step) && abs(step) <= 4*epsilon[float64]() {
			return gammaInvCorrect(a, x, step, logTarget, lower, bestX, bestError, false)
		}
		next := t - step
		if !isFinite(next) || next <= lt || next >= ht {
			next = (lt + ht) * 0.5
		}
		if abs(next-t) <= 4*epsilon[float64]() {
			return gammaInvCorrect(a, x, step, logTarget, lower, bestX, bestError, true)
		}
		t = next
	}
	return 0, &NoConvergenceError{Reason: "the inverse gamma Newton iteration reached its step limit"}
}

func gammaInvCorrect(a, x, step, logTarget float64, lower bool, bestX, bestError float64, check bool) (float64, error) {
	corrected := x * exp(-step)
	if check && (!isFinite(corrected) || corrected <= 0) {
		return value(bestX)
	}
	residual, err := gammaResidual(a, corrected, logTarget, lower)
	if err != nil {
		return 0, err
	}
	return value(choose(abs(residual) < bestError, corrected, bestX))
}
