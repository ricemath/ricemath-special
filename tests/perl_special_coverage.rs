//! Coverage of the Perl folder for the Airy and Bessel functions. The C header
//! `capi/include/ricemath_special.h` declares each function. Each name of `REQUIRED` must be a row
//! of the function tables in `perl/lib/Math/RiceMath/Special.pm` (a row starts with the public name
//! and the C symbol `rm_special_<name>`), or be in `OPEN` (names with a stated reason). No state
//! file exists: the lists are read from the files at run time.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

/// The 34 C names (without the prefix `rm_special_`) that the Perl folder must have.
const REQUIRED: &[&str] = &[
    "airy",
    "airy_ai",
    "airy_ai_zeros",
    "airy_aie",
    "airy_aip",
    "airy_aip_zeros",
    "airy_aipe",
    "airy_bi",
    "airy_bi_zeros",
    "airy_bie",
    "airy_bip",
    "airy_bip_zeros",
    "airy_bipe",
    "airy_scaled",
    "bessel_i0",
    "bessel_i0e",
    "bessel_i1",
    "bessel_i1e",
    "bessel_i_fill",
    "bessel_ie_fill",
    "bessel_j0",
    "bessel_j1",
    "bessel_j_fill",
    "bessel_k0",
    "bessel_k0e",
    "bessel_k1",
    "bessel_k1e",
    "bessel_k_fill",
    "bessel_ke_fill",
    "bessel_y0",
    "bessel_y1",
    "bessel_y_fill",
    "spherical_bessel_j",
    "spherical_bessel_y",
];

/// Names of `REQUIRED` that the Perl module does not have. Each entry needs a reason; "not
/// written yet" is not a reason. The list is empty: all 34 functions are in Perl.
const OPEN: &[&str] = &[];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn header_names(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter_map(|w| w.strip_prefix("rm_special_"))
        .map(str::to_string)
        .collect()
}

/// Names of the table rows `[ 'name', 'rm_special_name', ...` of the Perl module.
fn perl_names() -> BTreeSet<String> {
    let text =
        fs::read_to_string(root().join("perl/lib/Math/RiceMath/Special.pm")).expect("Special.pm");
    let mut set = BTreeSet::new();
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix("[ '") else {
            continue;
        };
        let Some((name, tail)) = rest.split_once("',") else {
            continue;
        };
        if tail
            .trim_start()
            .starts_with(&format!("'rm_special_{name}'"))
        {
            set.insert(name.to_string());
        }
    }
    set
}

fn missing(header: &BTreeSet<String>, perl: &BTreeSet<String>, open: &[&str]) -> Vec<String> {
    REQUIRED
        .iter()
        .filter(|n| !header.contains(**n) || (!perl.contains(**n) && !open.contains(*n)))
        .map(|n| (*n).to_string())
        .collect()
}

fn header() -> BTreeSet<String> {
    header_names(
        &fs::read_to_string(root().join("capi/include/ricemath_special.h")).expect("header"),
    )
}

#[test]
fn every_required_function_is_in_perl_or_open() {
    let gone = missing(&header(), &perl_names(), OPEN);
    assert!(
        gone.is_empty(),
        "not in the Perl folder and not open: {gone:?}"
    );
}

#[test]
fn open_list_has_no_name_that_the_folder_has() {
    let perl = perl_names();
    let done: Vec<&&str> = OPEN.iter().filter(|n| perl.contains(**n)).collect();
    assert!(done.is_empty(), "remove from OPEN: {done:?}");
    for n in OPEN {
        assert!(REQUIRED.contains(n), "{n} is not in REQUIRED");
    }
}

#[test]
fn copy_without_a_function_fails_and_names_it() {
    let mut perl = perl_names();
    assert!(perl.remove("bessel_j0"), "bessel_j0 is in the folder");
    let gone = missing(&header(), &perl, OPEN);
    assert_eq!(gone, vec!["bessel_j0".to_string()]);
}

/// Given the generated Perl documentation, every function has one link target.
#[test]
fn perl_documentation_has_unique_function_targets() {
    let text =
        fs::read_to_string(root().join("perl/lib/Math/RiceMath/Special.pm")).expect("Special.pm");
    let mut seen = BTreeSet::new();
    for name in text.lines().filter_map(|line| line.strip_prefix("=head2 ")) {
        assert!(
            seen.insert(name),
            "duplicate Perl documentation target: {name}"
        );
    }
}

/// Given existing POD entries, rerunning the generator preserves one copy of each entry.
#[test]
fn stable_perl_documentation_generation_is_idempotent() {
    let script = "tools/gen_stable_perl_pod.py";
    if !root().join(script).is_file() {
        return;
    }
    let temporary = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("perl-pod-idempotent");
    let module = "perl/lib/Math/RiceMath/Special.pm";
    for file in [script, module] {
        let destination = temporary.join(file);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::copy(root().join(file), destination).unwrap();
    }
    let original = fs::read_to_string(root().join(module)).unwrap();
    let pages: String = original
        .lines()
        .filter_map(|line| line.strip_prefix("=head2 "))
        .fold(String::new(), |mut pages, name| {
            pages.push_str("#### ");
            pages.push_str(name);
            pages.push_str("\n\n**In plain words:** Example description.\n");
            pages
        });
    fs::create_dir_all(temporary.join("docs/pages")).unwrap();
    fs::write(temporary.join("docs/pages/functions.md"), pages).unwrap();
    let generate = || {
        let output = std::process::Command::new("python3")
            .args(["-I", script])
            .current_dir(&temporary)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        fs::read_to_string(temporary.join(module)).unwrap()
    };
    let once = generate();
    assert_eq!(generate(), once);
    assert_eq!(
        once.matches("=head2 ").count(),
        original.matches("=head2 ").count()
    );
    assert!(once.contains("=head2 bessel_yn\n"));
}
