//! Shared plain-call inventory. Inputs are ordinary points, not oracle values.
use ricemath_special::{Error, Float};
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) fn signatures(root: &Path) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    for entry in std::fs::read_dir(root.join("src")).expect("read src") {
        let path = entry.expect("source entry").path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let module = path.file_stem().expect("module").to_string_lossy();
        let source = std::fs::read_to_string(&path).expect("source");
        for line in source.lines().filter(|line| line.starts_with("pub fn ")) {
            let signature = line.split('{').next().expect("signature").trim();
            let name = signature
                .trim_start_matches("pub fn ")
                .split(['<', '('])
                .next()
                .expect("name");
            found.insert(
                format!("rust:{module}::{name}"),
                signature.split_whitespace().collect::<Vec<_>>().join(" "),
            );
        }
        if module == "lib" {
            for declaration in source.split("pub use ").skip(1) {
                let signature = declaration
                    .split(';')
                    .next()
                    .expect("re-export")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
                found.insert(format!("export:{signature}"), signature.clone());
            }
        }
        if module == "float" {
            let trait_body = source
                .split("pub trait Float")
                .nth(1)
                .expect("Float trait")
                .split("\n}\n")
                .next()
                .expect("trait body");
            for line in trait_body
                .lines()
                .map(str::trim)
                .filter(|line| line.starts_with("fn "))
            {
                let name = line
                    .trim_start_matches("fn ")
                    .split('(')
                    .next()
                    .expect("method");
                found.insert(format!("helper:Float::{name}"), line.to_owned());
            }
        }
    }
    let header =
        std::fs::read_to_string(root.join("capi/include/ricemath_special.h")).expect("C header");
    for line in header
        .lines()
        .filter(|line| line.contains("rm_special_") && line.ends_with(';') && line.contains('('))
    {
        let name = line
            .split("rm_special_")
            .nth(1)
            .expect("C name")
            .split('(')
            .next()
            .expect("name");
        found.insert(
            format!("c:rm_special_{name}"),
            line.split_whitespace().collect::<Vec<_>>().join(" "),
        );
    }
    found
}

