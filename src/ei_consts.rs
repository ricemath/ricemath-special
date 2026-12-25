//! Method constants of `expint_ei`, written by `tools/oracle/gen_ei.py` (mpmath 1.3.0, 70 digits, 2026-12-24).
//! Do not edit. The pair is the high and the low part of a double-double value.

/// The positive zero of `Ei`, high and low part.
pub(crate) const EI_ZERO: (f64, f64) = (0.3725074107813666, 1.3140183414386028e-17);

/// `exp` of the zero of `Ei` (the zero of `li`).
pub(crate) const EXP_EI_ZERO: f64 = 1.451369234883381;

/// Relative error of `EXP_EI_ZERO`: `(exp(x0) - EXP_EI_ZERO) / EXP_EI_ZERO`.
pub(crate) const EXP_EI_ZERO_REL: f64 = -3.325918939812855e-17;

/// `li(2)`.
pub(crate) const LI_2: f64 = 1.045163780117493;
