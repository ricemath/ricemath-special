package special

func ordered[T Float](a, b T) (T, T) {
	if a <= b {
		return a, b
	}
	return b, a
}

func lnBetaCore[T Float](a, b T) T {
	c := a + b
	if c < gammaLimit[T]()-2 {
		return ln(T(gammaCore(a) * (gammaCore(b) / gammaCore(c))))
	}
	if a >= 10 {
		return T((a-.5)*-ln1p(b/a)) + T((b-.5)*-ln1p(a/b)) - T(.5*ln(c)) + T(lnSqrt2Pi) + stirlingSeries(a) + stirlingSeries(b) - stirlingSeries(c)
	}
	return lnGammaCore(a) - lnGammaDifference(b, a)
}

func checkPairPositive[T Float](a, b T) error {
	if err := checkPositive("a", a); err != nil {
		return err
	}
	return checkPositive("b", b)
}

// Beta returns B(a,b) = Gamma(a) Gamma(b) / Gamma(a+b), dimensionless.
// Errors: InvalidInputError for nonpositive or nonfinite a then b; NoValueError for overflow.
func Beta[T Float](a, b T) (T, error) {
	if err := checkPairPositive(a, b); err != nil {
		return 0, err
	}
	a, b = ordered(a, b)
	c := a + b
	if c < gammaLimit[T]()-2 {
		return value(T(gammaCore(a) * (gammaCore(b) / gammaCore(c))))
	}
	return value(exp(lnBetaCore(a, b)))
}

// LnBeta returns ln B(a,b), dimensionless, using the natural logarithm.
// Errors: InvalidInputError for nonpositive or nonfinite a then b; NoValueError for a nonfinite result.
func LnBeta[T Float](a, b T) (T, error) {
	if err := checkPairPositive(a, b); err != nil {
		return 0, err
	}
	a, b = ordered(a, b)
	return value(lnBetaCore(a, b))
}
