//! Special functions of real arguments, for `f32` and `f64`.
//!
//! Release 0.1 holds the gamma family (`gamma`, `ln_gamma`, `gamma_sign`, `digamma`,
//! `trigamma`, `beta`, `ln_beta`, `gamma_ratio`, `pochhammer`), the error functions (`erf`,
//! `erfc`, `erfcx`, `dawson`, `erf_inv`, `erfc_inv`), the regularized incomplete gamma
//! functions `P(a, x)` and `Q(a, x)` and their inverses in `x`, and the regularized incomplete
//! beta function `I_x(a, b)` and its inverse in `x`. Every function takes real arguments,
//! is generic over the sealed trait [`Float`], and returns a value or an [`Error`].
//!
//! Each function is available at the crate root and by its module path, for example
//! `ricemath_special::erf` and `ricemath_special::erf::erf`. The doc of each function module
//! describes its method.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_special::{gamma, gamma_sign, ln_gamma};
//! let g = gamma(4.5_f64).unwrap(); // 11.631728396567448...
//! assert!((g - 11.631_728_396_567_448).abs() < 1e-13);
//! assert!((ln_gamma(4.5_f64).unwrap() - g.ln()).abs() < 1e-14);
//! assert_eq!(gamma_sign(-0.5_f32).unwrap(), -1.0);
//! ```
//!
//! Every function is re-exported at the root:
//!
//! ```
//! use ricemath_special::{
//!     beta, beta_inc, beta_inc_inv, dawson, digamma, erf, erf_inv, erfc, erfc_inv, erfcx,
//!     gamma, gamma_p, gamma_p_inv, gamma_q, gamma_q_inv, gamma_ratio, ln_beta, pochhammer,
//!     trigamma,
//! };
//! let x = 0.5_f64;
//! for value in [
//!     gamma(x),
//!     digamma(x),
//!     trigamma(x),
//!     beta(x, x),
//!     ln_beta(x, x),
//!     gamma_ratio(x, x),
//!     pochhammer(x, x),
//!     erf(x),
//!     erfc(x),
//!     erfcx(x),
//!     dawson(x),
//!     erf_inv(x),
//!     erfc_inv(x),
//!     gamma_p(x, x),
//!     gamma_q(x, x),
//!     gamma_p_inv(x, x),
//!     gamma_q_inv(x, x),
//!     beta_inc(x, x, x),
//!     beta_inc_inv(x, x, x),
//! ] {
//!     assert!(value.unwrap().is_finite());
//! }
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod airy_consts;
mod bessel_zeros_table;
mod cf;
mod ei_consts;
mod error;
mod float;
mod fresnel_trig_consts;
mod lambert_w_consts;
mod number;
mod numeric_slope;
#[path = "generated/uncertain_rest.rs"]
pub mod uncertain_rest;
mod generated {
    pub(crate) mod consts;
}

pub mod airy;
pub mod bessel;
pub mod bessel_real;
pub mod bessel_zeros;
pub mod beta;
pub mod beta_inc_inv;
pub mod bulk;
pub mod distributions;
pub mod erf;
pub mod erf_inv;
pub mod erfcx;
pub mod expint_ei;
pub mod faddeeva;
pub mod fresnel;
pub mod gamma;
pub mod gamma_inv;
pub mod gamma_ratio;
pub mod hyp1f1;
pub mod hyp2f1;
pub mod incomplete_beta;
pub mod incomplete_gamma;
pub mod lambert_w;
pub mod polygamma;
pub mod polylog;
pub mod stable;
pub mod struve;
pub mod trig_integrals;
pub mod uncertain;
pub mod zeta_complex;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of the functions (design point C2).
pub use beta::{beta, ln_beta};
pub use beta_inc_inv::beta_inc_inv;
pub use erf::{erf, erfc};
pub use erf_inv::{erf_inv, erfc_inv};
pub use erfcx::{dawson, erfcx};
pub use gamma::{gamma, gamma_sign, ln_gamma};
pub use gamma_inv::{gamma_p_inv, gamma_q_inv};
pub use gamma_ratio::{gamma_ratio, pochhammer};
pub use incomplete_beta::beta_inc;
pub use incomplete_gamma::{gamma_p, gamma_q};
pub use polygamma::{digamma, trigamma};

/// The crate version, from `Cargo.toml`.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_special::VERSION, env!("CARGO_PKG_VERSION"));
/// ```
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}

/// Runs the Rust examples of `docs/guide/bulk-data.md` as doctests (the gate runs them).
#[cfg(all(doctest, feature = "std"))]
#[doc = include_str!("../docs/guide/bulk-data.md")]
struct BulkGuideExamples;
