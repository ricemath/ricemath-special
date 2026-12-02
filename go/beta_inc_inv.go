package special

// BetaIncInv returns the dimensionless coordinate x in [0,1] satisfying I_x(a,b)=p.
// InvalidInputError checks finite a > 0, b > 0, then p in [0,1].
// The root solver and beta evaluation may return NoConvergenceError or NoValueError.
// Endpoint probabilities return exact endpoints.
func BetaIncInv[T Float](a, b, p T) (T, error) {
	if err := checkPositive("a", a); err != nil {
		return 0, err
	}
	if err := checkPositive("b", b); err != nil {
		return 0, err
	}
	if err := checkRange("p", p, 0, 1); err != nil {
		return 0, err
	}
	if p == 0 || p == 1 {
		return p, nil
	}
	if p <= 0.5 {
		x, _, err := betaInvSolve(a, b, p)
		if err != nil {
			return 0, err
		}
		return value(x)
	}
	_, x, err := betaInvSolve(b, a, 1-p)
	if err != nil {
		return 0, err
	}
	return value(x)
}

// Keep both coordinates when a root near one has a tiny representable complement.
func betaInvSolve[T Float](a, b, target T) (T, T, error) {
	nearOne, err := BetaInc(a, b, 1-epsilon[T]())
	if err != nil {
		return 0, 0, err
	}
	reflected := nearOne < target
	var x T
	if reflected {
		x, err = betaInvCoordinate(b, a, target, true)
	} else {
		x, err = betaInvCoordinate(a, b, target, false)
	}
	if err != nil {
		return 0, 0, err
	}
	if reflected {
		return 1 - x, x, nil
	}
	return x, 1 - x, nil
}

func betaInvCoordinate[T Float](a, b, target T, reflected bool) (T, error) {
	lnb := lnGammaCore(a) + lnGammaCore(b) - lnGammaCore(a+b)
	if _, err := value(lnb); err != nil {
		return 0, err
	}
	tiny := minPositive[T]() * epsilon[T]()
	initialTail := choose(reflected, 1-target, target)
	estimate := exp((ln(initialTail) + ln(a) + lnb) / a)
	x := fmin(fmax(estimate, tiny), 1-epsilon[T]())
	lo, hi := T(0), T(1)
	for range 300 {
		forward, err := BetaInc(a, b, x)
		if err != nil {
			return 0, err
		}
		probability := choose(reflected, 1-forward, forward)
		residual := probability/target - 1
		if residual == 0 {
			return x, nil
		}
		if (residual < 0) == reflected {
			hi = x
		} else {
			lo = x
		}
		logDensity := T((a-1)*ln(x)) + T((b-1)*ln1p(-x)) - lnb
		step := residual * exp(ln(target)-logDensity)
		newton := x - step
		if reflected {
			newton = x + step
		}
		if isFinite(step) && abs(step) <= T(4*epsilon[T]())*x {
			return x, nil
		}
		var next T
		switch {
		case isFinite(newton) && newton > lo && newton < hi:
			next = newton
		case hi > 4*fmax(lo, tiny):
			next = exp((ln(fmax(lo, tiny)) + ln(hi)) * 0.5)
		default:
			next = lo + T((hi-lo)*0.5)
		}
		if abs(next-x) <= T(4*epsilon[T]())*x {
			return next, nil
		}
		x = next
	}
	return 0, &NoConvergenceError{Reason: "the inverse incomplete beta root solver exceeded 300 steps"}
}
