//! The method constants of the crate, written by `tools/oracle/gen_fixtures.py` from
//! mpmath 1.3.0 at 60 digits (2026-11-30). Do not edit:
//! `tests/fixtures/MANIFEST` holds the sha256 of this file. `B_2k` are the Bernoulli
//! numbers. Each value is the nearest `f64`; `Float::from_f64` gives the `f32` value.
//!
//! Some constants are used only by modules that later rows write, so the dead-code lint
//! is off for this module.
#![expect(dead_code, reason = "some constants are used only by modules that later rows write, so dead code cannot be removed")]

/// ln(sqrt(2 pi)).
pub(crate) const LN_SQRT_2PI: f64 = 0.918_938_533_204_672_8;

/// sqrt(2 pi).
pub(crate) const SQRT_2PI: f64 = 2.506_628_274_631_000_7;

/// ln(pi).
pub(crate) const LN_PI: f64 = 1.144_729_885_849_400_2;

/// sqrt(pi).
pub(crate) const SQRT_PI: f64 = 1.772_453_850_905_516;

/// pi^2.
pub(crate) const PI_SQUARED: f64 = 9.869_604_401_089_358;

/// The Euler-Mascheroni constant gamma.
pub(crate) const EULER_GAMMA: f64 = 0.577_215_664_901_532_9;

/// `B_2k` / (2k (2k - 1)), k = 1 to 8: the Stirling series of ln Gamma(x), sum of STIRLING[k-1] / x^(2k-1).
pub(crate) const STIRLING: [f64; 8] = [
    0.083_333_333_333_333_33,
    -0.002_777_777_777_777_778,
    0.000_793_650_793_650_793_7,
    -0.000_595_238_095_238_095_3,
    0.000_841_750_841_750_841_7,
    -0.001_917_526_917_526_917_6,
    0.006_410_256_410_256_41,
    -0.029_550_653_594_771_242,
];

/// `B_2k` / (2k), k = 1 to 8: digamma(x) ~ ln x - 1 / (2x) - sum of `DIGAMMA_ASYMPTOTIC`[k-1] / x^(2k).
pub(crate) const DIGAMMA_ASYMPTOTIC: [f64; 8] = [
    0.083_333_333_333_333_33,
    -0.008_333_333_333_333_333,
    0.003_968_253_968_253_968,
    -0.004_166_666_666_666_667,
    0.007_575_757_575_757_576,
    -0.021_092_796_092_796_094,
    0.083_333_333_333_333_33,
    -0.443_259_803_921_568_6,
];

/// `B_2k`, k = 1 to 8: trigamma(x) ~ 1 / x + 1 / (2 x^2) + sum of `TRIGAMMA_ASYMPTOTIC`[k-1] / x^(2k+1).
pub(crate) const TRIGAMMA_ASYMPTOTIC: [f64; 8] = [
    0.166_666_666_666_666_66,
    -0.033_333_333_333_333_33,
    0.023_809_523_809_523_808,
    -0.033_333_333_333_333_33,
    0.075_757_575_757_575_76,
    -0.253_113_553_113_553_1,
    1.166_666_666_666_666_7,
    -7.092_156_862_745_098,
];

/// (-1)^k zeta(k) / k, k = 2 to 30: ln Gamma(1 + a) = -`EULER_GAMMA` a + sum of `LN_GAMMA_1P`[k-2] a^k for |a| < 1.
pub(crate) const LN_GAMMA_1P: [f64; 29] = [
    0.822_467_033_424_113_2,
    -0.400_685_634_386_531_43,
    0.270_580_808_427_784_54,
    -0.207_385_551_028_673_98,
    0.169_557_176_997_408_2,
    -0.144_049_896_768_846_1,
    0.125_509_669_524_743_04,
    -0.111_334_265_869_564_69,
    0.100_099_457_512_781_8,
    -0.090_954_017_145_829_04,
    0.083_353_840_546_109,
    -0.076_932_516_411_352_2,
    0.071_432_946_295_361_33,
    -0.066_668_705_882_420_46,
    0.062_500_955_141_213_04,
    -0.058_823_978_658_684_585,
    0.055_555_767_627_403_614,
    -0.052_631_679_379_616_66,
    0.050_000_047_698_101_69,
    -0.047_619_070_330_142_226,
    0.045_454_556_293_204_67,
    -0.043_478_266_053_040_26,
    0.041_666_669_150_341_21,
    -0.040_000_001_192_140_14,
    0.038_461_539_034_675_18,
    -0.037_037_037_312_989_324,
    0.035_714_285_847_333_355,
    -0.034_482_758_684_919_304,
    0.033_333_333_364_377_58,
];
