// Package specialcgo calls Rust through the C library for float64 and float32 (F32 suffix).
// It requires cgo and target/release/libricemath_special_capi.a; build with cargo build --release -p ricemath-special-capi.
// Errors use special's error types with private storage per call. Pure Go special is the default.
// Pure Go only: Binomial, LnBinomial, LnPochhammer, Erfi, LnErfc, NormalCdf, LnNormalCdf,
// NormalQuantile, NormalQuantileUpper, LnNormalQuantile, BetaIncC, StudentTCdf, FCdf, FSf,
// BinomialCdf, ExpintEn, ExpintE1, Polygamma, HurwitzZeta, Zeta, Zetac, Dilog, DirichletEta.
// With cgo disabled this package contains documentation only.
package specialcgo
