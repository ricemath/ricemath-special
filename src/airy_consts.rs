//! Method constants of `airy`, written by `tools/oracle/gen_airy.py` (mpmath 1.3.0, 60 digits, 2026-12-24).
//! Do not edit. Each pair is the high and the low part of a double-double value.

/// `Ai(0)`, high and low part.
pub(crate) const AI0: (f64, f64) = (0.355_028_053_887_817_2, 2.052_336_324_362_12e-17);

/// `-Ai'(0)`, high and low part.
pub(crate) const AIP0_NEG: (f64, f64) = (0.258_819_403_792_806_8, -2.522_243_111_610_832e-17);

/// `pi` minus its nearest `f64`.
pub(crate) const PI_LOW: f64 = 1.224_646_799_147_353_2e-16;
