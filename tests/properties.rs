//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_special::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn gamma_recurrence_and_beta_symmetry() {
    law(1, [(0.5, 20.0), (0.5, 20.0)], |[x, y]| {
        close(
            "gamma(x+1)",
            gamma(x + 1.0).unwrap(),
            x * gamma(x).unwrap(),
            1e-12,
        );
        close("beta", beta(x, y).unwrap(), beta(y, x).unwrap(), 1e-13);
        close(
            "beta by gamma",
            beta(x, y).unwrap(),
            gamma(x).unwrap() * gamma(y).unwrap() / gamma(x + y).unwrap(),
            1e-12,
        );
    });
}

#[test]
fn digamma_recurrence() {
    law(2, [(0.5, 30.0)], |[x]| {
        close(
            "digamma(x+1)",
            digamma(x + 1.0).unwrap(),
            digamma(x).unwrap() + 1.0 / x,
            1e-12,
        );
    });
}

#[test]
fn error_functions_symmetry_complement_and_round_trip() {
    law(3, [(0.05, 2.5)], |[x]| {
        close("odd", erf(-x).unwrap(), -erf(x).unwrap(), 1e-15);
        close("complement", erf(x).unwrap() + erfc(x).unwrap(), 1.0, 1e-15);
        close("round trip", erf_inv(erf(x).unwrap()).unwrap(), x, 1e-11);
    });
}

#[test]
fn normal_quantile_inverts_the_normal_cdf() {
    law(4, [(0.01, 0.99)], |[p]| {
        let x = erf_inv::normal_quantile(p).unwrap();
        close("round trip", erfcx::normal_cdf(x).unwrap(), p, 1e-11);
    });
}

#[test]
fn incomplete_gamma_complement_and_round_trip() {
    law(5, [(0.5, 20.0), (0.1, 30.0)], |[a, x]| {
        let p = gamma_p(a, x).unwrap();
        close("P+Q", p + gamma_q(a, x).unwrap(), 1.0, 1e-13);
        if (1e-3..0.999).contains(&p) {
            close("round trip", gamma_p_inv(a, p).unwrap(), x, 1e-9);
        }
    });
}

#[test]
fn incomplete_beta_reflection_and_round_trip() {
    law(6, [(0.5, 15.0), (0.5, 15.0), (0.05, 0.95)], |[a, b, x]| {
        let i = beta_inc(a, b, x).unwrap();
        close(
            "reflection",
            i + beta_inc(b, a, 1.0 - x).unwrap(),
            1.0,
            1e-12,
        );
        if (1e-3..0.999).contains(&i) {
            close("round trip", beta_inc_inv(a, b, i).unwrap(), x, 1e-8);
        }
    });
}

#[test]
fn bessel_recurrence_and_airy_wronskian() {
    law(7, [(0.5, 30.0)], |[x]| {
        let j = |n| bessel::bessel_jn(n, x).unwrap();
        let sum = j(2) + j(0);
        let want = 2.0 / x * j(1);
        assert!(
            (sum - want).abs() <= 1e-12,
            "recurrence at {x}: {sum:e}, not {want:e}"
        );
        let wronskian = airy::airy_ai(-x / 3.0).unwrap() * airy::airy_bip(-x / 3.0).unwrap()
            - airy::airy_aip(-x / 3.0).unwrap() * airy::airy_bi(-x / 3.0).unwrap();
        close("wronskian", wronskian, 1.0 / core::f64::consts::PI, 1e-11);
    });
}

#[test]
fn lambert_w_solves_its_equation() {
    law(8, [(-0.36, 50.0)], |[x]| {
        let w = lambert_w::lambert_w0(x).unwrap();
        assert!(
            (w * w.exp() - x).abs() <= 1e-12 * x.abs().max(1.0),
            "W at {x}"
        );
    });
}

#[test]
fn fresnel_and_sine_integral_are_odd() {
    law(9, [(0.1, 10.0)], |[x]| {
        close(
            "C",
            fresnel::fresnel_c(-x).unwrap(),
            -fresnel::fresnel_c(x).unwrap(),
            1e-13,
        );
        close(
            "S",
            fresnel::fresnel_s(-x).unwrap(),
            -fresnel::fresnel_s(x).unwrap(),
            1e-13,
        );
        close(
            "Si",
            trig_integrals::sin_integral(-x).unwrap(),
            -trig_integrals::sin_integral(x).unwrap(),
            1e-13,
        );
    });
}

