//! Checks that README.md is a crate page for Rust users, without text about the repository work.

const README: &str = include_str!("../README.md");

fn heading_line(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

// Given the README, when its first line is read, then it is the crate name only.
#[test]
fn first_line_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-special"));
}

// Given the README, when the paragraph after the title is read, then it describes the calculations.
#[test]
fn introduction_comes_before_install() {
    let intro: Vec<_> = README
        .lines()
        .skip(1)
        .skip_while(|line| line.is_empty())
        .take_while(|line| !line.is_empty())
        .collect();
    assert!((2..=5).contains(&intro.len()), "introduction sentences");
    assert!(intro[0].contains("calculates"));
    assert!(intro.iter().all(|line| !line.starts_with('#')));
}

// Given the README, when the headings are scanned, then Install, Example and Citations are in order.
#[test]
fn required_headings_are_in_order() {
    let install = heading_line("## Install").expect("## Install");
    let example = heading_line("## Example").expect("## Example");
    let citations = heading_line("## Citations and licence").expect("## Citations and licence");
    assert!(install < example && example < citations);
    assert!(README.contains("cargo add ricemath-special"));
    assert!(README.contains("ricemath-special = \"0.1\""));
    let add = README
        .find("cargo add ricemath-special")
        .unwrap_or(usize::MAX);
    assert!(add < README.find("## Example").unwrap_or(0));
    if let Some(other) = heading_line("## Other languages") {
        assert!(example < other);
    }
}

// Given the README, when searched, then no repository-work or publish-state text remains.
#[test]
fn no_repository_work_text() {
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

// Given the README, when Other languages is read, then each language has a header, a status and a link.
#[test]
fn each_language_has_header_status_and_link() {
    let other = README
        .split_once("## Other languages\n")
        .map(|(_, rest)| rest)
        .expect("## Other languages");
    let (section, _) = other.split_once("\n## ").expect("next section");
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let headers: Vec<_> = section
        .lines()
        .filter(|line| line.starts_with("### "))
        .collect();
    let expected: Vec<_> = languages.iter().map(|(header, _)| *header).collect();
    assert_eq!(headers, expected);
    for (index, (header, document)) in languages.iter().enumerate() {
        let start = section.find(&format!("{header}\n")).expect("header");
        let body = &section[start + header.len()..];
        let end = languages
            .get(index + 1)
            .and_then(|(next, _)| body.find(&format!("{next}\n")))
            .unwrap_or(body.len());
        let body = &body[..end];
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{header}: status"
        );
        assert!(body.contains(&format!("]({document})")), "{header}: link");
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(document);
        assert!(path.is_file(), "{document} exists");
    }
}
