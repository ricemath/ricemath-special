//! Fixed-seed laws for Bessel zeros, exponential integrals, gamma ratios and Struve functions.
#![cfg(test)]

use ricemath_special::bessel_zeros::{
    bessel_j_prime_zero, bessel_j_zero, bessel_j_zeros, bessel_y_zero,
};
use ricemath_special::expint_ei::{
    expint_ei, expint_ei_scaled, expint_ein, log_integral, log_integral_offset,
};
use ricemath_special::gamma_ratio::{binomial, ln_binomial, ln_pochhammer, pochhammer};
use ricemath_special::struve::{struve_h0, struve_h1, struve_l0, struve_l1};

const CASES: u32 = 2000;

/// Xorshift64, with a separate nonzero fixed seed in every law.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from(self.0 >> 32).unwrap()
    }

    /// A real number in [low, high).
    fn number(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * f64::from(self.next()) / 4_294_967_296.0
    }

    /// A whole number in [low, high), without float-to-integer conversion.
    fn integer(&mut self, low: u32, high: u32) -> u32 {
        low + self.next() % (high - low)
    }
}

// spec/bessel_zeros.yaml: zeros are positive, counted from 1 and spaced by more
// than 2.4. Strict order needs no floating tolerance (the accuracy is 4 ulp).
#[test]
fn bessel_zeros_are_positive_and_increase_with_index() {
    let mut random = Random(0xb355_e100_0000_0001);
    for _ in 0..CASES {
        // Orders cover the supported 0..=100; indices 1..=8 stay in 1..=1000.
        let n = random.integer(0, 101);
        let k = random.integer(1, 9);
        for (name, lower, upper) in [
            ("J", bessel_j_zero::<f64>(n, k), bessel_j_zero(n, k + 1)),
            ("Y", bessel_y_zero::<f64>(n, k), bessel_y_zero(n, k + 1)),
            (
                "J prime",
                bessel_j_prime_zero::<f64>(n, k),
                bessel_j_prime_zero(n, k + 1),
            ),
        ] {
            let lower = lower.unwrap_or_else(|e| panic!("{name}: n={n} k={k}: {e}"));
            let upper = upper.unwrap_or_else(|e| panic!("{name}: n={n} k={}: {e}", k + 1));
            assert!(
                0.0 < lower && lower < upper,
                "{name}: n={n} k={k}: lower={lower:e} upper={upper:e}"
            );
        }
    }
}

// docs/methods/bessel_zeros.md#bessel_j_zeros defines the slice as the first
// len positive J zeros. Both APIs promise 4 ulp (spec/bessel_zeros.yaml), so
// comparison permits the sum of their bounds, 4 * (ulp(single) + ulp(slice)).
#[test]
fn bessel_zeros_slice_agrees_with_individual_zeros() {
    let mut random = Random(0xb355_e100_0000_0002);
    for _ in 0..CASES {
        let n = random.integer(0, 101);
        let len = usize::try_from(random.integer(0, 17)).unwrap();
        let mut zeros = [0.0_f64; 16];
        let slice = &mut zeros[..len];
        bessel_j_zeros(n, slice).unwrap_or_else(|e| panic!("n={n} len={len}: {e}"));
        for (i, &zero) in slice.iter().enumerate() {
            let k = u32::try_from(i).unwrap() + 1;
            let single =
                bessel_j_zero::<f64>(n, k).unwrap_or_else(|e| panic!("n={n} k={k} len={len}: {e}"));
            let ulp = |x: f64| f64::from_bits(x.to_bits() + 1) - x;
            assert!(
                (zero - single).abs() <= 4.0 * (ulp(zero) + ulp(single)),
                "n={n} k={k} len={len}: slice={zero:e} single={single:e}"
            );
        }
    }
}

