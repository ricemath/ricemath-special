// Package specialcgo provides the Rust special functions through the C library.
// It requires cgo, a C compiler, and target/release/libricemath_special_capi.a,
// built with cargo build --release -p ricemath-special-capi before using Go.
// Functions accept float64; the F32 variants accept float32 and compute in f32.
// Errors use the pure Go special package's InvalidInputError, NoValueError,
// and NoConvergenceError types. Each call owns its error detail storage.
//
// The pure Go package github.com/ricemath/ricemath-special-rust/go is the default:
// it needs neither cgo nor a Rust library. These functions remain pure Go only:
// Binomial, LnBinomial, LnPochhammer, Erfi, LnErfc, NormalCdf, LnNormalCdf,
// NormalQuantile, NormalQuantileUpper, LnNormalQuantile, BetaIncC, StudentTCdf,
// FCdf, FSf, BinomialCdf, ExpintEn, ExpintE1, Polygamma, HurwitzZeta, Zeta,
// Zetac, Dilog, and DirichletEta.
// With cgo disabled this package contains documentation only.
package specialcgo