const SAMPLES: &[(&str, &[f64])] = &[
    ("beta::beta", &[2.0, 0.25]),
    ("beta::beta", &[2.5, 0.5]),
    ("beta::beta", &[3.0, 0.75]),
    ("beta::ln_beta", &[2.0, 0.25]),
    ("beta::ln_beta", &[2.5, 0.5]),
    ("beta::ln_beta", &[3.0, 0.75]),
    ("beta_inc_inv::beta_inc_inv", &[2.0, 3.0, 0.25]),
    ("beta_inc_inv::beta_inc_inv", &[2.5, 3.5, 0.5]),
    ("beta_inc_inv::beta_inc_inv", &[3.0, 4.0, 0.75]),
    ("erf::erf", &[0.25]),
    ("erf::erf", &[0.5]),
    ("erf::erf", &[0.75]),
    ("erf::erfc", &[0.25]),
    ("erf::erfc", &[0.5]),
    ("erf::erfc", &[0.75]),
    ("erf_inv::erf_inv", &[0.25]),
    ("erf_inv::erf_inv", &[0.5]),
    ("erf_inv::erf_inv", &[0.75]),
    ("erf_inv::erfc_inv", &[0.25]),
    ("erf_inv::erfc_inv", &[0.5]),
    ("erf_inv::erfc_inv", &[0.75]),
    ("erf_inv::normal_quantile", &[0.25]),
    ("erf_inv::normal_quantile", &[0.5]),
    ("erf_inv::normal_quantile", &[0.75]),
    ("erf_inv::normal_quantile_upper", &[0.25]),
    ("erf_inv::normal_quantile_upper", &[0.5]),
    ("erf_inv::normal_quantile_upper", &[0.75]),
    ("erf_inv::ln_normal_quantile", &[-0.25]),
    ("erf_inv::ln_normal_quantile", &[-0.5]),
    ("erf_inv::ln_normal_quantile", &[-0.75]),
    ("erfcx::erfcx", &[0.25]),
    ("erfcx::erfcx", &[0.5]),
    ("erfcx::erfcx", &[0.75]),
    ("erfcx::dawson", &[0.25]),
    ("erfcx::dawson", &[0.5]),
    ("erfcx::dawson", &[0.75]),
    ("erfcx::erfi", &[0.25]),
    ("erfcx::erfi", &[0.5]),
    ("erfcx::erfi", &[0.75]),
    ("erfcx::ln_erfc", &[0.25]),
    ("erfcx::ln_erfc", &[0.5]),
    ("erfcx::ln_erfc", &[0.75]),
    ("erfcx::normal_cdf", &[0.25]),
    ("erfcx::normal_cdf", &[0.5]),
    ("erfcx::normal_cdf", &[0.75]),
    ("erfcx::ln_normal_cdf", &[0.25]),
    ("erfcx::ln_normal_cdf", &[0.5]),
    ("erfcx::ln_normal_cdf", &[0.75]),
    ("gamma::gamma", &[0.25]),
    ("gamma::gamma", &[0.5]),
    ("gamma::gamma", &[0.75]),
    ("gamma::ln_gamma", &[0.25]),
    ("gamma::ln_gamma", &[0.5]),
    ("gamma::ln_gamma", &[0.75]),
    ("gamma::gamma_sign", &[0.25]),
    ("gamma::gamma_sign", &[0.5]),
    ("gamma::gamma_sign", &[0.75]),
    ("gamma_inv::gamma_p_inv", &[2.0, 0.25]),
    ("gamma_inv::gamma_p_inv", &[2.5, 0.5]),
    ("gamma_inv::gamma_p_inv", &[3.0, 0.75]),
    ("gamma_inv::gamma_q_inv", &[2.0, 0.25]),
    ("gamma_inv::gamma_q_inv", &[2.5, 0.5]),
    ("gamma_inv::gamma_q_inv", &[3.0, 0.75]),
    ("gamma_ratio::gamma_ratio", &[2.0, 0.25]),
    ("gamma_ratio::gamma_ratio", &[2.5, 0.5]),
    ("gamma_ratio::gamma_ratio", &[3.0, 0.75]),
    ("gamma_ratio::pochhammer", &[2.0, 0.25]),
    ("gamma_ratio::pochhammer", &[2.5, 0.5]),
    ("gamma_ratio::pochhammer", &[3.0, 0.75]),
    ("gamma_ratio::binomial", &[4.5, 0.5]),
    ("gamma_ratio::binomial", &[6.5, 1.5]),
    ("gamma_ratio::binomial", &[8.5, 2.5]),
    ("gamma_ratio::ln_binomial", &[4.5, 0.5]),
    ("gamma_ratio::ln_binomial", &[6.5, 1.5]),
    ("gamma_ratio::ln_binomial", &[8.5, 2.5]),
    ("gamma_ratio::ln_pochhammer", &[2.0, 0.25]),
    ("gamma_ratio::ln_pochhammer", &[2.5, 0.5]),
    ("gamma_ratio::ln_pochhammer", &[3.0, 0.75]),
    ("incomplete_beta::beta_inc", &[2.0, 3.0, 0.25]),
    ("incomplete_beta::beta_inc", &[2.5, 3.5, 0.5]),
    ("incomplete_beta::beta_inc", &[3.0, 4.0, 0.75]),
    ("incomplete_beta::beta_inc_c", &[2.0, 3.0, 0.25]),
    ("incomplete_beta::beta_inc_c", &[2.5, 3.5, 0.5]),
    ("incomplete_beta::beta_inc_c", &[3.0, 4.0, 0.75]),
    ("incomplete_beta::student_t_cdf", &[2.0, 0.25]),
    ("incomplete_beta::student_t_cdf", &[2.5, 0.5]),
    ("incomplete_beta::student_t_cdf", &[3.0, 0.75]),
    ("incomplete_beta::f_cdf", &[2.0, 3.0, 0.25]),
    ("incomplete_beta::f_cdf", &[2.5, 3.5, 0.5]),
    ("incomplete_beta::f_cdf", &[3.0, 4.0, 0.75]),
    ("incomplete_beta::f_sf", &[2.0, 3.0, 0.25]),
    ("incomplete_beta::f_sf", &[2.5, 3.5, 0.5]),
    ("incomplete_beta::f_sf", &[3.0, 4.0, 0.75]),
    ("incomplete_beta::binomial_cdf", &[1.0, 5.0, 0.25]),
    ("incomplete_beta::binomial_cdf", &[2.0, 6.0, 0.5]),
    ("incomplete_beta::binomial_cdf", &[3.0, 7.0, 0.75]),
    ("incomplete_gamma::expint_en", &[2.0, 0.25]),
    ("incomplete_gamma::expint_en", &[3.0, 0.5]),
    ("incomplete_gamma::expint_en", &[4.0, 0.75]),
    ("incomplete_gamma::expint_e1", &[0.25]),
    ("incomplete_gamma::expint_e1", &[0.5]),
    ("incomplete_gamma::expint_e1", &[0.75]),
    ("incomplete_gamma::gamma_p", &[2.0, 0.25]),
    ("incomplete_gamma::gamma_p", &[2.5, 0.5]),
    ("incomplete_gamma::gamma_p", &[3.0, 0.75]),
    ("incomplete_gamma::gamma_q", &[2.0, 0.25]),
    ("incomplete_gamma::gamma_q", &[2.5, 0.5]),
    ("incomplete_gamma::gamma_q", &[3.0, 0.75]),
    ("polygamma::digamma", &[0.25]),
    ("polygamma::digamma", &[0.5]),
    ("polygamma::digamma", &[0.75]),
    ("polygamma::trigamma", &[0.25]),
    ("polygamma::trigamma", &[0.5]),
    ("polygamma::trigamma", &[0.75]),
    ("polygamma::polygamma", &[2.0, 0.25]),
    ("polygamma::polygamma", &[3.0, 0.5]),
    ("polygamma::polygamma", &[4.0, 0.75]),
    ("polygamma::hurwitz_zeta", &[2.0, 0.25]),
    ("polygamma::hurwitz_zeta", &[2.5, 0.5]),
    ("polygamma::hurwitz_zeta", &[3.0, 0.75]),
    ("polygamma::zeta", &[2.0]),
    ("polygamma::zeta", &[2.5]),
    ("polygamma::zeta", &[3.0]),
    ("polygamma::zetac", &[2.0]),
    ("polygamma::zetac", &[2.5]),
    ("polygamma::zetac", &[3.0]),
    ("polygamma::dilog", &[0.25]),
    ("polygamma::dilog", &[0.5]),
    ("polygamma::dilog", &[0.75]),
    ("polygamma::dirichlet_eta", &[2.0]),
    ("polygamma::dirichlet_eta", &[2.5]),
    ("polygamma::dirichlet_eta", &[3.0]),
    ("struve::struve_h0", &[0.25]),
    ("struve::struve_h0", &[0.5]),
    ("struve::struve_h0", &[0.75]),
    ("struve::struve_h1", &[0.25]),
    ("struve::struve_h1", &[0.5]),
    ("struve::struve_h1", &[0.75]),
    ("struve::struve_l0", &[0.25]),
    ("struve::struve_l0", &[0.5]),
    ("struve::struve_l0", &[0.75]),
    ("struve::struve_l1", &[0.25]),
    ("struve::struve_l1", &[0.5]),
    ("struve::struve_l1", &[0.75]),
];