// spec/expint_ei.yaml gives 8 eps with the condition scale (PLAN.md C9).
// For s=exp(-x)Ei(x), the two scales after scaling are |s|+1 and
// |s|+|1-xs|. Add both 8-eps bounds and 2 eps |s| for exp and product rounding.
#[test]
fn expint_ei_scaled_agrees_with_unscaled_integral() {
    let mut random = Random(0xe100_0000_0000_0001);
    for _ in 0..CASES {
        // Both signs, away from the pole, across the positive switch at 40.
        let x = if random.integer(0, 2) == 0 {
            random.number(-100.0, -0.05)
        } else {
            random.number(0.05, 100.0)
        };
        let ei = expint_ei(x).unwrap_or_else(|e| panic!("x={x:e}: {e}"));
        let scaled = expint_ei_scaled(x).unwrap_or_else(|e| panic!("x={x:e}: {e}"));
        let want = libm::exp(-x) * ei;
        let scale = 2.0 * scaled.abs() + 1.0 + (1.0 - x * scaled).abs();
        let bound = f64::EPSILON * (8.0 * scale + 2.0 * scaled.abs());
        assert!(
            (scaled - want).abs() <= bound,
            "x={x:e}: scaled={scaled:e} product={want:e} bound={bound:e}"
        );
    }
}

// docs/methods/expint_ei.md defines Ein as the integral of (1-exp(-t))/t,
// positive for every real t. Strict monotonicity needs no numerical tolerance;
// the sampled positive gap stays far above the documented 8-eps accuracy.
#[test]
fn expint_ei_entire_integral_increases_with_input() {
    let mut random = Random(0xe100_0000_0000_0002);
    for _ in 0..CASES {
        let x = random.number(-100.0, 100.0);
        let y = x + random.number(0.125, 4.0);
        let lower = expint_ein(x).unwrap_or_else(|e| panic!("x={x:e}: {e}"));
        let upper = expint_ein(y).unwrap_or_else(|e| panic!("y={y:e}: {e}"));
        assert!(
            lower < upper,
            "x={x:e} y={y:e}: Ein(x)={lower:e} Ein(y)={upper:e}"
        );
    }
}

// spec/expint_ei.yaml: 8 eps with the condition scale, PLAN.md C9.
// li'(x)=1/ln(x). Sum the bounds for offset(x), li(x) and li(2),
// plus 1 eps for subtraction. This also covers cancellation near x=2.
#[test]
fn expint_ei_logarithmic_integral_offset_is_a_difference() {
    let mut random = Random(0xe100_0000_0000_0003);
    let origin = log_integral(2.0_f64).unwrap();
    for _ in 0..CASES {
        // Include the local Taylor method [2,2.6] and the difference method.
        let x = random.number(2.0, 20.0);
        let li = log_integral(x).unwrap_or_else(|e| panic!("x={x:e}: {e}"));
        let offset = log_integral_offset(x).unwrap_or_else(|e| panic!("x={x:e}: {e}"));
        let scale =
            offset.abs() + li.abs() + origin.abs() + 2.0 * x / libm::log(x) + 2.0 / libm::log(2.0);
        let bound = f64::EPSILON * (8.0 * scale + li.abs() + origin.abs());
        assert!(
            (offset - (li - origin)).abs() <= bound,
            "x={x:e}: offset={offset:e} li={li:e} li(2)={origin:e} bound={bound:e}"
        );
    }
}

// spec/binomial.yaml route P specifies symmetry within 16 eps units.
// Use that bound for both binomial and its log, with an absolute scale at zero.
#[test]
fn gamma_ratio_binomial_and_log_are_symmetric() {
    let mut random = Random(0x6a11_a000_0000_0001);
    for _ in 0..CASES {
        // Dyadic inputs make n-k and n-(n-k) exact. Arbitrary real samples
        // would compare perturbed inputs, not the stated symmetry alone.
        let numerator = random.integer(32, 12_801);
        let n = f64::from(numerator) / 128.0;
        let k = f64::from(random.integer(0, numerator + 1)) / 128.0;
        for (name, left, right) in [
            ("binomial", binomial(n, k), binomial(n, n - k)),
            ("ln_binomial", ln_binomial(n, k), ln_binomial(n, n - k)),
        ] {
            let left = left.unwrap_or_else(|e| panic!("{name}: n={n:e} k={k:e}: {e}"));
            let right = right.unwrap_or_else(|e| panic!("{name}: n={n:e} k={k:e}: {e}"));
            let bound = 16.0 * f64::EPSILON * left.abs().max(1.0);
            assert!(
                (left - right).abs() <= bound,
                "{name}: n={n:e} k={k:e}: left={left:e} right={right:e} bound={bound:e}"
            );
        }
    }
}

