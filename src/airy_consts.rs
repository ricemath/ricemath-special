//! Method constants of `airy`, written by `tools/oracle/gen_airy.py` (mpmath 1.3.0, 60 digits, 2026-12-24).
//! Do not edit. Each pair is the high and the low part of a double-double value.

/// `Ai(0)`, high and low part.
pub(crate) const AI0: (f64, f64) = (0.3550280538878172, 2.05233632436212e-17);

/// `-Ai'(0)`, high and low part.
pub(crate) const AIP0_NEG: (f64, f64) = (0.2588194037928068, -2.522243111610832e-17);

/// `pi` minus its nearest `f64`.
pub(crate) const PI_LOW: f64 = 1.2246467991473532e-16;
