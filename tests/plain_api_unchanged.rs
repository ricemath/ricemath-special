//! Plain API compatibility pins. Regenerate explicitly with:
//! `python3 -I tools/oracle/gen_plain_api.py`
//! The tests only read data; regeneration must be reviewed as an API change.
#[path = "support/plain_api.rs"]
mod plain_api;

use std::collections::BTreeMap;
use std::path::Path;

fn pins() -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/plain_api.txt"))
        .expect("generate plain_api.txt with tools/oracle/gen_plain_api.py")
}

fn check_signatures(data: &str, current: &BTreeMap<String, String>) -> Result<(), String> {
    let mut pinned = BTreeMap::new();
    for line in data.lines().filter(|line| line.starts_with("signature\t")) {
        let fields: Vec<_> = line.split('\t').collect();
        let key = fields[1];
        if current.get(key).map(String::as_str) != Some(fields[2]) {
            return Err(format!("{key}: signature changed or missing"));
        }
        if pinned.insert(key.to_owned(), fields[2]).is_some() {
            return Err(format!("{key}: duplicate signature pin"));
        }
    }
    for (name, _) in plain_api::samples() {
        let bare = name.split("::").last().expect("function name");
        for key in [
            format!("rust:{name}"),
            format!("c:rm_special_{bare}"),
            format!("c:rm_special_{bare}_f32"),
        ] {
            if !pinned.contains_key(&key) {
                return Err(format!("{key}: signature pin missing"));
            }
        }
    }
    Ok(())
}

fn check_results(data: &str) -> Result<(), String> {
    let mut counts: BTreeMap<&str, std::collections::BTreeSet<&str>> = BTreeMap::new();
    for line in data.lines().filter(|line| line.starts_with("bits\t")) {
        let fields: Vec<_> = line.split('\t').collect();
        let name = fields[1];
        let args: Vec<f64> = fields[2]
            .split(',')
            .map(|v| v.parse().expect("input"))
            .collect();
        let y64 = plain_api::evaluate::<f64>(name, &args).map_err(|e| format!("{name}: {e}"))?;
        let y32 = plain_api::evaluate::<f32>(name, &args).map_err(|e| format!("{name}: {e}"))?;
        if format!("{:016x}", y64.to_bits()) != fields[3] {
            return Err(format!("{name}: f64 result changed"));
        }
        if format!("{:08x}", y32.to_bits()) != fields[4] {
            return Err(format!("{name}: f32 result changed"));
        }
        if !counts.entry(name).or_default().insert(fields[2]) {
            return Err(format!("{name}: duplicate result pin"));
        }
    }
    for (name, _) in plain_api::samples() {
        if counts.get(name).is_none_or(|points| points.len() < 3) {
            return Err(format!("{name}: needs three distinct pinned points"));
        }
    }
    Ok(())
}

#[test]
fn given_plain_signatures_when_compared_then_existing_declarations_stay_pinned() {
    let current = plain_api::signatures(Path::new(env!("CARGO_MANIFEST_DIR")));
    check_signatures(&pins(), &current).unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn given_plain_results_when_called_then_both_float_types_keep_their_bits() {
    check_results(&pins()).unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn given_cargo_toml_when_read_then_libm_is_the_exact_version() {
    // All ricemath libraries use one version of libm; another one makes two libraries unusable together.
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .expect("Cargo.toml");
    let line = text
        .lines()
        .find(|line| line.trim_start().starts_with("libm"))
        .expect("a libm line");
    assert!(
        line.contains("\"=0.2.16\""),
        "libm is not pinned to =0.2.16: {line}"
    );
    assert!(
        !line.contains("force-soft-floats"),
        "force-soft-floats is on: {line}"
    );
}

#[test]
fn given_changed_or_missing_signatures_when_checked_then_the_function_is_named() {
    let current = plain_api::signatures(Path::new(env!("CARGO_MANIFEST_DIR")));
    let data = pins();
    for key in [
        "rust:gamma::gamma",
        "c:rm_special_gamma",
        "c:rm_special_gamma_f32",
    ] {
        let mut changed = current.clone();
        changed.insert(key.to_owned(), "changed signature".to_owned());
        assert!(check_signatures(&data, &changed).unwrap_err().contains(key));
        changed.remove(key);
        assert!(check_signatures(&data, &changed).unwrap_err().contains(key));
        let missing_pin = data
            .lines()
            .filter(|line| !line.starts_with(&format!("signature\t{key}\t")))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            check_signatures(&missing_pin, &current)
                .unwrap_err()
                .contains(key)
        );
    }
    let mut added = current;
    added.insert(
        "rust:future::new_function".to_owned(),
        "pub fn new_function()".to_owned(),
    );
    assert!(
        check_signatures(&data, &added).is_ok(),
        "new functions are allowed"
    );
}

#[test]
fn given_changed_or_missing_result_bits_when_checked_then_the_function_is_named() {
    let data = pins();
    let row = data
        .lines()
        .find(|line| line.starts_with("bits\tgamma::gamma\t"))
        .expect("gamma pin");
    for field in [3, 4] {
        let mut fields: Vec<_> = row.split('\t').collect();
        fields[field] = "0000000000000000";
        let changed = data.replacen(row, &fields.join("\t"), 1);
        assert!(
            check_results(&changed)
                .unwrap_err()
                .contains("gamma::gamma")
        );
    }
    let missing = data.replacen(row, "", 1);
    assert!(
        check_results(&missing)
            .unwrap_err()
            .contains("gamma::gamma")
    );
}

#[test]
fn given_public_functions_when_scope_is_checked_then_each_has_a_decision() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let page =
        std::fs::read_to_string(root.join("docs/uncertainty-scope.md")).expect("scope table");
    for key in plain_api::signatures(root)
        .keys()
        .filter(|key| key.starts_with("rust:") || key.starts_with("helper:"))
    {
        let name = key.split_once(':').expect("prefix").1;
        let row = page
            .lines()
            .find(|line| line.starts_with(&format!("| `{name}` |")))
            .unwrap_or_else(|| panic!("{name}: missing uncertainty scope row"));
        assert!(
            row.contains("| In scope |") || row.contains("| Out of scope:"),
            "{name}: no scope decision"
        );
    }
}

