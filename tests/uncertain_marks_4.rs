//! Regression checks for the eleven uncertainty decisions in this task.
#![cfg(test)]

#[test]
fn named_functions_have_no_pending_reason() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let lists = root.join("docs/number-forms");
    if !lists.is_dir() {
        eprintln!("number-form lists are absent in the unpacked package");
        return;
    }
    for (module, names) in [
        (
            "bessel",
            &[
                "bessel_i_fill",
                "bessel_ie_fill",
                "bessel_j_fill",
                "bessel_k_fill",
                "bessel_ke_fill",
                "bessel_y_fill",
            ][..],
        ),
        ("stable", &["logsumexp", "logsumexp_weighted"][..]),
        (
            "zeta_complex/mod",
            &["dirichlet_l", "hurwitz_zeta_complex", "zeta_complex"][..],
        ),
    ] {
        let text = std::fs::read_to_string(lists.join(format!("{module}.tsv"))).unwrap();
        let mut lines = text.lines();
        let reason = lines
            .next()
            .unwrap()
            .split('\t')
            .position(|s| s == "reason")
            .unwrap();
        for name in names {
            let row = lines
                .clone()
                .find(|line| line.split('\t').next() == Some(name));
            let row = row.unwrap_or_else(|| panic!("{module}::{name}: absent row"));
            let reason = row.split('\t').nth(reason).unwrap();
            assert!(
                !reason.to_lowercase().contains("to do"),
                "{module}::{name}: {reason}"
            );
        }
    }
}