pub(crate) fn samples() -> impl Iterator<Item = (&'static str, &'static [f64])> {
    SAMPLES.iter().copied()
}

pub(crate) fn evaluate<T: Float>(name: &str, args: &[f64]) -> Result<T, Error> {
    let mut values = args.iter().copied();
    let a = T::from_f64(values.next().unwrap_or(0.0));
    let b = T::from_f64(values.next().unwrap_or(0.0));
    let c = T::from_f64(values.next().unwrap_or(0.0));
    match name {
        "beta::beta" => ricemath_special::beta::beta(a, b),
        "beta::ln_beta" => ricemath_special::beta::ln_beta(a, b),
        "beta_inc_inv::beta_inc_inv" => ricemath_special::beta_inc_inv::beta_inc_inv(a, b, c),
        "erf::erf" => ricemath_special::erf::erf(a),
        "erf::erfc" => ricemath_special::erf::erfc(a),
        "erf_inv::erf_inv" => ricemath_special::erf_inv::erf_inv(a),
        "erf_inv::erfc_inv" => ricemath_special::erf_inv::erfc_inv(a),
        "erf_inv::normal_quantile" => ricemath_special::erf_inv::normal_quantile(a),
        "erf_inv::normal_quantile_upper" => ricemath_special::erf_inv::normal_quantile_upper(a),
        "erf_inv::ln_normal_quantile" => ricemath_special::erf_inv::ln_normal_quantile(a),
        "erfcx::erfcx" => ricemath_special::erfcx::erfcx(a),
        "erfcx::dawson" => ricemath_special::erfcx::dawson(a),
        "erfcx::erfi" => ricemath_special::erfcx::erfi(a),
        "erfcx::ln_erfc" => ricemath_special::erfcx::ln_erfc(a),
        "erfcx::normal_cdf" => ricemath_special::erfcx::normal_cdf(a),
        "erfcx::ln_normal_cdf" => ricemath_special::erfcx::ln_normal_cdf(a),
        "gamma::gamma" => ricemath_special::gamma::gamma(a),
        "gamma::ln_gamma" => ricemath_special::gamma::ln_gamma(a),
        "gamma::gamma_sign" => ricemath_special::gamma::gamma_sign(a),
        "gamma_inv::gamma_p_inv" => ricemath_special::gamma_inv::gamma_p_inv(a, b),
        "gamma_inv::gamma_q_inv" => ricemath_special::gamma_inv::gamma_q_inv(a, b),
        "gamma_ratio::gamma_ratio" => ricemath_special::gamma_ratio::gamma_ratio(a, b),
        "gamma_ratio::pochhammer" => ricemath_special::gamma_ratio::pochhammer(a, b),
        "gamma_ratio::binomial" => ricemath_special::gamma_ratio::binomial(a, b),
        "gamma_ratio::ln_binomial" => ricemath_special::gamma_ratio::ln_binomial(a, b),
        "gamma_ratio::ln_pochhammer" => ricemath_special::gamma_ratio::ln_pochhammer(a, b),
        "incomplete_beta::beta_inc" => ricemath_special::incomplete_beta::beta_inc(a, b, c),
        "incomplete_beta::beta_inc_c" => ricemath_special::incomplete_beta::beta_inc_c(a, b, c),
        "incomplete_beta::student_t_cdf" => ricemath_special::incomplete_beta::student_t_cdf(a, b),
        "incomplete_beta::f_cdf" => ricemath_special::incomplete_beta::f_cdf(a, b, c),
        "incomplete_beta::f_sf" => ricemath_special::incomplete_beta::f_sf(a, b, c),
        "incomplete_beta::binomial_cdf" => ricemath_special::incomplete_beta::binomial_cdf(a, b, c),
        "incomplete_gamma::expint_en" => ricemath_special::incomplete_gamma::expint_en(
            args.first()
                .and_then(|n| n.to_string().parse::<u32>().ok())
                .unwrap_or(2),
            b,
        ),
        "incomplete_gamma::expint_e1" => ricemath_special::incomplete_gamma::expint_e1(a),
        "incomplete_gamma::gamma_p" => ricemath_special::incomplete_gamma::gamma_p(a, b),
        "incomplete_gamma::gamma_q" => ricemath_special::incomplete_gamma::gamma_q(a, b),
        "polygamma::digamma" => ricemath_special::polygamma::digamma(a),
        "polygamma::trigamma" => ricemath_special::polygamma::trigamma(a),
        "polygamma::polygamma" => ricemath_special::polygamma::polygamma(
            args.first()
                .and_then(|n| n.to_string().parse::<u32>().ok())
                .unwrap_or(2),
            b,
        ),
        "polygamma::hurwitz_zeta" => ricemath_special::polygamma::hurwitz_zeta(a, b),
        "polygamma::zeta" => ricemath_special::polygamma::zeta(a),
        "polygamma::zetac" => ricemath_special::polygamma::zetac(a),
        "polygamma::dilog" => ricemath_special::polygamma::dilog(a),
        "polygamma::dirichlet_eta" => ricemath_special::polygamma::dirichlet_eta(a),
        "struve::struve_h0" => ricemath_special::struve::struve_h0(a),
        "struve::struve_h1" => ricemath_special::struve::struve_h1(a),
        "struve::struve_l0" => ricemath_special::struve::struve_l0(a),
        "struve::struve_l1" => ricemath_special::struve::struve_l1(a),
        _ => Err(Error::InvalidInput {
            name: "function",
            reason: "unknown plain call",
        }),
    }
}
