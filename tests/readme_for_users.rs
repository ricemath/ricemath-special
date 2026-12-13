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
    let languages = heading_line("## Install").expect("Install");
    let prefix = README
        .lines()
        .take(languages)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(prefix.contains("**Languages:**"));
    assert!(prefix.contains("This library calculates special functions."));
    assert!(prefix.find("**Languages:**") < prefix.find("This library calculates"));
}

// Given the README, when scanned, then the user sections appear in the required order.
#[test]
fn required_headings_are_in_order() {
    let headings: Vec<_> = README
        .lines()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(
        headings,
        [
            "## Install",
            "## Quick start",
            "## Functions",
            "## Errors",
            "## Number types",
            "## Accuracy",
            "## Sources",
            "## Release notes",
            "## Help"
        ]
    );
    assert!(README.contains("cargo add ricemath-special"));
    assert!(README.contains("ricemath-special = \"0.1\""));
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

// Given the README, when its end is read, then release dates and the exact page footer exist.
#[test]
fn releases_and_footer_are_present() {
    for text in [
        "0.1.1 (2026-12-08)",
        "0.1.0 (2026-12-08)",
        "justanyone.com",
        "Copyright (c) 2026 Kevin J. Rice",
        "MIT licence",
        "Apache Licence 2.0",
    ] {
        assert!(README.contains(text), "missing {text}");
    }
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}
