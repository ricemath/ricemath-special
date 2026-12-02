// Package special provides special functions of real float32 and float64 arguments.
// It ports this repository's Rust crate ricemath-special: the gamma family, error
// functions, regularized incomplete gamma and beta functions, and their inverses.
package special

// Version is the version of the corresponding Rust crate.
const Version = "0.1.0"

// Float admits either floating-point precision, including user-defined types.
type Float interface{ ~float32 | ~float64 }
