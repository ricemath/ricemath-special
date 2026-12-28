package special

import "math"

// Fresnel integrals and the sine, cosine, hyperbolic sine and hyperbolic cosine integrals.
// This is a native port of the Rust modules fresnel and trig_integrals: the same series, the same
// Chebyshev tables (fresnel_trig_consts.go) and the same change points. The work is done in float64
// and the result is rounded to T.

const (
	fresnelSeriesLimit = 1.0
	fresnelHalfLimit   = 1e17
	trigSeriesLimit    = 5.0
	hyperbolicLimit    = 4.0
	auxStart           = 1.0
	e1Limit            = 40.0
)

// FresnelPair holds S(x) and C(x) of the Fresnel integrals.
type FresnelPair[T Float] struct{ S, C T }

// SinCosPair holds Si(x) and Ci(x).
type SinCosPair[T Float] struct{ Si, Ci T }

func clenshaw(c []float64, t float64) float64 {
	if len(c) == 0 {
		return 0
	}
	b1, b2 := 0.0, 0.0
	for i := len(c) - 1; i >= 1; i-- {
		b0 := 2*t*b1 - b2 + c[i]
		b2, b1 = b1, b0
	}
	return t*b1 - b2 + c[0]
}

func fitted(edges []float64, rows [][]float64, tail []float64, power int, x float64) float64 {
	for i := 0; i+1 < len(edges) && i < len(rows); i++ {
		a, b := edges[i], edges[i+1]
		if x < b {
			return clenshaw(rows[i], (2*x-a-b)/(b-a))
		}
	}
	edge := edges[len(edges)-1]
	var u, umax float64
	switch power {
	case 1:
		u, umax = 1/x, 1/edge
	case 2:
		u, umax = (1/x)*(1/x), (1/edge)*(1/edge)
	default:
		a, b := (1/x)*(1/x), (1/edge)*(1/edge)
		u, umax = a*a, b*b
	}
	return clenshaw(tail, 2*u/umax-1)
}

func twoProd(a, b float64) (prod, errTerm float64) {
	split := func(x float64) (float64, float64) {
		c := 134217729.0 * x
		hi := c - (c - x)
		return hi, x - hi
	}
	p := a * b
	ah, al := split(a)
	bh, bl := split(b)
	return p, ((ah*bh - p) + ah*bl + al*bh) + al*bl
}

// sinCosW returns sin(pi x^2/2) and cos(pi x^2/2) for 0 <= x < 1e150.
func sinCosW(x float64) (sinW, cosW float64) {
	p, e := twoProd(x, x)
	hi, lo := 0.5*p, 0.5*e
	r := hi - 2*math.Floor(0.5*hi)
	angle := r + lo
	return sinPi(angle), cosPi(angle)
}

func fresnelSeries(x float64) (fresC, fresS float64) {
	w := math.Pi / 2 * x * x
	w2 := w * w
	tc, sc := 1.0, 1.0
	ts, ss := w, w/3
	for n := 1; n < 60; n++ {
		m := float64(2 * n)
		q := float64(4 * n)
		tc *= -w2 / ((m - 1) * m)
		sc += tc / (q + 1)
		ts *= -w2 / (m * (m + 1))
		ss += ts / (q + 3)
		if math.Abs(tc) <= 1e-19*math.Abs(sc) && math.Abs(ts) <= 1e-19*math.Abs(ss) {
			break
		}
	}
	return x * ss, x * sc
}

func fresnelAuxF(x float64) float64 {
	return fitted(fresnelEdges, fresnelC0, fresnelT0, 4, x) / (math.Pi * x)
}

func fresnelAuxG(x float64) float64 {
	return fitted(fresnelEdges, fresnelC1, fresnelT1, 4, x) / (math.Pi * x) / (math.Pi * x) / x
}

// fresnelPos returns S and C for x >= 0.
func fresnelPos(x float64) (fresC, fresS float64) {
	if x < fresnelSeriesLimit {
		return fresnelSeries(x)
	}
	if x >= fresnelHalfLimit {
		return 0.5, 0.5
	}
	sn, cs := sinCosW(x)
	f, g := fresnelAuxF(x), fresnelAuxG(x)
	return 0.5 - f*cs - g*sn, 0.5 + f*sn - g*cs
}