// This explicit exporter prints the snapshot for the generator; it never writes a file.
#[test]
#[ignore = "run only through the snapshot generator"]
fn export_plain_snapshot() {
    for (key, signature) in plain_api::signatures(Path::new(env!("CARGO_MANIFEST_DIR"))) {
        println!("signature\t{key}\t{signature}");
    }
    for (name, args) in plain_api::samples() {
        let inputs = args
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let y64 = plain_api::evaluate::<f64>(name, args).unwrap_or_else(|e| panic!("{name}: {e}"));
        let y32 = plain_api::evaluate::<f32>(name, args).unwrap_or_else(|e| panic!("{name}: {e}"));
        println!(
            "bits\t{name}\t{inputs}\t{:016x}\t{:08x}",
            y64.to_bits(),
            y32.to_bits()
        );
    }
}

// not here: airy: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: airy_ai: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: airy_ai_zeros: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: airy_aie: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: airy_aip: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: airy_aip_zeros: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: airy_aipe: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: airy_bi: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: airy_bi_zeros: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: airy_bie: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: airy_bip: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: airy_bip_zeros: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: airy_bipe: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: airy_scaled: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_i0: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_i0e: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_i1: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_i1e: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_i_fill: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_i_nu: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_i_nu_scaled: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_ie_fill: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_ik_nu: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_in: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_ine: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_j0: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_j1: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_j_fill: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_j_nu: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_j_prime_zero: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_j_zero: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_j_zeros: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_jn: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_jy_nu: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_k0: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_k0e: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_k1: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_k1e: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_k_fill: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_k_nu: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_k_nu_scaled: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_ke_fill: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_kn: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_kne: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_y0: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_y1: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_y_fill: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_y_nu: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_y_zero: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bessel_yn: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: binomial_sf: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bose_einstein: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: bulk_stats_merge: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: call_batch: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: call_batch_stats: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: chi2_cdf: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: chi2_sf: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: chi_square_quantile: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: chi_square_quantile_upper: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: cos_integral: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: cos_integral_cin: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: cosh_integral: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: cosm1: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: dirichlet_character_info: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: dirichlet_character_value: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: dirichlet_l: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: entr: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: erf_complex: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: erfc_complex: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: erfi_complex: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: error_kind: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: error_kind_name: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: expint_ei: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: expint_ei_scaled: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: expint_ein: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: expit: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: exprel: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: f_quantile: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: f_quantile_upper: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: faddeeva_w: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: fermi_dirac: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: fermi_dirac_half: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: fermi_dirac_minus_half: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: fermi_dirac_three_halves: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: fresnel: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: fresnel_c: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: fresnel_f: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: fresnel_g: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: fresnel_s: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: function_arity: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: function_count: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: function_id: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: function_name: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: gamma_dist_cdf: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: gamma_dist_quantile: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: gamma_dist_sf: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: gram_point: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: hardy_z: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: hurwitz_zeta_complex: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: hyp1f1: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: hyp1f1_regularized: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: hyp2f1: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: hyp2f1_regularized: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: hyperu: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: hypot3: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: lambert_w0: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: lambert_w0_branch: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: lambert_w0_prime: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: lambert_w0_prime_branch: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: lambert_wm1: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: lambert_wm1_branch: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: lambert_wm1_prime: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: lambert_wm1_prime_branch: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: ln_hyp1f1: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: log1mexp: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: log1pexp: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: log1pmx: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: log_expit: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: log_integral: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: log_integral_offset: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: logaddexp: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: logit: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: logsubexp: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: logsumexp: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: logsumexp_weighted: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: neg_binomial_cdf: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: note_text: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: poisson_cdf: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: poisson_sf: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: polylog: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: powm1: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: rel_entr: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: riemann_siegel_theta: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: sin_cos_integral: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: sin_integral: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: sin_integral_si: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: sinc: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: sinc_pi: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: sinh_integral: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: spherical_bessel_j: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: spherical_bessel_y: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: sqrt1pm1: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: stieltjes_gamma: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: student_t_ppf: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: student_t_sf: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: student_t_two_sided_quantile: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: summary_init: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: summary_merge: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: summary_values_get: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: trig_integral_f: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: trig_integral_g: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: voigt_profile: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: voigt_profile_dgamma: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: voigt_profile_dsigma: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: voigt_profile_dx: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: wright_omega: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: wright_omega_prime: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: xlog1py: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: xlogy: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: zeta_complex: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
// not here: zeta_zero: no row in tests/data/plain_api.txt; the pins hold only the rows that tools/oracle/gen_plain_api.py writes
