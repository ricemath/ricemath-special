package special

// continuedFraction evaluates b0 + a1/(b1 + a2/(b2 + ...)) by modified Lentz.
func continuedFraction[T Float](b0 T, terms func(uint32) (T, T), maxTerms uint32) (T, error) {
	tiny := minPositive[T]()
	f := choose(b0 == 0, tiny, b0)
	c, d := f, T(0)
	for j := uint32(1); j <= maxTerms; j++ {
		a, b := terms(j)
		d = b + T(a*d)
		d = choose(d == 0, tiny, d)
		c = b + a/c
		c = choose(c == 0, tiny, c)
		d = 1 / d
		delta := c * d
		f *= delta
		if abs(delta-1) <= epsilon[T]() {
			return f, nil
		}
	}
	return 0, &NoConvergenceError{Reason: "a continued fraction did not meet its stop rule within its term limit"}
}
