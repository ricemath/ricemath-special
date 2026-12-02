package special

import "math"

// Constants copied mechanically from the generated Rust method constants.
const piSquared = 9.869_604_401_089_358

var digammaAsymptotic = [...]float64{
	0.083_333_333_333_333_33,
	-0.008_333_333_333_333_333,
	0.003_968_253_968_253_968,
	-0.004_166_666_666_666_667,
	0.007_575_757_575_757_576,
	-0.021_092_796_092_796_094,
	0.083_333_333_333_333_33,
	-0.443_259_803_921_568_6,
}

var trigammaAsymptotic = [...]float64{
	0.166_666_666_666_666_66,
	-0.033_333_333_333_333_33,
	0.023_809_523_809_523_808,
	-0.033_333_333_333_333_33,
	0.075_757_575_757_575_76,
	-0.253_113_553_113_553_1,
	1.166_666_666_666_666_7,
	-7.092_156_862_745_098,
}

// Digamma returns psi(x) = d ln Gamma(x)/dx, dimensionless.
// InvalidInputError names nonfinite x; NoValueError reports poles or overflow.
func Digamma[T Float](x T) (T, error) { return gammaResult(x, digammaCore[T]) }

func digammaCore[T Float](x T) T {
	if x < 0 {
		return digammaCore(1-x) - T(T(math.Pi)*cosPi(x))/sinPi(x)
	}
	n := shift(x)
	s := T(0)
	for i := 0; i < n; i++ {
		s += 1 / (x + T(i))
	}
	z := x + T(n)
	r := 1 / T(z*z)
	asym := ln(z) - .5/z - T(r*poly(digammaAsymptotic[:], r))
	return asym - s
}

// Trigamma returns psi'(x) = d² ln Gamma(x)/dx², dimensionless.
// InvalidInputError names nonfinite x; NoValueError reports poles or overflow.
func Trigamma[T Float](x T) (T, error) { return gammaResult(x, trigammaCore[T]) }

func trigammaCore[T Float](x T) T {
	if x < 0 {
		t, s := trigammaCore(1-x), sinPi(x)
		return -t + T(piSquared)/T(s*s)
	}
	n := shift(x)
	s := T(0)
	for i := 0; i < n; i++ {
		u := 1 / (x + T(i))
		s += T(u * u)
	}
	z := x + T(n)
	r, u := 1/T(z*z), 1/z
	asym := u + T(T(.5*u)*u) + T(T(u*r)*poly(trigammaAsymptotic[:], r))
	return asym + s
}

// Polygamma returns the order n derivative of psi(x), dimensionless, for n <= 64.
// Orders 0 and 1 delegate to Digamma and Trigamma. InvalidInputError names n
// before x; higher orders require positive x. NoValueError reports poles or overflow.
func Polygamma[T Float](n uint32, x T) (T, error) {
	if n == 0 {
		return Digamma(x)
	}
	if n == 1 {
		return Trigamma(x)
	}
	if n > 64 {
		return 0, &InvalidInputError{Name: "n", Reason: "must be at most 64"}
	}
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	if isPole(x) {
		return 0, &NoValueError{Reason: "the argument is a pole of the function"}
	}
	if x < 0 {
		return 0, &InvalidInputError{Name: "x", Reason: "must be greater than 0"}
	}
	steps := uint32(0)
	sum := T(0)
	target := T(10 + float64(n))
	for x+T(steps) < target {
		u := 1 / (x + T(steps))
		sum += factorialPower(n, u)
		steps++
	}
	u := 1 / (x + T(steps))
	base := factorialPower(n-1, u)
	asym := base + T(.5*T(base*T(T(n)*u)))
	term := base
	for index, b := range trigammaAsymptotic {
		j := uint32(index + 1)
		term *= T(T(T(n+2*j-2)*u) / T(2*j-1))
		term *= T(T(T(n+2*j-1)*u) / T(2*j))
		asym += T(T(b) * term)
	}
	result := asym + sum
	if n%2 == 0 {
		result = -result
	}
	return value(result)
}

func factorialPower[T Float](n uint32, u T) T {
	product := u
	for j := uint32(1); j <= n; j++ {
		product *= T(T(j) * u)
	}
	return product
}

