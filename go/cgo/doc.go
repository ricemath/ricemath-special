// Package specialcgo calls Rust through the C library for float64 and float32 (F32 suffix).
// It requires cgo and target/release/libricemath_special_capi.a; build with cargo build --release -p ricemath-special-capi.
// Errors use special's error types with private storage per call. Pure Go special is the default; cgo-disabled builds contain documentation only.
// Pure Go only: Binomial, LnBinomial, LnPochhammer, Erfi, LnErfc, NormalCdf, LnNormalCdf, NormalQuantile, NormalQuantileUpper, LnNormalQuantile,
// BetaIncC, StudentTCdf, FCdf, FSf, BinomialCdf, ExpintEn, ExpintE1, Polygamma, HurwitzZeta, Zeta, Zetac, Dilog, DirichletEta.
//
// This package is for tests in a clone of the repository. Without the build tag ricemath_capi it holds documentation only.
// First build the C library: run cargo build --release for the capi crate, as tools/gate.sh does.
// Then run go test -tags ricemath_capi ./cgo/... in the folder go/.
// It does not work from the module cache.
package specialcgo
