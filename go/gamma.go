package special

import "math"

// Constants copied mechanically from the generated Rust method constants.
const (
	lnSqrt2Pi  = 0.918_938_533_204_672_8
	sqrt2Pi    = 2.506_628_274_631_000_7
	lnPi       = 1.144_729_885_849_400_2
	eulerGamma = 0.577_215_664_901_532_9
)

var stirling = [...]float64{
	0.083_333_333_333_333_33,
	-0.002_777_777_777_777_778,
	0.000_793_650_793_650_793_7,
	-0.000_595_238_095_238_095_3,
	0.000_841_750_841_750_841_7,
	-0.001_917_526_917_526_917_6,
	0.006_410_256_410_256_41,
	-0.029_550_653_594_771_242,
}

var lnGamma1pCoeffs = [...]float64{
	0.822_467_033_424_113_2,
	-0.400_685_634_386_531_43,
	0.270_580_808_427_784_54,
	-0.207_385_551_028_673_98,
	0.169_557_176_997_408_2,
	-0.144_049_896_768_846_1,
	0.125_509_669_524_743_04,
	-0.111_334_265_869_564_69,
	0.100_099_457_512_781_8,
	-0.090_954_017_145_829_04,
	0.083_353_840_546_109,
	-0.076_932_516_411_352_2,
	0.071_432_946_295_361_33,
	-0.066_668_705_882_420_46,
	0.062_500_955_141_213_04,
	-0.058_823_978_658_684_585,
	0.055_555_767_627_403_614,
	-0.052_631_679_379_616_66,
	0.050_000_047_698_101_69,
	-0.047_619_070_330_142_226,
	0.045_454_556_293_204_67,
	-0.043_478_266_053_040_26,
	0.041_666_669_150_341_21,
	-0.040_000_001_192_140_14,
	0.038_461_539_034_675_18,
	-0.037_037_037_312_989_324,
	0.035_714_285_847_333_355,
	-0.034_482_758_684_919_304,
	0.033_333_333_364_377_58,
}

func gammaLimit[T Float]() T   { return choose(is32[T](), T(36), T(172)) }
func isPole[T Float](x T) bool { return x <= 0 && floor(x) == x }
func sinPi[T Float](x T) T {
	r := x - T(2*round(T(x*.5)))
	if r > .5 {
		r = 1 - r
	} else if r < -0.5 {
		r = -1 - r
	}
	return sin(T(T(math.Pi) * r))
}

func cosPi[T Float](x T) T {
	r := abs(x - T(2*round(T(x*.5))))
	return sin(T(T(math.Pi) * (.5 - r)))
}

func poly[T Float](c []float64, r T) T {
	sum := T(0)
	for i := len(c) - 1; i >= 0; i-- {
		sum = T(sum*r) + T(c[i])
	}
	return sum
}
func stirlingSeries[T Float](x T) T { return poly(stirling[:], 1/T(x*x)) / x }
func stirlingGamma[T Float](x T) T {
	h := powf(x, T((x-.5)*.5))
	return T(T(T(h*exp(-x))*h)*T(sqrt2Pi)) * exp(stirlingSeries(x))
}

func shift[T Float](x T) int {
	if x >= 10 {
		return 0
	}
	return int(ceil(10 - x))
}

func lnGamma1p[T Float](a T) T {
	if abs(a) <= .25 {
		return a * (-T(eulerGamma) + T(a*poly(lnGamma1pCoeffs[:], a)))
	}
	return lnGammaCore(1 + a)
}

func lnGammaDifference[T Float](y, n T) T {
	w := y + n
	return T((y-.5)*ln1p(n/y)) + T(n*(ln(w)-1)) + stirlingSeries(w) - stirlingSeries(y)
}

func gammaCore[T Float](x T) T {
	limit := gammaLimit[T]()
	if x >= limit {
		return T(math.Inf(1))
	}
	if x >= 10 {
		return stirlingGamma(x)
	}
	if x > 0 {
		n := shift(x)
		p := x
		for i := 1; i < n; i++ {
			p *= x + T(i)
		}
		return stirlingGamma(x+T(n)) / p
	}
	y, s := 1-x, sinPi(x)
	if y < limit {
		return T(math.Pi) / T(s*gammaCore(y))
	}
	return copysign(exp(T(lnPi)-ln(abs(s))-lnGammaCore(y)), s)
}

func lnGammaCore[T Float](x T) T {
	if x >= 10 {
		lx := ln(x)
		return T(x*(lx-1)) - T(.5*lx) + T(lnSqrt2Pi) + stirlingSeries(x)
	}
	if x > 0 {
		if x < epsilon[T]() {
			return -ln(x) - T(T(eulerGamma)*x)
		}
		if abs(x-1) <= .25 {
			return lnGamma1p(x - 1)
		}
		if abs(x-2) <= .25 {
			return ln1p(x-2) + lnGamma1p(x-2)
		}
		return ln(gammaCore(x))
	}
	return T(lnPi) - ln(abs(sinPi(x))) - lnGammaCore(1-x)
}

func checkGamma[T Float](x T) error {
	if err := checkFinite("x", x); err != nil {
		return err
	}
	if isPole(x) {
		return &NoValueError{Reason: "the argument is a pole of the function"}
	}
	return nil
}

// Gamma returns Gamma(x), dimensionless. Errors: InvalidInputError for nonfinite x;
// NoValueError for a pole or overflow. Underflow returns the rounded value.
func Gamma[T Float](x T) (T, error) {
	if err := checkGamma(x); err != nil {
		return 0, err
	}
	return value(gammaCore(x))
}

// LnGamma returns ln|Gamma(x)|, dimensionless, using the natural logarithm.
// Errors: InvalidInputError for nonfinite x; NoValueError for a pole or overflow.
func LnGamma[T Float](x T) (T, error) {
	if err := checkGamma(x); err != nil {
		return 0, err
	}
	return value(lnGammaCore(x))
}

// GammaSign returns sign(Gamma(x)), dimensionless, either 1 or -1.
// Errors: InvalidInputError for nonfinite x; NoValueError for a pole.
func GammaSign[T Float](x T) (T, error) {
	if err := checkGamma(x); err != nil {
		return 0, err
	}
	return choose(x > 0 || sinPi(x) > 0, T(1), T(-1)), nil
}