#[test]
fn kummer_transformation_of_the_confluent_function() {
    law(10, [(0.2, 3.0), (3.5, 6.0), (0.1, 5.0)], |[a, b, x]| {
        close(
            "M(a,b,x)",
            hyp1f1::hyp1f1(a, b, x).unwrap(),
            x.exp() * hyp1f1::hyp1f1(b - a, b, -x).unwrap(),
            1e-10,
        );
    });
}

#[test]
fn logit_and_expit_are_inverse_functions_and_log_sum_exp_is_ordered() {
    law(
        11,
        [(0.001, 0.999), (-30.0, 30.0), (-30.0, 30.0)],
        |[p, x, y]| {
            close(
                "round trip",
                stable::expit(stable::logit(p).unwrap()),
                p,
                1e-12,
            );
            let both = stable::logaddexp(x, y);
            assert!(both >= x.max(y) && both <= x.max(y) + core::f64::consts::LN_2 + 1e-15);
        },
    );
}

#[test]
fn dilogarithm_reflection() {
    law(12, [(0.05, 0.95)], |[x]| {
        let sum = polygamma::dilog(x).unwrap() + polygamma::dilog(1.0 - x).unwrap();
        let want = core::f64::consts::PI.powi(2) / 6.0 - x.ln() * (1.0 - x).ln();
        close("reflection", sum, want, 1e-12);
    });
}

#[test]
fn exponential_integral_recurrence() {
    law(13, [(0.2, 20.0)], |[x]| {
        // The recurrence E_2(x) = e^-x - x E_1(x).
        let e1 = incomplete_gamma::expint_e1(x).unwrap();
        let e2 = incomplete_gamma::expint_en(2, x).unwrap();
        close("E2", e2, (-x).exp() - x * e1, 1e-10);
    });
}

#[test]
fn zeta_is_the_hurwitz_zeta_at_one_and_the_complex_zeta_on_the_real_line() {
    law(14, [(1.5, 12.0)], |[s]| {
        let z = polygamma::zeta(s).unwrap();
        close(
            "hurwitz",
            polygamma::hurwitz_zeta(s, 1.0).unwrap(),
            z,
            1e-12,
        );
        close(
            "complex",
            zeta_complex::zeta_complex(s, 0.0).unwrap().0,
            z,
            1e-11,
        );
    });
}

#[test]
fn complex_error_function_on_the_real_line_is_the_real_one() {
    law(15, [(0.05, 3.0)], |[x]| {
        close(
            "erf",
            faddeeva::erf_complex(x, 0.0).unwrap().0,
            erf(x).unwrap(),
            1e-12,
        );
    });
}

#[test]
fn hypergeometric_with_equal_parameters_is_a_power() {
    law(16, [(0.2, 3.0), (1.0, 5.0), (0.05, 0.9)], |[a, b, x]| {
        close(
            "2F1(a,b;b;x)",
            hyp2f1::hyp2f1(a, b, b, x).unwrap(),
            (1.0 - x).powf(-a),
            1e-11,
        );
    });
}

#[test]
fn half_order_bessel_function_is_elementary() {
    law(17, [(0.2, 2.4)], |[x]| {
        let want = (2.0 / (core::f64::consts::PI * x)).sqrt() * x.sin();
        let got = bessel_real::bessel_j_nu(0.5, x).unwrap();
        assert!(
            (got - want).abs() <= 1e-12,
            "J_1/2({x}): {got:e}, not {want:e}"
        );
    });
}

#[test]
fn chi_square_cdf_and_survival_sum_to_one() {
    law(18, [(0.1, 40.0), (1.0, 30.0)], |[x, k]| {
        close(
            "sum",
            distributions::chi2_cdf(x, k).unwrap() + distributions::chi2_sf(x, k).unwrap(),
            1.0,
            1e-13,
        );
    });
}

#[test]
fn polylog_of_order_one_is_a_logarithm() {
    law(19, [(-0.9, 0.9)], |[x]| {
        close(
            "Li1",
            polylog::polylog(1.0, x).unwrap(),
            -(1.0 - x).ln(),
            1e-12,
        );
    });
}
