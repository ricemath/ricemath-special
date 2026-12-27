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
        assert!(ada.contains(&format!("`{rust}`")), "Ada exclusion: {rust}");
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
