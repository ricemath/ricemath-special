package special

func expLnGammaRatio[T Float](a, b T) T {
	if a < 10 || b < 10 {
		return exp(lnGammaCore(a) - lnGammaCore(b))
	}
	if a >= b {
		return exp(lnGammaDifference(b, a-b))
	}
	return exp(-lnGammaDifference(a, b-a))
}

// GammaRatio returns Gamma(a)/Gamma(b), dimensionless, without overflow of the parts. Errors: InvalidInputError for nonpositive or nonfinite a then b; NoValueError for overflow.
func GammaRatio[T Float](a, b T) (T, error) {
	if err := checkPairPositive(a, b); err != nil {
		return 0, err
	}
	limit := gammaLimit[T]() - 2
	if a < limit && b < limit {
		return value(gammaCore(a) / gammaCore(b))
	}
	return value(expLnGammaRatio(a, b))
}

func checkPochhammer[T Float](x, n T) error {
	if err := checkPositive("x", x); err != nil {
		return err
	}
	return checkNonNegative("n", n)
}

// Pochhammer returns (x)_n = Gamma(x+n)/Gamma(x), dimensionless, preserving the increment n. Errors: InvalidInputError for nonfinite or nonpositive x then nonfinite or negative n; NoValueError for overflow.
func Pochhammer[T Float](x, n T) (T, error) {
	if err := checkPochhammer(x, n); err != nil {
		return 0, err
	}
	if n == 0 {
		return value(T(1))
	}
	k, w, p := shift(x), x+n, T(1)
	for i := 1; i < k; i++ {
		p *= (x + T(i)) / (w + T(i))
	}
	v := p * exp(lnGammaDifference(x+T(k), n))
	if k > 0 {
		return value(T(v * (x / w)))
	}
	return value(v)
}

func checkBinomial[T Float](n, k T) error {
	if err := checkFinite("n", n); err != nil {
		return err
	}
	if err := checkFinite("k", k); err != nil {
		return err
	}
	if n <= -1 {
		return &InvalidInputError{Name: "n", Reason: "requires n > -1, k > -1 and n - k > -1"}
	}
	if k <= -1 || n-k <= -1 {
		return &InvalidInputError{Name: "k", Reason: "requires n > -1, k > -1 and n - k > -1"}
	}
	return nil
}

// Binomial returns C(n,k) = 1/((n+1) B(n-k+1,k+1)), dimensionless, for real arguments. Errors: InvalidInputError for nonfinite n then k, or n when n <= -1, then k when k <= -1 or n-k <= -1; NoValueError for overflow.
func Binomial[T Float](n, k T) (T, error) {
	if err := checkBinomial(n, k); err != nil {
		return 0, err
	}
	if k == 0 || k == n {
		return 1, nil
	}
	b, err := Beta(n-k+1, k+1)
	if err != nil {
		return 0, err
	}
	result := 1 / T((n+1)*b)
	if b == 0 {
		l, e := LnBinomial(n, k)
		if e != nil {
			return 0, e
		}
		result = exp(l)
	}
	if n >= 0 && n <= 30 && n == floor(n) && k == floor(k) {
		result = round(result)
	}
	return value(result)
}

// LnBinomial returns ln C(n,k) = -ln(n+1)-ln B(n-k+1,k+1), dimensionless. Errors: InvalidInputError for nonfinite n then k, or n when n <= -1, then k when k <= -1 or n-k <= -1; NoValueError for a nonfinite result; endpoints return exactly zero.
func LnBinomial[T Float](n, k T) (T, error) {
	if err := checkBinomial(n, k); err != nil {
		return 0, err
	}
	if k == 0 || k == n {
		return 0, nil
	}
	b, err := LnBeta(n-k+1, k+1)
	if err != nil {
		return 0, err
	}
	return value(-ln(n+1) - b)
}

// LnPochhammer returns ln((x)_n) = ln Gamma(x+n)-ln Gamma(x), dimensionless. Errors: InvalidInputError for nonfinite or nonpositive x then nonfinite or negative n; NoValueError for a nonfinite result; real n >= 0 is allowed and n = 0 returns zero.
func LnPochhammer[T Float](x, n T) (T, error) {
	if err := checkPochhammer(x, n); err != nil {
		return 0, err
	}
	if n == 0 {
		return 0, nil
	}
	k := shift(x)
	result := lnGammaDifference(x+T(k), n)
	for i := 0; i < k; i++ {
		base := x + T(i)
		ratio := n / base
		correction := ln1p(ratio)
		if !isFinite(ratio) {
			correction = ln(base+n) - ln(base)
		}
		result -= correction
	}
	return value(result)
}