// FresnelC returns the dimensionless Fresnel integral C(x), the integral from 0 to x of cos(pi t^2/2) dt.
// It is odd and tends to 1/2 for large x. An error InvalidInput "x" means that x is NaN or infinite.
func FresnelC[T Float](x T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	v := float64(x)
	_, c := fresnelPos(math.Abs(v))
	return fromF64[T](math.Copysign(c, v)), nil
}

// FresnelS returns the dimensionless Fresnel integral S(x), the integral from 0 to x of sin(pi t^2/2) dt.
// It is odd and tends to 1/2 for large x. An error InvalidInput "x" means that x is NaN or infinite.
func FresnelS[T Float](x T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	v := float64(x)
	s, _ := fresnelPos(math.Abs(v))
	return fromF64[T](math.Copysign(s, v)), nil
}

// Fresnel returns S(x) and C(x) together. An error InvalidInput "x" means that x is NaN or infinite.
func Fresnel[T Float](x T) (FresnelPair[T], error) {
	if err := checkFinite("x", x); err != nil {
		return FresnelPair[T]{}, err
	}
	v := float64(x)
	s, c := fresnelPos(math.Abs(v))
	return FresnelPair[T]{S: fromF64[T](math.Copysign(s, v)), C: fromF64[T](math.Copysign(c, v))}, nil
}

// FresnelF returns the auxiliary function f(x) of DLMF 7.2.10 for finite x >= 0.
// An error InvalidInput "x" means that x is NaN, infinite or negative.
func FresnelF[T Float](x T) (T, error) {
	if err := checkNonNegative("x", x); err != nil {
		return 0, err
	}
	v := float64(x)
	if v < fresnelSeriesLimit {
		return fromF64[T](fitted(fsmallEdges, fsmallC0, nil, 1, v)), nil
	}
	return fromF64[T](fresnelAuxF(v)), nil
}

// FresnelG returns the auxiliary function g(x) of DLMF 7.2.11 for finite x >= 0.
// An error InvalidInput "x" means that x is NaN, infinite or negative.
func FresnelG[T Float](x T) (T, error) {
	if err := checkNonNegative("x", x); err != nil {
		return 0, err
	}
	v := float64(x)
	if v < fresnelSeriesLimit {
		return fromF64[T](fitted(fsmallEdges, fsmallC1, nil, 1, v)), nil
	}
	return fromF64[T](fresnelAuxG(v)), nil
}

func trigAuxF(x float64) float64 { return fitted(trigEdges, trigC0, trigT0, 2, x) / x }
func trigAuxG(x float64) float64 { return fitted(trigEdges, trigC1, trigT1, 2, x) / x / x }

// trigSeries runs the power series of Si (neg, odd), Shi (odd), Cin (neg) or Chin (neither).
// An odd series returns x times the sum.
func trigSeries(x float64, neg, odd bool) float64 {
	x2 := x * x
	t, sum := 1.0, 0.0
	if odd {
		sum = 1
	}
	for n := 1; n < 60; n++ {
		m := float64(2 * n)
		den, div := (m-1)*m, m
		if odd {
			den, div = m*(m+1), m+1
		}
		if neg {
			t *= -x2 / den
		} else {
			t *= x2 / den
		}
		if odd || !neg {
			sum += t / div
		} else {
			sum -= t / div
		}
		if math.Abs(t) <= 1e-19*math.Abs(sum) {
			break
		}
	}
	if odd {
		return x * sum
	}
	return sum
}

func siPos(x float64) float64 {
	if x < trigSeriesLimit {
		return trigSeries(x, true, true)
	}
	return math.Pi/2 - trigAuxF(x)*math.Cos(x) - trigAuxG(x)*math.Sin(x)
}

func smallSiPos(x float64) float64 {
	if x < auxStart {
		return trigSeries(x, true, true) - math.Pi/2
	}
	return -trigAuxF(x)*math.Cos(x) - trigAuxG(x)*math.Sin(x)
}

func cinPos(x float64) float64 {
	if x < trigSeriesLimit {
		return trigSeries(x, true, false)
	}
	return eulerGamma + math.Log(x) - ciPos(x)
}

func ciPos(x float64) float64 {
	if x < auxStart {
		return eulerGamma + math.Log(x) - trigSeries(x, true, false)
	}
	return trigAuxF(x)*math.Sin(x) - trigAuxG(x)*math.Cos(x)
}

func eiScaledFit(x float64) float64 { return fitted(eiEdges, eiC0, eiT0, 1, x) }

