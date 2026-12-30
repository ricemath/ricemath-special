package special

import "math"

// This file ports src/stable.rs. Each function is the same algorithm as the Rust one.

func stableBad(n, reason string) error { return &InvalidInputError{Name: n, Reason: reason} }

func inf[T Float](sign int) T { return T(math.Inf(sign)) }
func nan[T Float]() T         { return T(math.NaN()) }
func ln2[T Float]() T         { return T(math.Ln2) }
func maxValue[T Float]() T {
	return fromF64[T](choose(is32[T](), float64(math.MaxFloat32), math.MaxFloat64))
}

// Log1pExp returns ln(1 + e^x) without overflow, dimensionless. All x are valid; NaN gives NaN.
func Log1pExp[T Float](x T) T {
	if x > 0 {
		return x + ln1p(exp(-x))
	}
	return ln1p(exp(x))
}

// Log1mExp returns ln(1 - e^x) for x <= 0, dimensionless; x = 0 gives -Inf. Errors: InvalidInputError for NaN or x > 0.
func Log1mExp[T Float](x T) (T, error) {
	if isNaN(x) || x > 0 {
		return 0, stableBad("x", "must be at most 0")
	}
	if x == 0 {
		return inf[T](-1), nil
	}
	if x > -ln2[T]() {
		return ln(-expM1(x)), nil
	}
	return ln1p(-exp(x)), nil
}

// LogAddExp returns ln(e^a + e^b) without overflow, dimensionless. NaN in gives NaN out.
func LogAddExp[T Float](a, b T) T {
	if isNaN(a) || isNaN(b) {
		return nan[T]()
	}
	if a == b {
		return a + ln2[T]()
	}
	return fmax(a, b) + Log1pExp(-abs(a-b))
}

// LogSubExp returns ln(e^a - e^b) for a >= b, dimensionless; a = b gives -Inf.
// Errors: InvalidInputError for NaN, a < b, and a = b = +Inf.
func LogSubExp[T Float](a, b T) (T, error) {
	if isNaN(a) || isNaN(b) {
		return 0, stableBad("a", "must not be NaN")
	}
	if a < b {
		return 0, stableBad("b", "must not be above a")
	}
	if a == b {
		if math.IsInf(float64(a), 1) {
			return 0, stableBad("a", "a = b = +infinity has no value")
		}
		return inf[T](-1), nil
	}
	if math.IsInf(float64(b), -1) {
		return a, nil
	}
	d, err := Log1mExp(b - a)
	if err != nil {
		return 0, err
	}
	return a + d, nil
}

// LogSumExp returns ln(sum e^x_i), dimensionless. The empty slice gives -Inf, a +Inf member gives +Inf, a NaN member gives NaN.
func LogSumExp[T Float](xs []T) T {
	m, at := inf[T](-1), 0
	for i, x := range xs {
		if isNaN(x) {
			return nan[T]()
		}
		if x > m {
			m, at = x, i
		}
	}
	if !isFinite(m) {
		return m
	}
	var rest T
	for i, x := range xs {
		if i != at {
			rest += exp(x - m)
		}
	}
	return m + ln1p(rest)
}

// WeightedSum is the result of LogSumExpWeighted: Log is ln|s| and Sign is 1, -1, or 0 when s = 0.
type WeightedSum[T Float] struct{ Log, Sign T }

// LogSumExpWeighted returns ln|s| and the sign of s for s = sum w_i e^(x_i).
// Errors: InvalidInputError when the slices differ in length or a value is NaN.
func LogSumExpWeighted[T Float](xs, weights []T) (WeightedSum[T], error) {
	if len(xs) != len(weights) {
		return WeightedSum[T]{}, stableBad("weights", "must have the length of xs")
	}
	m := inf[T](-1)
	for i, x := range xs {
		w := weights[i]
		if isNaN(x) || isNaN(w) {
			return WeightedSum[T]{}, stableBad("xs", "must not be NaN")
		}
		if w != 0 && x > m {
			m = x
		}
	}
	zero := WeightedSum[T]{Log: inf[T](-1)}
	if math.IsInf(float64(m), -1) {
		return zero, nil
	}
	plus := math.IsInf(float64(m), 1)
	var s T
	for i, x := range xs {
		if plus {
			if x == m {
				s += weights[i]
			}
		} else {
			s += T(weights[i] * exp(x-m))
		}
	}
	var sign T
	switch {
	case s > 0:
		sign = 1
	case s < 0:
		sign = -1
	default:
		return zero, nil
	}
	if plus {
		return WeightedSum[T]{Log: m, Sign: sign}, nil
	}
	return WeightedSum[T]{Log: m + ln(abs(s)), Sign: sign}, nil
}

