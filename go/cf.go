package special

// continuedFraction evaluates b0 + a1/(b1 + a2/(b2 + ...)) by modified Lentz.
func continuedFraction[T Float](b0 T, terms func(uint32) (T, T), maxTerms uint32) (T, error) {
	tiny := minPositive[T]()
	f := b0
	if f == 0 {
		f = tiny
	}
	c, d := f, T(0)
	for j := uint32(1); j <= maxTerms; j++ {
		a, b := terms(j)
		d = b + T(a*d)
		if d == 0 {
			d = tiny
		}
		c = b + a/c
		if c == 0 {
			c = tiny
		}
		d = 1 / d
		delta := c * d
		f *= delta
		if abs(delta-1) <= epsilon[T]() {
			return f, nil
		}
	}
	return 0, &NoConvergenceError{Reason: "a continued fraction did not meet its stop rule within its term limit"}
}
