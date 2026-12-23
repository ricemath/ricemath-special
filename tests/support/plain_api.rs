//! Shared plain-call inventory. Inputs are ordinary points, not oracle values.
use ricemath_special::{Error, Float};
use std::collections::BTreeMap;
use std::path::Path;

pub fn signatures(root: &Path) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    for entry in std::fs::read_dir(root.join("src")).expect("read src") {
        let path = entry.expect("source entry").path();
        if path.extension().is_none_or(|ext| ext != "rs") { continue; }
        let module = path.file_stem().expect("module").to_string_lossy();
        let source = std::fs::read_to_string(&path).expect("source");
        for line in source.lines().filter(|line| line.starts_with("pub fn ")) {
            let signature = line.split('{').next().expect("signature").trim();
            let name = signature.trim_start_matches("pub fn ").split(['<', '(']).next().expect("name");
            found.insert(format!("rust:{module}::{name}"), signature.split_whitespace().collect::<Vec<_>>().join(" "));
        }
        if module == "lib" {
            for declaration in source.split("pub use ").skip(1) {
                let signature = declaration.split(';').next().expect("re-export").split_whitespace().collect::<Vec<_>>().join(" ");
                found.insert(format!("export:{signature}"), signature.clone());
            }
        }
        if module == "float" {
            let trait_body = source.split("pub trait Float").nth(1).expect("Float trait").split("impl Float").next().expect("trait body");
            for line in trait_body.lines().map(str::trim).filter(|line| line.starts_with("fn ")) {
                let name = line.trim_start_matches("fn ").split('(').next().expect("method");
                found.insert(format!("helper:Float::{name}"), line.to_owned());
            }
        }
    }
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_special.h")).expect("C header");
    for line in header.lines().filter(|line| line.contains("rm_special_") && line.ends_with(';') && line.contains('(')) {
        let name = line.split("rm_special_").nth(1).expect("C name").split('(').next().expect("name");
        found.insert(format!("c:rm_special_{name}"), line.split_whitespace().collect::<Vec<_>>().join(" "));
    }
    found
}

