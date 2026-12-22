//! Given public Rust functions, enforce their rustdoc section contract through the gate tool.

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn check(source: &str) -> Option<Output> {
    let mut child = match Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy, sys; m = runpy.run_path('tools/lint/check_fn_docs.py'); \
             errors = m['check_source'](sys.stdin.read(), 'src/probe.rs'); \
             print('\\n'.join(errors)); sys.exit(bool(errors))",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return None;
        }
    };
    child
        .stdin
        .take()
        .expect("piped input")
        .write_all(source.as_bytes())
        .expect("write Rust source");
    Some(child.wait_with_output().expect("wait for docs check"))
}

#[test]
fn given_missing_sections_when_checked_then_each_is_reported_with_location() {
    let Some(output) = check("pub fn bare() -> Result<(), Error> { Ok(()) }") else {
        return;
    };
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "src/probe.rs:1",
        "bare",
        "# Usage",
        "# Examples",
        "# See also",
        "# Errors",
    ] {
        assert!(diagnostic.contains(expected), "{output:?}");
    }
}

#[test]
fn given_complete_docs_when_checked_then_only_result_needs_errors() {
    let docs = "/// # Usage\n/// # Examples\n/// # See also\n";
    let Some(output) = check(&format!("{docs}pub fn scalar() -> f64 {{ 0.0 }}")) else {
        return;
    };
    assert!(output.status.success());
    let result = format!("{docs}pub fn fallible<T>()\n -> core::result::Result<T, Error> {{}}");
    let Some(output) = check(&result) else {
        return;
    };
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("missing # Errors"));
    let Some(output) = check(&format!("/// # Errors\n{result}")) else {
        return;
    };
    assert!(output.status.success());
}

#[test]
fn given_one_missing_section_when_checked_then_other_sections_do_not_hide_it() {
    let sections = ["Usage", "Examples", "See also", "Errors"];
    for missing in sections {
        let docs: String = sections
            .iter()
            .filter(|&&s| s != missing)
            .flat_map(|s| ["/// # ", *s, "\n"])
            .collect();
        let Some(output) = check(&format!("{docs}pub fn probe() -> Result<(), Error> {{}}")) else {
            return;
        };
        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&output.stdout).contains(&format!("missing # {missing}")));
    }
}

#[test]
fn given_attributes_and_multiline_signatures_when_checked_then_docs_stay_attached() {
    let Some(output) = check(
        "/// # Usage\n/// # Examples\n/// # See also\n/// # Errors\n\
        #[inline]\n#[must_use = \"result\"]\npub\nfn probe<T>(x: T)\n -> Result<T, Error> { Ok(x) }",
    ) else {
        return;
    };
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_comments_strings_and_private_helpers_when_checked_then_no_false_functions() {
    let Some(output) = check(
        r####"
// pub fn comment() {}
/* outer /* pub fn nested() {} */ pub fn block() {} */
const S: &str = "pub fn string() {}";
const R: &str = r###"pub fn raw() {}"###;
fn private() {}
pub(crate) fn internal() {}
pub(super) fn sibling() {}
"####,
    ) else {
        return;
    };
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_headings_in_examples_or_previous_items_when_checked_then_docs_do_not_leak() {
    let Some(output) = check(
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\n\
        pub fn first() {}\n\
        /// # Usage\n/// # Examples\n/// # See also\nfn private() {}\npub fn second() {}",
    ) else {
        return;
    };
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8_lossy(&output.stdout);
    assert!(diagnostic.contains("first: missing # Usage, # Examples, # See also"));
    assert!(diagnostic.contains("second: missing # Usage, # Examples, # See also"));
}

#[test]
fn given_crate_when_gate_checks_docs_then_sections_and_links_are_enforced() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = match Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(root)
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(output.status.success(), "{output:?}");
    let gate = std::fs::read_to_string(root.join("tools/gate.sh")).expect("read gate");
    assert!(gate.contains("python3 -I tools/lint/check_fn_docs.py"));
    assert!(gate.contains("RUSTDOCFLAGS=\"-D warnings\" cargo doc"));
}
