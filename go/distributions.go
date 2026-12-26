package special

import "math"

func checkWhole[T Float](name string, v T) error {
	if err := checkNonNegative(name, v); err != nil {
		return err
	}
	return checkRange(name, v, floor(v), floor(v))
}

// Chi2Cdf returns P(X <= x) = P(k/2, x/2) for chi-square with k degrees of freedom. InvalidInputError checks k > 0 first, then x >= 0.
func Chi2Cdf[T Float](x, k T) (T, error) {
	if err := checkPositive("k", k); err != nil {
		return 0, err
	}
	if err := checkNonNegative("x", x); err != nil {
		return 0, err
	}
	return GammaP(k/2, x/2)
}

// Chi2Sf returns P(X > x) = Q(k/2, x/2); it keeps a tiny tail. Errors as Chi2Cdf.
func Chi2Sf[T Float](x, k T) (T, error) {
	if err := checkPositive("k", k); err != nil {
		return 0, err
	}
	if err := checkNonNegative("x", x); err != nil {
		return 0, err
	}
	return GammaQ(k/2, x/2)
}

// ChiSquareQuantile returns the x with P(X <= x) = p. InvalidInputError checks k > 0 first, then p in [0,1]; NoValueError at p = 1.
func ChiSquareQuantile[T Float](p, k T) (T, error) {
	if err := checkPositive("k", k); err != nil {
		return 0, err
	}
	if err := checkRange("p", p, 0, 1); err != nil {
		return 0, err
	}
	v, err := GammaPInv(k/2, p)
	if err != nil {
		return 0, err
	}
	return value(v * 2)
}

// ChiSquareQuantileUpper returns the x with P(X > x) = q. Errors as ChiSquareQuantile, with q for p.
func ChiSquareQuantileUpper[T Float](q, k T) (T, error) {
	if err := checkPositive("k", k); err != nil {
		return 0, err
	}
	if err := checkRange("q", q, 0, 1); err != nil {
		return 0, err
	}
	v, err := GammaQInv(k/2, q)
	if err != nil {
		return 0, err
	}
	return value(v * 2)
}

func gammaDistArgs[T Float](shape, scale T) error {
	if err := checkPositive("shape", shape); err != nil {
		return err
	}
	return checkPositive("scale", scale)
}

// GammaDistCdf returns P(shape, x/scale). InvalidInputError checks shape, scale, then x >= 0. x and scale share one unit.
func GammaDistCdf[T Float](x, shape, scale T) (T, error) {
	if err := gammaDistArgs(shape, scale); err != nil {
		return 0, err
	}
	if err := checkNonNegative("x", x); err != nil {
		return 0, err
	}
	return GammaP(shape, x/scale)
}

// GammaDistSf returns Q(shape, x/scale). Errors as GammaDistCdf.
func GammaDistSf[T Float](x, shape, scale T) (T, error) {
	if err := gammaDistArgs(shape, scale); err != nil {
		return 0, err
	}
	if err := checkNonNegative("x", x); err != nil {
		return 0, err
	}
	return GammaQ(shape, x/scale)
}

// GammaDistQuantile returns scale*P^-1(shape, p), in the unit of scale. NoValueError when the result overflows.
func GammaDistQuantile[T Float](p, shape, scale T) (T, error) {
	if err := gammaDistArgs(shape, scale); err != nil {
		return 0, err
	}
	if err := checkRange("p", p, 0, 1); err != nil {
		return 0, err
	}
	v, err := GammaPInv(shape, p)
	if err != nil {
		return 0, err
	}
	return value(v * scale)
}

// PoissonCdf returns P(X <= k) = Q(k+1, mean) for whole k >= 0 and mean >= 0.
func PoissonCdf[T Float](k, mean T) (T, error) {
	if err := checkWhole("k", k); err != nil {
		return 0, err
	}
	if err := checkNonNegative("mean", mean); err != nil {
		return 0, err
	}
	return GammaQ(k+1, mean)
}

// PoissonSf returns P(X > k) = P(k+1, mean). Errors as PoissonCdf.
func PoissonSf[T Float](k, mean T) (T, error) {
	if err := checkWhole("k", k); err != nil {
		return 0, err
	}
	if err := checkNonNegative("mean", mean); err != nil {
		return 0, err
	}
	return GammaP(k+1, mean)
}

// StudentTSf returns P(T > t) for finite t and df > 0. InvalidInputError checks df first.
func StudentTSf[T Float](t, df T) (T, error) {
	if err := checkPositive("df", df); err != nil {
		return 0, err
	}
	if err := checkFinite("t", t); err != nil {
		return 0, err
	}
	return StudentTCdf(df, -t)
}

