// Package specialcgo provides the Rust special functions through the C library.
// It requires cgo, a C compiler, and target/release/libricemath_special_capi.a,
// Functions accept float64; the F32 variants accept float32 and compute in f32.
// Errors use special error types; each call owns its error detail storage.
// Pure Go special is the default. These functions remain pure Go only:
// Binomial, LnBinomial, LnPochhammer, Erfi, LnErfc, NormalCdf, LnNormalCdf,
// NormalQuantile, NormalQuantileUpper, LnNormalQuantile, BetaIncC, StudentTCdf,
// FCdf, FSf, BinomialCdf, ExpintEn, ExpintE1, Polygamma, HurwitzZeta, Zeta,
// Zetac, Dilog, and DirichletEta.
// With cgo disabled this package contains documentation only.
package specialcgo
