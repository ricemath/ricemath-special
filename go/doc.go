// Package special calculates special functions of real arguments in float32 and float64.
//
// It is a port of the Rust crate ricemath-special. It holds the gamma family,
// the error functions and normal probabilities, the regularized incomplete gamma
// and beta functions and their inverses, the exponential integrals, and the
// polygamma, zeta, dilogarithm and eta functions. In all, it has 44 functions.
//
// The package is pure Go. It uses only the standard library. It needs no cgo
// and no other module.
//
// # Types
//
// Every numeric function is generic. The type parameter is constrained by [Float],
// which is the type set ~float32 | ~float64. Call special.Erf(0.5) for float64,
// or special.Gamma[float32](4.5) to select float32. All inputs and outputs are
// dimensionless, and logarithms are natural logarithms.
//
// # Errors
//
// Every numeric function returns (T, error). Do not use the value when the
// error is not nil. The error is one of three categories: [ErrInvalidInput],
// [ErrNoValue] and [ErrNoConvergence]. Use errors.Is to test the category.
// Use errors.As with [*InvalidInputError], [*NoValueError] or
// [*NoConvergenceError] to read the details.
//
// # Examples
//
// The examples of this package show a call and its error check. Run
// "go doc -all ricemath.com/special" to see them, or read the file
// example_test.go in the module.
package special