// StudentTPpf returns the t with P(T <= t) = p. InvalidInputError checks df > 0 first, then p in [0,1]; NoValueError at p = 0 or 1.
func StudentTPpf[T Float](p, df T) (T, error) {
	if err := checkPositive("df", df); err != nil {
		return 0, err
	}
	if err := checkRange("p", p, 0, 1); err != nil {
		return 0, err
	}
	if p == 0 || p == 1 {
		return 0, &NoValueError{Reason: "the quantile is infinite at p = 0 and p = 1"}
	}
	if p == 0.5 {
		return 0, nil
	}
	upper := p > 0.5
	s := choose(upper, 1-p, p)
	twoS := 2 * s
	var t T
	switch {
	case df == 1:
		a := T(math.Pi) * s
		t = cos(a) / sin(a)
	case df == 2:
		t = (1 - twoS) / sqrt(twoS*(1-s))
	case twoS <= 0.5:
		x, err := BetaIncInv(df/2, T(0.5), twoS)
		if err != nil {
			return 0, err
		}
		t = sqrt(df * ((1 - x) / x))
	default:
		z, err := BetaIncInv(T(0.5), df/2, 1-twoS)
		if err != nil {
			return 0, err
		}
		t = sqrt(df * (z / (1 - z)))
	}
	return value(choose(upper, t, -t))
}

// StudentTTwoSidedQuantile returns StudentTPpf((1+confidence)/2, df) for confidence in [0,1].
func StudentTTwoSidedQuantile[T Float](confidence, df T) (T, error) {
	if err := checkPositive("df", df); err != nil {
		return 0, err
	}
	if err := checkRange("confidence", confidence, 0, 1); err != nil {
		return 0, err
	}
	return StudentTPpf((1+confidence)/2, df)
}

func fFromY[T Float](y, yc, d1, d2 T) (T, error) { return value(d2 * y / (d1 * yc)) }

func fQuantileCheck[T Float](name string, p, d1, d2 T) error {
	if err := checkPositive("d1", d1); err != nil {
		return err
	}
	if err := checkPositive("d2", d2); err != nil {
		return err
	}
	return checkRange(name, p, 0, 1)
}

// FQuantile returns the x with P(F <= x) = p. InvalidInputError checks d1, d2, then p; NoValueError at p = 1.
func FQuantile[T Float](p, d1, d2 T) (T, error) {
	if err := fQuantileCheck("p", p, d1, d2); err != nil {
		return 0, err
	}
	if p == 0 {
		return 0, nil
	}
	a, b := d1/2, d2/2
	if p <= 0.5 {
		y, err := BetaIncInv(a, b, p)
		if err != nil {
			return 0, err
		}
		return fFromY(y, 1-y, d1, d2)
	}
	yc, err := BetaIncInv(b, a, 1-p)
	if err != nil {
		return 0, err
	}
	return fFromY(1-yc, yc, d1, d2)
}

// FQuantileUpper returns the x with P(F > x) = q. Errors as FQuantile; NoValueError at q = 0.
func FQuantileUpper[T Float](q, d1, d2 T) (T, error) {
	if err := fQuantileCheck("q", q, d1, d2); err != nil {
		return 0, err
	}
	if q == 1 {
		return 0, nil
	}
	a, b := d1/2, d2/2
	if q <= 0.5 {
		yc, err := BetaIncInv(b, a, q)
		if err != nil {
			return 0, err
		}
		return fFromY(1-yc, yc, d1, d2)
	}
	y, err := BetaIncInv(a, b, 1-q)
	if err != nil {
		return 0, err
	}
	return fFromY(y, 1-y, d1, d2)
}

// BinomialSf returns P(X > k) = I_p(k+1, n-k) for whole k, whole n >= 0 and p in [0,1]; one below the support, zero at or above n.
func BinomialSf[T Float](k, n, p T) (T, error) {
	if err := checkFinite("k", k); err != nil {
		return 0, err
	}
	if err := checkRange("k", k, floor(k), floor(k)); err != nil {
		return 0, err
	}
	if err := checkWhole("n", n); err != nil {
		return 0, err
	}
	if err := checkRange("p", p, 0, 1); err != nil {
		return 0, err
	}
	if k < 0 {
		return 1, nil
	}
	if k >= n {
		return 0, nil
	}
	return BetaInc(k+1, n-k, p)
}

// NegBinomialCdf returns P(X <= k) = I_p(r, k+1): k failures before the r-th success. Whole k >= 0, r > 0, p in [0,1].
func NegBinomialCdf[T Float](k, r, p T) (T, error) {
	if err := checkWhole("k", k); err != nil {
		return 0, err
	}
	if err := checkPositive("r", r); err != nil {
		return 0, err
	}
	if err := checkRange("p", p, 0, 1); err != nil {
		return 0, err
	}
	return BetaInc(r, k+1, p)
}