pub fn samples() -> Vec<(&'static str, Vec<f64>)> {
    let mut points = Vec::new();
    points.push(("beta::beta", vec![2.0, 0.25]));
    points.push(("beta::beta", vec![2.5, 0.5]));
    points.push(("beta::beta", vec![3.0, 0.75]));
    points.push(("beta::ln_beta", vec![2.0, 0.25]));
    points.push(("beta::ln_beta", vec![2.5, 0.5]));
    points.push(("beta::ln_beta", vec![3.0, 0.75]));
    points.push(("beta_inc_inv::beta_inc_inv", vec![2.0, 3.0, 0.25]));
    points.push(("beta_inc_inv::beta_inc_inv", vec![2.5, 3.5, 0.5]));
    points.push(("beta_inc_inv::beta_inc_inv", vec![3.0, 4.0, 0.75]));
    points.push(("erf::erf", vec![0.25]));
    points.push(("erf::erf", vec![0.5]));
    points.push(("erf::erf", vec![0.75]));
    points.push(("erf::erfc", vec![0.25]));
    points.push(("erf::erfc", vec![0.5]));
    points.push(("erf::erfc", vec![0.75]));
    points.push(("erf_inv::erf_inv", vec![0.25]));
    points.push(("erf_inv::erf_inv", vec![0.5]));
    points.push(("erf_inv::erf_inv", vec![0.75]));
    points.push(("erf_inv::erfc_inv", vec![0.25]));
    points.push(("erf_inv::erfc_inv", vec![0.5]));
    points.push(("erf_inv::erfc_inv", vec![0.75]));
    points.push(("erf_inv::normal_quantile", vec![0.25]));
    points.push(("erf_inv::normal_quantile", vec![0.5]));
    points.push(("erf_inv::normal_quantile", vec![0.75]));
    points.push(("erf_inv::normal_quantile_upper", vec![0.25]));
    points.push(("erf_inv::normal_quantile_upper", vec![0.5]));
    points.push(("erf_inv::normal_quantile_upper", vec![0.75]));
    points.push(("erf_inv::ln_normal_quantile", vec![-0.25]));
    points.push(("erf_inv::ln_normal_quantile", vec![-0.5]));
    points.push(("erf_inv::ln_normal_quantile", vec![-0.75]));
    points.push(("erfcx::erfcx", vec![0.25]));
    points.push(("erfcx::erfcx", vec![0.5]));
    points.push(("erfcx::erfcx", vec![0.75]));
    points.push(("erfcx::dawson", vec![0.25]));
    points.push(("erfcx::dawson", vec![0.5]));
    points.push(("erfcx::dawson", vec![0.75]));
    points.push(("erfcx::erfi", vec![0.25]));
    points.push(("erfcx::erfi", vec![0.5]));
    points.push(("erfcx::erfi", vec![0.75]));
    points.push(("erfcx::ln_erfc", vec![0.25]));
    points.push(("erfcx::ln_erfc", vec![0.5]));
    points.push(("erfcx::ln_erfc", vec![0.75]));
    points.push(("erfcx::normal_cdf", vec![0.25]));
    points.push(("erfcx::normal_cdf", vec![0.5]));
    points.push(("erfcx::normal_cdf", vec![0.75]));
    points.push(("erfcx::ln_normal_cdf", vec![0.25]));
    points.push(("erfcx::ln_normal_cdf", vec![0.5]));
    points.push(("erfcx::ln_normal_cdf", vec![0.75]));
    points.push(("gamma::gamma", vec![0.25]));
    points.push(("gamma::gamma", vec![0.5]));
    points.push(("gamma::gamma", vec![0.75]));
    points.push(("gamma::ln_gamma", vec![0.25]));
    points.push(("gamma::ln_gamma", vec![0.5]));
    points.push(("gamma::ln_gamma", vec![0.75]));
    points.push(("gamma::gamma_sign", vec![0.25]));
    points.push(("gamma::gamma_sign", vec![0.5]));
    points.push(("gamma::gamma_sign", vec![0.75]));
    points.push(("gamma_inv::gamma_p_inv", vec![2.0, 0.25]));
    points.push(("gamma_inv::gamma_p_inv", vec![2.5, 0.5]));
    points.push(("gamma_inv::gamma_p_inv", vec![3.0, 0.75]));
    points.push(("gamma_inv::gamma_q_inv", vec![2.0, 0.25]));
    points.push(("gamma_inv::gamma_q_inv", vec![2.5, 0.5]));
    points.push(("gamma_inv::gamma_q_inv", vec![3.0, 0.75]));
    points.push(("gamma_ratio::gamma_ratio", vec![2.0, 0.25]));
    points.push(("gamma_ratio::gamma_ratio", vec![2.5, 0.5]));
    points.push(("gamma_ratio::gamma_ratio", vec![3.0, 0.75]));
    points.push(("gamma_ratio::pochhammer", vec![2.0, 0.25]));
    points.push(("gamma_ratio::pochhammer", vec![2.5, 0.5]));
    points.push(("gamma_ratio::pochhammer", vec![3.0, 0.75]));
    points.push(("gamma_ratio::binomial", vec![4.5, 0.5]));
    points.push(("gamma_ratio::binomial", vec![6.5, 1.5]));
    points.push(("gamma_ratio::binomial", vec![8.5, 2.5]));
    points.push(("gamma_ratio::ln_binomial", vec![4.5, 0.5]));
    points.push(("gamma_ratio::ln_binomial", vec![6.5, 1.5]));
    points.push(("gamma_ratio::ln_binomial", vec![8.5, 2.5]));
    points.push(("gamma_ratio::ln_pochhammer", vec![2.0, 0.25]));
    points.push(("gamma_ratio::ln_pochhammer", vec![2.5, 0.5]));
    points.push(("gamma_ratio::ln_pochhammer", vec![3.0, 0.75]));
    points.push(("incomplete_beta::beta_inc", vec![2.0, 3.0, 0.25]));
    points.push(("incomplete_beta::beta_inc", vec![2.5, 3.5, 0.5]));
    points.push(("incomplete_beta::beta_inc", vec![3.0, 4.0, 0.75]));
    points.push(("incomplete_beta::beta_inc_c", vec![2.0, 3.0, 0.25]));
    points.push(("incomplete_beta::beta_inc_c", vec![2.5, 3.5, 0.5]));
    points.push(("incomplete_beta::beta_inc_c", vec![3.0, 4.0, 0.75]));
    points.push(("incomplete_beta::student_t_cdf", vec![2.0, 0.25]));
    points.push(("incomplete_beta::student_t_cdf", vec![2.5, 0.5]));
    points.push(("incomplete_beta::student_t_cdf", vec![3.0, 0.75]));
    points.push(("incomplete_beta::f_cdf", vec![2.0, 3.0, 0.25]));
    points.push(("incomplete_beta::f_cdf", vec![2.5, 3.5, 0.5]));
    points.push(("incomplete_beta::f_cdf", vec![3.0, 4.0, 0.75]));
    points.push(("incomplete_beta::f_sf", vec![2.0, 3.0, 0.25]));
    points.push(("incomplete_beta::f_sf", vec![2.5, 3.5, 0.5]));
    points.push(("incomplete_beta::f_sf", vec![3.0, 4.0, 0.75]));
    points.push(("incomplete_beta::binomial_cdf", vec![1.0, 5.0, 0.25]));
    points.push(("incomplete_beta::binomial_cdf", vec![2.0, 6.0, 0.5]));
    points.push(("incomplete_beta::binomial_cdf", vec![3.0, 7.0, 0.75]));
    points.push(("incomplete_gamma::expint_en", vec![2.0, 0.25]));
    points.push(("incomplete_gamma::expint_en", vec![3.0, 0.5]));
    points.push(("incomplete_gamma::expint_en", vec![4.0, 0.75]));
    points.push(("incomplete_gamma::expint_e1", vec![0.25]));
    points.push(("incomplete_gamma::expint_e1", vec![0.5]));
    points.push(("incomplete_gamma::expint_e1", vec![0.75]));
    points.push(("incomplete_gamma::gamma_p", vec![2.0, 0.25]));
    points.push(("incomplete_gamma::gamma_p", vec![2.5, 0.5]));
    points.push(("incomplete_gamma::gamma_p", vec![3.0, 0.75]));
    points.push(("incomplete_gamma::gamma_q", vec![2.0, 0.25]));
    points.push(("incomplete_gamma::gamma_q", vec![2.5, 0.5]));
    points.push(("incomplete_gamma::gamma_q", vec![3.0, 0.75]));
    points.push(("polygamma::digamma", vec![0.25]));
    points.push(("polygamma::digamma", vec![0.5]));
    points.push(("polygamma::digamma", vec![0.75]));
    points.push(("polygamma::trigamma", vec![0.25]));
    points.push(("polygamma::trigamma", vec![0.5]));
    points.push(("polygamma::trigamma", vec![0.75]));
    points.push(("polygamma::polygamma", vec![2.0, 0.25]));
    points.push(("polygamma::polygamma", vec![3.0, 0.5]));
    points.push(("polygamma::polygamma", vec![4.0, 0.75]));
    points.push(("polygamma::hurwitz_zeta", vec![2.0, 0.25]));
    points.push(("polygamma::hurwitz_zeta", vec![2.5, 0.5]));
    points.push(("polygamma::hurwitz_zeta", vec![3.0, 0.75]));
    points.push(("polygamma::zeta", vec![2.0]));
    points.push(("polygamma::zeta", vec![2.5]));
    points.push(("polygamma::zeta", vec![3.0]));
    points.push(("polygamma::zetac", vec![2.0]));
    points.push(("polygamma::zetac", vec![2.5]));
    points.push(("polygamma::zetac", vec![3.0]));
    points.push(("polygamma::dilog", vec![0.25]));
    points.push(("polygamma::dilog", vec![0.5]));
    points.push(("polygamma::dilog", vec![0.75]));
    points.push(("polygamma::dirichlet_eta", vec![2.0]));
    points.push(("polygamma::dirichlet_eta", vec![2.5]));
    points.push(("polygamma::dirichlet_eta", vec![3.0]));
    points.push(("struve::struve_h0", vec![0.25]));
    points.push(("struve::struve_h0", vec![0.5]));
    points.push(("struve::struve_h0", vec![0.75]));
    points.push(("struve::struve_h1", vec![0.25]));
    points.push(("struve::struve_h1", vec![0.5]));
    points.push(("struve::struve_h1", vec![0.75]));
    points.push(("struve::struve_l0", vec![0.25]));
    points.push(("struve::struve_l0", vec![0.5]));
    points.push(("struve::struve_l0", vec![0.75]));
    points.push(("struve::struve_l1", vec![0.25]));
    points.push(("struve::struve_l1", vec![0.5]));
    points.push(("struve::struve_l1", vec![0.75]));
    points
}

