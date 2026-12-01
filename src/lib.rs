//! Special functions of real arguments, for `f32` and `f64`.
//!
//! Release 0.1 holds the gamma family (`gamma`, `ln_gamma`, `gamma_sign`, `digamma`,
//! `trigamma`, `beta`, `ln_beta`, `gamma_ratio`, `pochhammer`), the error functions (`erf`,
//! `erfc`, `erfcx`, `dawson`, `erf_inv`, `erfc_inv`), the regularized incomplete gamma
//! functions `P(a, x)` and `Q(a, x)` and their inverses in `x`, and the regularized incomplete
//! beta function `I_x(a, b)` and its inverse in `x`. Every function takes real arguments,
//! is generic over the sealed trait [`Float`], and returns a value or an [`Error`].
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the module [`gamma`](mod@gamma) is written. Each other function module holds the description
//! of the functions that a row writes; functions are called by their module path, for example
//! `ricemath_special::erf::erf`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_special::{gamma, gamma_sign, ln_gamma};
//! let g = gamma(4.5_f64).unwrap(); // 11.631728396567448...
//! assert!((g - 11.631_728_396_567_448).abs() < 1e-13);
//! assert!((ln_gamma(4.5_f64).unwrap() - g.ln()).abs() < 1e-14);
//! assert_eq!(gamma_sign(-0.5_f32).unwrap(), -1.0);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod cf;
mod error;
mod float;
mod generated {
    pub(crate) mod consts;
}

pub mod beta;
pub mod beta_inc_inv;
pub mod erf;
pub mod erf_inv;
pub mod erfcx;
pub mod gamma;
pub mod gamma_inv;
pub mod gamma_ratio;
pub mod incomplete_beta;
pub mod incomplete_gamma;
pub mod polygamma;

pub use error::Error;
pub use float::Float;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use gamma::{gamma, gamma_sign, ln_gamma};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
