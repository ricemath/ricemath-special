// Package special provides float helpers. Exact operations Abs, Copysign, Floor, Ceil and Round match libm for both types.
// Sqrt is correctly rounded. The transcendental wrappers use Go math algorithms,
// not libm; float32 inputs are evaluated in float64 then rounded to float32.
// Their results agree with Rust within the shared fixture tolerances.
//
//nolint:unused // Shared helpers are also reserved for subsequent function rows.
package special

import "math"

func is32[T Float]() bool                      { return T(1+0x1p-24) == 1 }
func epsilon[T Float]() T                      { return choose(is32[T](), T(0x1p-23), T(0x1p-52)) }
func fromF64[T Float](v float64) T             { return T(v) }
func fmin[T Float](x, y T) T                   { return choose(x < y, x, y) }
func fmax[T Float](x, y T) T                   { return choose(x > y, x, y) }
func isNaN[T Float](x T) bool                  { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool               { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func minPositive[T Float]() T                  { return fromF64[T](choose(is32[T](), 0x1p-126, 0x1p-1022)) }
func abs[T Float](x T) T                       { return T(math.Abs(float64(x))) }
func copysign[T Float](x, sign T) T            { return T(math.Copysign(float64(x), float64(sign))) }
func floor[T Float](x T) T                     { return T(math.Floor(float64(x))) }
func ceil[T Float](x T) T                      { return T(math.Ceil(float64(x))) }
func round[T Float](x T) T                     { return T(math.Round(float64(x))) }
func sqrt[T Float](x T) T                      { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T                       { return T(math.Exp(float64(x))) }
func expM1[T Float](x T) T                     { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T                        { return T(math.Log(float64(x))) }
func ln1p[T Float](x T) T                      { return T(math.Log1p(float64(x))) }
func powf[T Float](x, e T) T                   { return T(math.Pow(float64(x), float64(e))) }
func sin[T Float](x T) T                       { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T                       { return T(math.Cos(float64(x))) }
func checkFinite[T Float](n string, v T) error { return checkInput(n, isFinite(v), finiteReason) }

func checkPositive[T Float](n string, v T) error {
	return checkInput(n, isFinite(v) && v > 0, positiveReason)
}

func checkNonNegative[T Float](n string, v T) error {
	return checkInput(n, isFinite(v) && v >= 0, nonNegativeReason)
}

func checkRange[T Float](n string, v, lo, hi T) error {
	return checkInput(n, isFinite(v) && v >= lo && v <= hi, rangeReason)
}

func checkInput(n string, valid bool, reason string) error {
	if valid {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: reason}
}

func value[T Float](v T) (T, error) {
	if isFinite(v) {
		return v, nil
	}
	return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
}

func choose[T any](condition bool, yes, no T) T {
	if condition {
		return yes
	}
	return no
}

const (
	finiteReason      = "must be finite"
	positiveReason    = "must be finite and greater than 0"
	nonNegativeReason = "must be finite and at least 0"
	rangeReason       = "must be finite and inside the domain of the function"
)