func hyperBig(x, sign float64) float64 {
	half := math.Exp(0.5 * x)
	main := half * eiScaledFit(x) / (2 * x) * half
	if x >= e1Limit {
		return main
	}
	e1, err := ExpintE1(x)
	if err != nil {
		e1 = 0
	}
	return main + sign*0.5*e1
}

func shiPos(x float64) float64 {
	if x < hyperbolicLimit {
		return trigSeries(x, false, true)
	}
	return hyperBig(x, 1)
}

func chiPos(x float64) float64 {
	if x < hyperbolicLimit {
		return eulerGamma + math.Log(x) + trigSeries(x, false, false)
	}
	return hyperBig(x, -1)
}

// SinIntegral returns Si(x), the integral from 0 to x of sin t / t dt, for finite x. It is odd.
// An error InvalidInput "x" means that x is NaN or infinite.
func SinIntegral[T Float](x T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	v := float64(x)
	return fromF64[T](math.Copysign(siPos(math.Abs(v)), v)), nil
}

// SinIntegralSi returns si(x) = Si(x) - pi/2 for finite x, without the loss of digits for large x.
// An error InvalidInput "x" means that x is NaN or infinite.
func SinIntegralSi[T Float](x T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	v := float64(x)
	if v >= 0 {
		return fromF64[T](smallSiPos(v)), nil
	}
	return fromF64[T](-smallSiPos(-v) - math.Pi), nil
}

// CosIntegral returns Ci(x) for finite x > 0.
// An error InvalidInput "x" means that x is NaN, infinite or not above 0.
func CosIntegral[T Float](x T) (T, error) {
	if err := checkPositive("x", x); err != nil {
		return 0, err
	}
	return fromF64[T](ciPos(float64(x))), nil
}

// CosIntegralCin returns Cin(x) = gamma + ln x - Ci(x), an even function, for finite x.
// An error InvalidInput "x" means that x is NaN or infinite.
func CosIntegralCin[T Float](x T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	v := math.Abs(float64(x))
	if v == 0 {
		return 0, nil
	}
	return fromF64[T](cinPos(v)), nil
}

// SinhIntegral returns Shi(x) for finite x. It is odd. An error InvalidInput "x" means that x is NaN
// or infinite; an error NoValue means that the result is too large (x past about 713).
func SinhIntegral[T Float](x T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	v := float64(x)
	return value(fromF64[T](math.Copysign(shiPos(math.Abs(v)), v)))
}

// CoshIntegral returns Chi(x) for finite x > 0. An error InvalidInput "x" means that x is NaN,
// infinite or not above 0; an error NoValue means that the result is too large (x past about 713).
func CoshIntegral[T Float](x T) (T, error) {
	if err := checkPositive("x", x); err != nil {
		return 0, err
	}
	return value(fromF64[T](chiPos(float64(x))))
}

// SinCosIntegral returns Si(x) and Ci(x) together for finite x > 0.
// An error InvalidInput "x" means that x is NaN, infinite or not above 0.
func SinCosIntegral[T Float](x T) (SinCosPair[T], error) {
	if err := checkPositive("x", x); err != nil {
		return SinCosPair[T]{}, err
	}
	v := float64(x)
	return SinCosPair[T]{Si: fromF64[T](siPos(v)), Ci: fromF64[T](ciPos(v))}, nil
}

// TrigIntegralF returns the auxiliary function f(x) of DLMF 6.2.17 for finite x > 0.
// An error InvalidInput "x" means that x is NaN, infinite or not above 0.
func TrigIntegralF[T Float](x T) (T, error) {
	if err := checkPositive("x", x); err != nil {
		return 0, err
	}
	v := float64(x)
	if v >= auxStart {
		return fromF64[T](trigAuxF(v)), nil
	}
	return fromF64[T](ciPos(v)*math.Sin(v) - smallSiPos(v)*math.Cos(v)), nil
}

// TrigIntegralG returns the auxiliary function g(x) of DLMF 6.2.18 for finite x > 0.
// An error InvalidInput "x" means that x is NaN, infinite or not above 0.
func TrigIntegralG[T Float](x T) (T, error) {
	if err := checkPositive("x", x); err != nil {
		return 0, err
	}
	v := float64(x)
	if v >= auxStart {
		return fromF64[T](trigAuxG(v)), nil
	}
	return fromF64[T](-ciPos(v)*math.Cos(v) - smallSiPos(v)*math.Sin(v)), nil
}