pub fn evaluate<T: Float>(name: &str, args: &[f64]) -> Result<T, Error> {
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
        "incomplete_gamma::expint_en" => ricemath_special::incomplete_gamma::expint_en(args.first().and_then(|n| n.to_string().parse::<u32>().ok()).unwrap_or(2), b),
        "incomplete_gamma::expint_e1" => ricemath_special::incomplete_gamma::expint_e1(a),
        "incomplete_gamma::gamma_p" => ricemath_special::incomplete_gamma::gamma_p(a, b),
        "incomplete_gamma::gamma_q" => ricemath_special::incomplete_gamma::gamma_q(a, b),
        "polygamma::digamma" => ricemath_special::polygamma::digamma(a),
        "polygamma::trigamma" => ricemath_special::polygamma::trigamma(a),
        "polygamma::polygamma" => ricemath_special::polygamma::polygamma(args.first().and_then(|n| n.to_string().parse::<u32>().ok()).unwrap_or(2), b),
        "polygamma::hurwitz_zeta" => ricemath_special::polygamma::hurwitz_zeta(a, b),
        "polygamma::zeta" => ricemath_special::polygamma::zeta(a),
        "polygamma::zetac" => ricemath_special::polygamma::zetac(a),
        "polygamma::dilog" => ricemath_special::polygamma::dilog(a),
        "polygamma::dirichlet_eta" => ricemath_special::polygamma::dirichlet_eta(a),
        "struve::struve_h0" => ricemath_special::struve::struve_h0(a),
        "struve::struve_h1" => ricemath_special::struve::struve_h1(a),
        "struve::struve_l0" => ricemath_special::struve::struve_l0(a),
        "struve::struve_l1" => ricemath_special::struve::struve_l1(a),
        _ => Err(Error::InvalidInput { name: "function", reason: "unknown plain call" }),
    }
}
