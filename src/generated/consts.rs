//! The method constants of the crate, written by `tools/oracle/gen_fixtures.py` from
//! mpmath 1.3.0 at 60 digits (2026-11-30). Do not edit:
//! `tests/fixtures/MANIFEST` holds the sha256 of this file. `B_2k` are the Bernoulli
//! numbers. Each value is the nearest `f64`; `Float::from_f64` gives the `f32` value.
//!
//! Some constants are used only by modules that later rows write, so the dead-code lint
//! is off for this module.
#![allow(dead_code)]

/// ln(sqrt(2 pi)).
pub(crate) const LN_SQRT_2PI: f64 = 0.9189385332046728;

/// sqrt(2 pi).
pub(crate) const SQRT_2PI: f64 = 2.5066282746310007;

/// ln(pi).
pub(crate) const LN_PI: f64 = 1.1447298858494002;

/// sqrt(pi).
pub(crate) const SQRT_PI: f64 = 1.772453850905516;

/// pi^2.
pub(crate) const PI_SQUARED: f64 = 9.869604401089358;

/// The Euler-Mascheroni constant gamma.
pub(crate) const EULER_GAMMA: f64 = 0.5772156649015329;

/// `B_2k` / (2k (2k - 1)), k = 1 to 8: the Stirling series of ln Gamma(x), sum of STIRLING[k-1] / x^(2k-1).
pub(crate) const STIRLING: [f64; 8] = [
    0.08333333333333333,
    -0.002777777777777778,
    0.0007936507936507937,
    -0.0005952380952380953,
    0.0008417508417508417,
    -0.0019175269175269176,
    0.00641025641025641,
    -0.029550653594771242,
];

/// `B_2k` / (2k), k = 1 to 8: digamma(x) ~ ln x - 1 / (2x) - sum of `DIGAMMA_ASYMPTOTIC`[k-1] / x^(2k).
pub(crate) const DIGAMMA_ASYMPTOTIC: [f64; 8] = [
    0.08333333333333333,
    -0.008333333333333333,
    0.003968253968253968,
    -0.004166666666666667,
    0.007575757575757576,
    -0.021092796092796094,
    0.08333333333333333,
    -0.4432598039215686,
];

/// `B_2k`, k = 1 to 8: trigamma(x) ~ 1 / x + 1 / (2 x^2) + sum of `TRIGAMMA_ASYMPTOTIC`[k-1] / x^(2k+1).
pub(crate) const TRIGAMMA_ASYMPTOTIC: [f64; 8] = [
    0.16666666666666666,
    -0.03333333333333333,
    0.023809523809523808,
    -0.03333333333333333,
    0.07575757575757576,
    -0.2531135531135531,
    1.1666666666666667,
    -7.092156862745098,
];

/// (-1)^k zeta(k) / k, k = 2 to 30: ln Gamma(1 + a) = -`EULER_GAMMA` a + sum of `LN_GAMMA_1P`[k-2] a^k for |a| < 1.
pub(crate) const LN_GAMMA_1P: [f64; 29] = [
    0.8224670334241132,
    -0.40068563438653143,
    0.27058080842778454,
    -0.20738555102867398,
    0.1695571769974082,
    -0.1440498967688461,
    0.12550966952474304,
    -0.11133426586956469,
    0.1000994575127818,
    -0.09095401714582904,
    0.083353840546109,
    -0.0769325164113522,
    0.07143294629536133,
    -0.06666870588242046,
    0.06250095514121304,
    -0.058823978658684585,
    0.055555767627403614,
    -0.05263167937961666,
    0.05000004769810169,
    -0.047619070330142226,
    0.04545455629320467,
    -0.04347826605304026,
    0.04166666915034121,
    -0.04000000119214014,
    0.03846153903467518,
    -0.037037037312989324,
    0.035714285847333355,
    -0.034482758684919304,
    0.03333333336437758,
];