// HurwitzZeta returns sum (q+k)^(-s), k >= 0, dimensionless.
// InvalidInputError checks finite s > 1 before finite q > 0;
// NoValueError reports overflow.
func HurwitzZeta[T Float](s, q T) (T, error) {
	if err := checkFinite("s", s); err != nil {
		return 0, err
	}
	if s <= 1 {
		return 0, &InvalidInputError{Name: "s", Reason: "must be greater than 1"}
	}
	if err := checkPositive("q", q); err != nil {
		return 0, err
	}
	return value(zetaSum(s, q, s-1))
}

func zetaSum[T Float](s, q, poleDistance T) T {
	sum := T(0)
	n := uint32(0)
	for q+T(n) < 10+s {
		term := powf(q+T(n), -s)
		sum += term
		if !isFinite(sum) || term == 0 {
			return sum
		}
		n++
	}
	z := q + T(n)
	power := powf(z, -s)
	sum += powf(z, 1-s)/poleDistance + T(.5*power)
	term := T(power * T(s/z/2))
	for index, b := range trigammaAsymptotic {
		j := uint32(index + 1)
		sum += T(T(b) * term)
		m := T(2 * j)
		term *= ((s + m - 1) / z / (m + 1))
		term *= ((s + m) / z / (m + 2))
	}
	return sum
}

// Zeta returns the real continuation of sum k^(-s), k >= 1, dimensionless.
// InvalidInputError names nonfinite s; NoValueError reports the pole at 1 or overflow.
func Zeta[T Float](s T) (T, error) {
	if err := checkFinite("s", s); err != nil {
		return 0, err
	}
	if s == 1 {
		return 0, &NoValueError{Reason: "the argument is a pole of the function"}
	}
	if s >= 0 {
		return value(zetaSum(s, 1, s-1))
	}
	if abs(s) < epsilon[T]() {
		return -.5, nil
	}
	half := T(s * .5)
	if half == floor(half) {
		return 0, nil
	}
	sine := sinPi(half)
	log := T(s*ln(T(2))) + T((s-1)*T(lnPi)) + ln(abs(sine)) + lnGammaCore(1-s) + ln(zetaSum(1-s, 1, -s))
	return value(copysign(exp(log), sine))
}

// Zetac returns zeta(s)-1, dimensionless, preserving small positive tails.
// InvalidInputError names nonfinite s; NoValueError reports the pole at 1 or overflow.
func Zetac[T Float](s T) (T, error) {
	if err := checkFinite("s", s); err != nil {
		return 0, err
	}
	if s >= 2 {
		return value(zetaSum(s, 2, s-1))
	}
	z, err := Zeta(s)
	if err != nil {
		return 0, err
	}
	return value(z - 1)
}

// Dilog returns Li_2(x), the integral of -ln(1-x)/x, dimensionless.
// InvalidInputError names nonfinite x or x > 1; NoValueError reports overflow.
func Dilog[T Float](x T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	if x > 1 {
		return 0, &InvalidInputError{Name: "x", Reason: "must be at most 1"}
	}
	sixth := T(piSquared) / 6
	if x == 1 {
		return sixth, nil
	}
	if x < -1 {
		log := ln(-x)
		d, err := Dilog(1 / x)
		if err != nil {
			return 0, err
		}
		return value(-sixth - T(T(.5*log)*log) - d)
	}
	if x < -.5 {
		log := ln1p(-x)
		d, err := Dilog(x / (x - 1))
		if err != nil {
			return 0, err
		}
		return value(-d - T(T(.5*log)*log))
	}
	if x > .5 {
		d, err := Dilog(1 - x)
		if err != nil {
			return 0, err
		}
		return value(sixth - T(ln(x)*ln1p(-x)) - d)
	}
	sum, power := x, x
	for n := uint32(2); n <= 128; n++ {
		power *= x
		index := T(n)
		term := power / T(index*index)
		next := sum + term
		if next == sum {
			return sum, nil
		}
		sum = next
	}
	return value(sum)
}

// DirichletEta returns (1-2^(1-s))*zeta(s), dimensionless, with eta(1)=ln(2).
// InvalidInputError names nonfinite s; NoValueError reports factor or result overflow.
func DirichletEta[T Float](s T) (T, error) {
	if err := checkFinite("s", s); err != nil {
		return 0, err
	}
	logTwo := ln(T(2))
	if s == 1 {
		return logTwo, nil
	}
	z, err := Zeta(s)
	if err != nil {
		return 0, err
	}
	if z == 0 {
		return 0, nil
	}
	return value(-expM1(T((1-s)*logTwo)) * z)
}
