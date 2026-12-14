//! Offline contract checks for the C archive workflow and its release boundary.

use std::{fs, path::Path};

type TestResult = Result<(), Box<dyn core::error::Error>>;
const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn workflow() -> Result<String, std::io::Error> {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/c-release.yml"),
    )
}

fn pinned_actions(text: &str) -> bool {
    let actions: Vec<_> = text
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("- uses:")
                .or_else(|| line.trim().strip_prefix("uses:"))
        })
        .collect();
    !actions.is_empty()
        && actions.iter().all(|action| {
            action
                .split_whitespace()
                .next()
                .and_then(|value| value.split_once('@'))
                .is_some_and(|(_, pin)| {
                    pin.len() == 40 && pin.bytes().all(|b| b.is_ascii_hexdigit())
                })
        })
}

// Accept only the reviewed job boundary; a manual dispatch must never authorize uploads.
fn tag_only_release(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let header = release.split("    steps:\n").next().unwrap_or("");
    let conditions: Vec<_> = header
        .lines()
        .filter(|line| line.trim_start().starts_with("if:"))
        .collect();
    conditions == [RELEASE_IF]
        && header.contains("    needs: build\n")
        && header.contains("    permissions:\n      contents: write\n")
        && !build.contains("gh release")
        && !build.contains("contents: write")
        && !release
            .lines()
            .any(|line| line.starts_with("  ") && !line.starts_with("    "))
}

#[test]
fn given_workflow_when_checked_then_builds_five_targets_and_releases_only_tag_pushes() -> TestResult
{
    let text = workflow()?;
    assert!(text.contains("on:\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:\n"));
    assert!(text.contains("permissions:\n  contents: read\n"));
    assert!(pinned_actions(&text));
    assert!(tag_only_release(&text));
    assert!(text.contains("fail-fast: false"));
    for target in TARGETS {
        assert!(
            text.contains(&format!("target: {target}\n")),
            "missing {target}"
        );
    }
    for required in [
        "cargo build --locked --release --target",
        "-p ricemath-special-capi",
        "libricemath_special_capi.so",
        "libricemath_special_capi.dylib",
        "libricemath_special_capi.a",
        "ricemath_special_capi.dll",
        "ricemath_special_capi.dll.lib",
        "ricemath_special_capi.lib",
        "include/ricemath_special.h",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "sha256sum",
        "> SHA256SUMS.txt",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}",
        "${GITHUB_REF_NAME#c-}",
        "${tag#v}",
        "capi/Cargo.toml",
        "Cargo.toml",
        "merge-multiple: true",
        "if-no-files-found: error",
    ] {
        assert!(text.contains(required), "missing {required}");
    }
    Ok(())
}

#[test]
fn given_unsafe_mutations_when_checked_then_manual_release_and_unpinned_actions_fail() -> TestResult
{
    let text = workflow()?;
    assert!(tag_only_release(&text));
    for condition in [
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "",
    ] {
        assert!(!tag_only_release(&text.replace(RELEASE_IF, condition)));
    }
    assert!(pinned_actions(&text));
    for pin in [
        "v7",
        "abc123",
        "",
        "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz",
    ] {
        assert!(!pinned_actions(
            &text.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", pin)
        ));
    }
    Ok(())
}

#[test]
fn given_c_page_when_read_then_explains_archives_targets_and_checksum_verification() -> TestResult {
    let page = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/c-api.md"))?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-special/releases",
        "ricemath-special-capi-<version>-<target>",
        ".tar.gz",
        ".zip",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(page.contains(required), "missing {required}");
    }
    for target in TARGETS {
        assert!(page.contains(target), "missing {target}");
    }
    Ok(())
}