// spec/binomial.yaml route P: integer Pascal rule is exact through n=30.
// Random whole-number n and k exercise this closed recurrence with zero tolerance.
#[test]
fn gamma_ratio_integer_binomial_obeys_pascal_rule() {
    let mut random = Random(0x6a11_a000_0000_0002);
    for _ in 0..CASES {
        let n = random.integer(2, 31);
        let k = random.integer(1, n);
        let (n, k) = (f64::from(n), f64::from(k));
        let value = binomial(n, k).unwrap();
        let sum = binomial(n - 1.0, k - 1.0).unwrap() + binomial(n - 1.0, k).unwrap();
        assert_eq!(value, sum, "n={n} k={k}");
    }
}

// spec/gamma_ratio.yaml gives (x)_0=1 and (x)_1=x; src/gamma_ratio.rs
// documents a 16-eps bound for a closed-form Pochhammer value. For the log,
// allow that relative error plus log rounding: 16 eps * (1+|ln x|).
// The n=0 endpoints in spec/binomial.yaml are exact, so use zero tolerance.
#[test]
fn gamma_ratio_pochhammer_zero_and_one_have_closed_forms() {
    let mut random = Random(0x6a11_a000_0000_0003);
    for _ in 0..CASES {
        let x = random.number(0.125, 128.0);
        assert_eq!(pochhammer(x, 0.0).unwrap(), 1.0, "x={x:e}");
        assert_eq!(ln_pochhammer(x, 0.0).unwrap(), 0.0, "x={x:e}");
        let value = pochhammer(x, 1.0).unwrap();
        let log_value = ln_pochhammer(x, 1.0).unwrap();
        let want_log = libm::log(x);
        assert!(
            (value - x).abs() <= 16.0 * f64::EPSILON * x,
            "x={x:e}: (x)_1={value:e}"
        );
        assert!(
            (log_value - want_log).abs() <= 16.0 * f64::EPSILON * (1.0 + want_log.abs()),
            "x={x:e}: ln((x)_1)={log_value:e} ln(x)={want_log:e}"
        );
    }
}

// docs/methods/struve.md: H0 and L0 are odd, H1 and L1 are even.
// These exact symmetries need zero tolerance: changing the sign of x does
// not change its magnitude, including on either side of the H switch at 36.
#[test]
fn struve_functions_have_the_documented_parity() {
    let mut random = Random(0x5770_0e00_0000_0001);
    for _ in 0..CASES {
        // L remains finite below 700; H covers both numerical methods.
        let x = random.number(0.0, 700.0);
        for (name, negative, expected) in [
            ("H0", struve_h0(-x), struve_h0(x).map(|v| -v)),
            ("H1", struve_h1(-x), struve_h1(x)),
            ("L0", struve_l0(-x), struve_l0(x).map(|v| -v)),
            ("L1", struve_l1(-x), struve_l1(x)),
        ] {
            let negative = negative.unwrap_or_else(|e| panic!("{name}(-{x:e}): {e}"));
            let expected = expected.unwrap_or_else(|e| panic!("{name}({x:e}): {e}"));
            assert_eq!(negative, expected, "{name}: x={x:e}");
        }
    }
}

const MODULES: [&str; 4] = ["bessel_zeros", "expint_ei", "gamma_ratio", "struve"];

#[test]
fn each_listed_module_has_a_law_or_a_reason() {
    let text = include_str!("module_laws_1.rs");
    for module in MODULES {
        let has_test = text.contains(&format!("\nfn {module}_"));
        let has_reason = text.lines().any(|line| {
            line.starts_with(&format!("// no law: {module} | "))
                || line.starts_with(&format!("// law elsewhere: {module} | "))
        });
        assert!(has_test || has_reason, "{module}: no law and no reason");
    }
}
