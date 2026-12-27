//! Coverage of the COBOL folder for the Airy, Bessel and stable helper functions (42 of part 1 and 12 of part 2). The C header
//! `capi/include/ricemath_special.h` declares each function. Each name of `REQUIRED` must be
//! declared in the header and be called with `CALL "rm_special_<name>"` in a file of `cobol/`
//! (`.cob` or `.cpy`), or be in `EXCEPTIONS` (a name with the reason). No state file exists: the
//! lists are read from the files at run time. One test compiles and runs
//! `cobol/tests/special_extra.cob` (skipped when `cobc` is not installed).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The 54 C names (without the prefix `rm_special_`) that the COBOL folder must call.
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
    "cosm1",
    "expit",
    "exprel",
    "hypot3",
    "log1mexp",
    "log1pexp",
    "log1pmx",
    "log_expit",
    "logaddexp",
    "logit",
    "logsubexp",
    "logsumexp",
    "logsumexp_weighted",
    "powm1",
    "rel_entr",
    "sinc",
    "sinc_pi",
    "spherical_bessel_j",
    "spherical_bessel_y",
    "sqrt1pm1",
    "xlog1py",
    "xlogy",
];

/// Names of `REQUIRED` that COBOL does not call, each with the reason. The list is empty: COBOL
/// calls the C function directly, so all 54 functions are called.
const EXCEPTIONS: &[(&str, &str)] = &[];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn header_names(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter_map(|w| w.strip_prefix("rm_special_"))
        .map(str::to_string)
        .collect()
}

fn collect(dir: &Path, out: &mut String) {
    for entry in fs::read_dir(dir).expect("read dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|e| e == "cob" || e == "cpy") {
            out.push_str(&fs::read_to_string(&path).expect("read file"));
            out.push('\n');
        }
    }
}

/// The names that the text of the COBOL folder calls: `"rm_special_<name>"` in quotes.
fn cobol_names(text: &str) -> BTreeSet<String> {
    text.split('"')
        .filter_map(|w| w.strip_prefix("rm_special_"))
        .map(str::to_string)
        .collect()
}

/// The names that a failing run lists: required, not an exception, not in the header or the folder.
fn missing(header: &BTreeSet<String>, cobol: &BTreeSet<String>) -> Vec<String> {
    REQUIRED
        .iter()
        .filter(|n| {
            !header.contains(**n)
                || (!cobol.contains(**n) && !EXCEPTIONS.iter().any(|(e, _)| e == *n))
        })
        .map(|n| (*n).to_string())
        .collect()
}

/// The package copy of the crate has no `cobol/` or `capi/` folder: the tests then skip.
fn in_repo() -> bool {
    root().join("cobol").is_dir() && root().join("capi/include/ricemath_special.h").is_file()
}

fn header() -> BTreeSet<String> {
    header_names(
        &fs::read_to_string(root().join("capi/include/ricemath_special.h")).expect("header"),
    )
}

fn folder_text() -> String {
    let mut text = String::new();
    collect(&root().join("cobol"), &mut text);
    text
}

// Given the COBOL folder, when the header is read, then each of the 54 names is called.
#[test]
fn every_required_function_is_in_cobol_or_an_exception() {
    if !in_repo() {
        return;
    }
    let gone = missing(&header(), &cobol_names(&folder_text()));
    assert!(gone.is_empty(), "not called in cobol/: {gone:?}");
}

// Given the exception list, when it is read, then each name has a reason and is not called.
#[test]
fn exceptions_have_a_reason_and_are_not_called() {
    if !in_repo() {
        return;
    }
    let names = cobol_names(&folder_text());
    for (n, why) in EXCEPTIONS {
        assert!(REQUIRED.contains(n), "{n} is not in REQUIRED");
        assert!(
            why.len() > 20 && !why.contains("not written yet"),
            "{n}: reason"
        );
        assert!(!names.contains(*n), "remove {n} from EXCEPTIONS");
    }
}

// Given a copy of the folder text without one function, when the check runs, then it fails and
// names the function.
#[test]
fn copy_without_a_function_fails_and_names_it() {
    if !in_repo() {
        return;
    }
    let text = folder_text().replace("\"rm_special_bessel_j0\"", "\"removed\"");
    let gone = missing(&header(), &cobol_names(&text));
    assert_eq!(gone, vec!["bessel_j0".to_string()]);
}

// Given the C library and the reference files, when the COBOL program runs, then every row
// passes and the program ends with `specialx: ok`.
#[test]
fn cobol_special_extra_replays_the_reference_files() {
    if !in_repo() {
        return;
    }
    if !Command::new("cobc")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
    {
        eprintln!("cobc not found: skipped");
        return;
    }
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("cobol_special_extra");
    fs::create_dir_all(&dir).expect("scratch");
    let target = dir.join("capi-target");
    let build = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "--release",
            "-p",
            "ricemath-special-capi",
        ])
        .arg("--manifest-path")
        .arg(root().join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", &target)
        .output()
        .expect("cargo build");
    assert!(build.status.success(), "cargo build capi failed");
    let exe = dir.join("special_extra");
    let cc = Command::new("cobc")
        .args(["-x", "-fstatic-call", "-I"])
        .arg(root().join("cobol/copy"))
        .arg("-o")
        .arg(&exe)
        .arg(root().join("cobol/tests/special_extra.cob"))
        .arg(target.join("release/libricemath_special_capi.a"))
        .args(["-lpthread", "-ldl", "-lm"])
        .output()
        .expect("cobc");
    assert!(
        cc.status.success(),
        "{}",
        String::from_utf8_lossy(&cc.stderr)
    );
    let run = Command::new(&exe)
        .arg(root().join("tests/data/airy/airy.tsv"))
        .arg(root().join("tests/data/bessel/bessel.tsv"))
        .arg(root().join("tests/data/stable.dat"))
        .output()
        .expect("run");
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success() && text.contains("specialx: ok"),
        "{text}"
    );
}
