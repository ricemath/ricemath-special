//! Availability of every function named by the real-order and zero expansion notes.
use std::fs;
use std::path::Path;

#[test]
fn given_expansion_notes_when_native_apis_checked_then_each_function_or_exclusion_is_named() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let go = fs::read_to_string(root.join("go/bessel_real.go")).unwrap()
        + &fs::read_to_string(root.join("go/bessel_zeros.go")).unwrap();
    let js = fs::read_to_string(root.join("wasm/js/special.js")).unwrap();
    let excel = fs::read_to_string(root.join("excel/src/airy_bessel.ts")).unwrap();
    let ada = fs::read_to_string(root.join("docs/ada.md")).unwrap();
    let ada_src = fs::read_to_string(root.join("ada/ricemath_special-bessel_real.ads")).unwrap()
        + &fs::read_to_string(root.join("ada/ricemath_special-bessel_zeros.ads")).unwrap();
    for (rust, native) in [
        ("bessel_j_nu", "BesselJNu"),
        ("bessel_y_nu", "BesselYNu"),
        ("bessel_i_nu", "BesselINu"),
        ("bessel_k_nu", "BesselKNu"),
        ("bessel_i_nu_scaled", "BesselINuScaled"),
        ("bessel_k_nu_scaled", "BesselKNuScaled"),
        ("bessel_jy_nu", "BesselJYNu"),
        ("bessel_ik_nu", "BesselIKNu"),
        ("bessel_j_zero", "BesselJZero"),
        ("bessel_y_zero", "BesselYZero"),
        ("bessel_j_prime_zero", "BesselJPrimeZero"),
        ("bessel_j_zeros", "BesselJZeros"),
    ] {
        assert!(go.contains(&format!("func {native}[")), "Go: {rust}");
        let mut camel = native.replace("JY", "Jy").replace("IK", "Ik");
        camel.replace_range(..1, "b");
        assert!(js.contains(&camel), "JavaScript: {rust}");
        assert!(
            excel.contains(&format!("function {rust}(")),
            "Excel: {rust}"
        );
        assert!(ada.contains(&format!("`{rust}`")), "Ada page: {rust}");
        let ada_name: String = rust
            .split('_')
            .map(|w| match w {
                "jy" => "JY".to_string(),
                "ik" => "IK".to_string(),
                _ => w[..1].to_uppercase() + &w[1..],
            })
            .collect::<Vec<_>>()
            .join("_");
        assert!(
            [" (", "\n"]
                .iter()
                .any(|e| ada_src.contains(&format!("function {ada_name}{e}"))
                    || ada_src.contains(&format!("procedure {ada_name}{e}"))),
            "Ada: {rust} as {ada_name}"
        );
    }
    for page in ["docs/go.md", "docs/wasm.md", "docs/excel.md", "docs/ada.md"] {
        let text = fs::read_to_string(root.join(page)).unwrap();
        for stem in ["j_nu", "y_nu", "i_nu", "k_nu", "i_nu_scaled", "k_nu_scaled"] {
            assert!(
                text.contains(&format!("`bessel_{stem}_u`")),
                "{page}: measured {stem}"
            );
        }
    }
}

/// Given the Bessel C declarations, when MATLAB wrappers are checked, then their groups stay current.
#[test]
fn given_bessel_header_when_matlab_generated_then_groups_match_checked_wrappers() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for generator in ["tools/gen_capi.py", "tools/matlab/gen_mex.py"] {
        let output = std::process::Command::new("python3")
            .args(["-I", generator, "--check"])
            .current_dir(root)
            .output()
            .expect("run the standard-library generator check");
        assert!(
            output.status.success(),
            "{generator}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