// Logit returns ln(p / (1 - p)) for 0 <= p <= 1, dimensionless; p = 0 gives -Inf and p = 1 gives +Inf.
// Errors: InvalidInputError for NaN or p outside [0, 1].
func Logit[T Float](p T) (T, error) {
	if isNaN(p) || p < 0 || p > 1 {
		return 0, stableBad("p", "must be in [0, 1]")
	}
	if p == 0 {
		return inf[T](-1), nil
	}
	if p == 1 {
		return inf[T](1), nil
	}
	if p >= 0.25 && p <= 0.75 {
		return ln1p((p + p - 1) / (1 - p)), nil
	}
	return ln(p / (1 - p)), nil
}

// Expit returns the logistic function 1 / (1 + e^-x), dimensionless, without overflow.
func Expit[T Float](x T) T {
	if x >= 0 {
		return 1 / (1 + exp(-x))
	}
	e := exp(x)
	return e / (1 + e)
}

// LogExpit returns ln(Expit(x)) = -Log1pExp(-x), dimensionless.
func LogExpit[T Float](x T) T { return -Log1pExp(-x) }

// Xlogy returns x ln y, and 0 when x = 0 (also for y = 0). NaN in gives NaN out.
func Xlogy[T Float](x, y T) T {
	if isNaN(x) || isNaN(y) {
		return nan[T]()
	}
	if x == 0 {
		return 0
	}
	return T(x * ln(y))
}

// Xlog1py returns x ln(1 + y), and 0 when x = 0. NaN in gives NaN out.
func Xlog1py[T Float](x, y T) T {
	if isNaN(x) || isNaN(y) {
		return nan[T]()
	}
	if x == 0 {
		return 0
	}
	return T(x * ln1p(y))
}

// Entr returns the entropy term -x ln x for x > 0, 0 for x = 0 and -Inf for x < 0.
func Entr[T Float](x T) T {
	switch {
	case isNaN(x):
		return nan[T]()
	case x > 0:
		return -T(x * ln(x))
	case x == 0:
		return 0
	}
	return inf[T](-1)
}

// RelEntr returns x ln(x / y) for x > 0 and y > 0, 0 for x = 0 and y >= 0, and +Inf otherwise.
func RelEntr[T Float](x, y T) T {
	if isNaN(x) || isNaN(y) {
		return nan[T]()
	}
	if x > 0 && y > 0 {
		r := x / y
		var l T
		switch {
		case r > 0.5 && r < 2:
			l = ln1p((x - y) / y)
		case isFinite(r) && r > minPositive[T]():
			l = ln(r)
		default:
			l = ln(x) - ln(y)
		}
		return T(x * l)
	}
	if x == 0 && y >= 0 {
		return 0
	}
	return inf[T](1)
}

// Sinc returns sin(x) / x with Sinc(0) = 1, x in radian. The NumPy form is SincPi.
func Sinc[T Float](x T) T {
	switch {
	case x == 0:
		return 1
	case isNaN(x):
		return nan[T]()
	case !isFinite(x):
		return 0
	}
	return T(sinAcc(float64(x))) / x
}

// SincPi returns sin(pi x) / (pi x) with SincPi(0) = 1 and exact zeros at the whole numbers other than 0; x in half turns.
func SincPi[T Float](x T) T {
	switch {
	case x == 0:
		return 1
	case isNaN(x):
		return nan[T]()
	case !isFinite(x):
		return 0
	}
	r := x - 2*round(x/2)
	a := abs(r)
	if a == 0 || a == 1 {
		return 0
	}
	t := r
	if a > 0.5 {
		t = copysign(1-a, r)
	}
	pi := T(math.Pi)
	return sin(T(pi*t)) / T(pi*x)
}

