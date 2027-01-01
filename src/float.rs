//! The float trait of the crate: the operations that the methods need, for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
///
/// # Examples
///
/// ```
/// use ricemath_special::Float;
/// fn norm<T: Float>(x: T, y: T) -> T { (x * x + y * y).sqrt() }
/// assert_eq!(norm(3.0_f32, 4.0_f32), 5.0_f32);
/// assert_eq!(norm(3.0_f64, 4.0_f64), 5.0_f64);
/// ```
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
    + num_core::measured::MeasuredFloat
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The circle constant pi.
    const PI: Self;
    /// 2 / sqrt(pi).
    const FRAC_2_SQRT_PI: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is NaN).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is NaN).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The value with the sign of `sign` (libm).
    #[must_use]
    fn copysign(self, sign: Self) -> Self;
    /// The largest integer not above the value (libm).
    #[must_use]
    fn floor(self) -> Self;
    /// The smallest integer not below the value (libm).
    #[must_use]
    fn ceil(self) -> Self;
    /// The nearest integer, half-way cases away from 0 (libm).
    #[must_use]
    fn round(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `exp(self) - 1`, exact also for small `self` (libm).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// `self` raised to the power `e` (libm).
    #[must_use]
    fn powf(self, e: Self) -> Self;
    /// The sine (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

// Preserve native IEEE rounding, including overflow, underflow and signed zero.
#[inline]
#[expect(
    clippy::cast_possible_truncation,
    reason = "Float::from_f64 intentionally rounds f64 to the nearest f32 using the native cast"
)]
fn round_to_f32(v: f64) -> f32 {
    v as f32
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from_f64:path, $pi:expr, $f2sp:expr, $copysign:path, $floor:path, $ceil:path,
     $round:path, $sqrt:path, $exp:path, $expm1:path, $ln:path, $ln1p:path, $pow:path,
     $sin:path, $cos:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = $pi;
            const FRAC_2_SQRT_PI: Self = $f2sp;
            const NAN: Self = <$t>::NAN;
            const INFINITY: Self = <$t>::INFINITY;
            const EPSILON: Self = <$t>::EPSILON;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MAX: Self = <$t>::MAX;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from_f64(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                f64::from(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn copysign(self, sign: Self) -> Self {
                $copysign(self, sign)
            }
            #[inline]
            fn floor(self) -> Self {
                $floor(self)
            }
            #[inline]
            fn ceil(self) -> Self {
                $ceil(self)
            }
            #[inline]
            fn round(self) -> Self {
                $round(self)
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn exp_m1(self) -> Self {
                $expm1(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                $ln1p(self)
            }
            #[inline]
            fn powf(self, e: Self) -> Self {
                $pow(self, e)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    u32,
    round_to_f32,
    core::f32::consts::PI,
    core::f32::consts::FRAC_2_SQRT_PI,
    libm::copysignf,
    libm::floorf,
    libm::ceilf,
    libm::roundf,
    libm::sqrtf,
    libm::expf,
    libm::expm1f,
    libm::logf,
    libm::log1pf,
    libm::powf,
    libm::sinf,
    libm::cosf
);
impl_float!(
    f64,
    u64,
    core::convert::identity,
    core::f64::consts::PI,
    core::f64::consts::FRAC_2_SQRT_PI,
    libm::copysign,
    libm::floor,
    libm::ceil,
    libm::round,
    libm::sqrt,
    libm::exp,
    libm::expm1,
    libm::log,
    libm::log1p,
    libm::pow,
    libm::sin,
    libm::cos
);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::powf(2.0_f32, 10.0), 1024.0);
        assert_eq!(Float::ln(1.0_f64), 0.0);
        assert_eq!(Float::exp(0.0_f32), 1.0);
        assert_eq!(Float::exp_m1(0.0_f64), 0.0);
        assert_eq!(Float::ln_1p(0.0_f64), 0.0);
        assert_eq!(Float::sin(0.0_f64), 0.0);
        assert_eq!(Float::cos(0.0_f32), 1.0);
        assert_eq!(Float::floor(-1.5_f64), -2.0);
        assert_eq!(Float::ceil(-1.5_f32), -1.0);
        assert_eq!(Float::round(2.5_f64), 3.0);
        assert_eq!(Float::round(-2.5_f32), -3.0);
        assert_eq!(Float::copysign(2.0_f64, -0.0), -2.0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32), 2.5);
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(f64::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(<f32 as Float>::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(
            <f32 as Float>::MIN_POSITIVE.to_bits(),
            f32::MIN_POSITIVE.to_bits()
        );
        assert_eq!(<f64 as Float>::MAX.to_bits(), f64::MAX.to_bits());
        assert_eq!(
            (<f64 as Float>::TWO * <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(
            <f64 as Float>::PI.to_bits(),
            core::f64::consts::PI.to_bits()
        );
        assert_eq!(
            <f32 as Float>::FRAC_2_SQRT_PI.to_bits(),
            core::f32::consts::FRAC_2_SQRT_PI.to_bits()
        );
        assert_eq!(Float::min(1.0_f64, 2.0), 1.0);
        assert_eq!(Float::max(1.0_f32, 2.0), 2.0);
    }

    #[test]
    fn native_rounding_boundaries() {
        // Given rounding boundaries, conversions retain native ties, signs and limits.
        let midpoint = 1.0 + f64::from(f32::EPSILON) * 0.5;
        assert_eq!(
            <f32 as Float>::from_f64(midpoint).to_bits(),
            1.0_f32.to_bits()
        );
        assert_eq!(
            <f32 as Float>::from_f64(f64::from_bits(midpoint.to_bits() + 1)).to_bits(),
            1.0_f32.to_bits() + 1
        );
        for expected in [0.0_f32, -0.0, f32::from_bits(1), f32::MAX, f32::INFINITY] {
            assert_eq!(
                <f32 as Float>::from_f64(f64::from(expected)).to_bits(),
                expected.to_bits()
            );
        }
        let tiny = f64::from(f32::from_bits(1));
        assert_eq!(<f32 as Float>::from_f64(tiny * 0.5).to_bits(), 0);
        assert_eq!(
            <f32 as Float>::from_f64(f64::MAX).to_bits(),
            f32::INFINITY.to_bits()
        );
        assert!(Float::is_nan(<f32 as Float>::from_f64(f64::NAN)));
        for expected in [0.0_f64, -0.0, f64::from_bits(1), f64::MAX, f64::INFINITY] {
            assert_eq!(
                <f64 as Float>::from_f64(expected).to_bits(),
                expected.to_bits()
            );
        }
    }
}