// Cosm1 returns cos(x) - 1 = -2 sin²(x/2) without cancellation, x in radian.
func Cosm1[T Float](x T) T {
	s := T(sinAcc(float64(x * 0.5)))
	return -T(T(2*s) * s)
}

// Exprel returns (e^x - 1) / x with Exprel(0) = 1, dimensionless.
func Exprel[T Float](x T) T {
	if x == 0 {
		return 1
	}
	if isNaN(x) {
		return nan[T]()
	}
	if x > choose(is32[T](), T(80), T(700)) {
		if x == inf[T](1) {
			return x
		}
		h := exp(x * 0.5)
		return h / x * h
	}
	return expM1(x) / x
}

// Powm1 returns x^y - 1 without cancellation. Errors: InvalidInputError for NaN, and for x < 0 with a y that is not a whole number.
func Powm1[T Float](x, y T) (T, error) {
	if isNaN(x) || isNaN(y) {
		return 0, stableBad("x", "must not be NaN")
	}
	if y == 0 || x == 1 {
		return 0, nil
	}
	if x < 0 {
		if isFinite(y) && y == floor(y) {
			return T(powm1Acc(float64(x), float64(y))), nil
		}
		return 0, stableBad("x", "must not be negative unless y is a whole number")
	}
	if x > 0 && isFinite(x) && isFinite(y) {
		l := T(y * ln(x))
		if abs(l) < 0.5 {
			return expM1(l), nil
		}
	}
	if x == 0 || !isFinite(x) || !isFinite(y) {
		return powf(x, y) - 1, nil
	}
	return T(powm1Acc(float64(x), float64(y))), nil
}

// Sqrt1pm1 returns sqrt(1 + x) - 1 for x >= -1. Errors: InvalidInputError for NaN and x < -1.
func Sqrt1pm1[T Float](x T) (T, error) {
	if isNaN(x) || x < -1 {
		return 0, stableBad("x", "must be at least -1")
	}
	if math.IsInf(float64(x), 1) {
		return x, nil
	}
	return x / (sqrt(1+x) + 1), nil
}

// Log1pmx returns ln(1 + x) - x for x > -1; +Inf gives -Inf. Errors: InvalidInputError for NaN and x <= -1.
func Log1pmx[T Float](x T) (T, error) {
	if isNaN(x) || x <= -1 {
		return 0, stableBad("x", "must be above -1")
	}
	if math.IsInf(float64(x), 1) {
		return -x, nil
	}
	if abs(x) < 0.5 {
		ax := abs(x)
		stop := T(epsilon[T]() * 0.01)
		n, p := 0, ax
		for p > stop && n < 200 {
			p = T(p * ax)
			n++
		}
		var acc T
		for k := n + 2; k >= 2; k-- {
			acc = 1/T(k) - T(x*acc)
		}
		return -T(T(x*x) * acc), nil
	}
	return ln1p(x) - x, nil
}

// Hypot3 returns sqrt(x² + y² + z²) without overflow or underflow.
func Hypot3[T Float](x, y, z T) T {
	a, b, c := abs(x), abs(y), abs(z)
	if math.IsInf(float64(a), 1) || math.IsInf(float64(b), 1) || math.IsInf(float64(c), 1) {
		return inf[T](1)
	}
	if isNaN(a) || isNaN(b) || isNaN(c) {
		return nan[T]()
	}
	m := fmax(fmax(a, b), c)
	if m == 0 {
		return 0
	}
	if m < sqrt(maxValue[T]())/4 && m > T(sqrt(minPositive[T]())*4)/epsilon[T]() {
		return sqrt(T(a*a) + T(b*b) + T(c*c))
	}
	p, q, r := a/m, b/m, c/m
	return T(m * sqrt(T(p*p)+T(q*q)+T(r*r)))
}
