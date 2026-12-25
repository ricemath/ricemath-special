//! Offline contract checks for C archives and the tag-only release boundary.
const WORKFLOW: &str = include_str!("../../.github/workflows/c-release.yml");

const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn require(text: &str, fragments: &[&str]) {
    for fragment in fragments {
        assert!(text.contains(fragment), "missing {fragment}");
    }
}

fn pinned_actions(text: &str) -> bool {
    let pins: Vec<_> = text
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("- uses:")
                .or_else(|| line.trim().strip_prefix("uses:"))
        })
        .collect();
    !pins.is_empty()
        && pins.iter().all(|action| {
            action
                .split_whitespace()
                .next()
                .and_then(|value| value.split_once('@'))
                .is_some_and(|(_, pin)| {
                    pin.len() == 40 && pin.bytes().all(|b| b.is_ascii_hexdigit())
                })
        })
}

fn tag_only_release(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let header = release.split("    steps:\n").next().unwrap_or("");
    let condition_matches = header
        .lines()
        .filter(|line| line.trim_start().starts_with("if:"))
        .eq([RELEASE_IF]);
    condition_matches
        && header.contains("    needs: build\n")
        && header.contains("    permissions:\n      contents: write\n")
        && !build.contains("gh release")
        && !build.contains("contents: write")
        && !release
            .lines()
            .any(|line| line.starts_with("  ") && !line.starts_with("    "))
}

#[test]
fn given_workflow_when_checked_then_builds_five_targets_and_releases_only_tag_pushes() {
    let text = WORKFLOW;
    assert!(pinned_actions(text));
    assert!(tag_only_release(text));
    for target in TARGETS {
        require(text, &[&format!("target: {target}\n")]);
    }
    require(
        text,
        &[
            "on:\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:\n",
            "permissions:\n  contents: read\n",
            "fail-fast: false",
            "> SHA256SUMS.txt",
            "sha256sum -c SHA256SUMS.txt",
        ],
    );
}

#[test]
fn given_unsafe_mutations_when_checked_then_manual_release_and_unpinned_actions_fail() {
    let text = WORKFLOW;
    assert!(tag_only_release(text) && pinned_actions(text));
    for condition in [
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "",
    ] {
        assert!(!tag_only_release(&text.replace(RELEASE_IF, condition)));
    }
    for pin in ["v7", ""] {
        assert!(!pinned_actions(
            &text.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", pin)
        ));
    }
}

#[test]
fn given_c_page_when_read_then_explains_archives_targets_and_checksum_verification() {
    let page = include_str!("../../docs/c-api.md");
    require(page, &TARGETS);
    require(
        page,
        &[
            "## Prebuilt archives",
            "https://github.com/ricemath/ricemath-special/releases",
            "ricemath-special-capi-<version>-<target>",
            "sha256sum -c SHA256SUMS.txt",
        ],
    );
}

#[test]
fn given_workflow_when_checked_then_ten_entries_levels_nofma_replay_and_count() {
    let text = WORKFLOW;
    let matrix = text
        .split("        include:\n")
        .nth(1)
        .and_then(|rest| rest.split("    runs-on:").next())
        .expect("matrix");
    assert_eq!(matrix.matches("          - target:").count(), 10);
    assert_eq!(matrix.matches("level: baseline\n").count(), 6);
    assert_eq!(matrix.matches("level: x86-64-v3\n").count(), 2);
    assert_eq!(matrix.matches("level: x86-64-v4\n").count(), 2);
    require(
        text,
        &[
            "target: aarch64-pc-windows-msvc\n            os: windows-11-arm\n            shared: dll\n            static: lib\n",
            "-C target-cpu={0} -C target-feature=-fma",
            "-arch=$arch -host_arch=$arch",
            "Microsoft.VisualStudio.Component.VC.Tools.ARM64",
            "RICEMATH_SPECIAL_LIB=",
            "RICEMATH_SPECIAL_RESULTS=",
            "python/tests/test_replay.py",
            "built and not run",
            "-eq 10",
        ],
    );
    assert!(!text.contains("-eq 5"));
    assert!(!text.contains("target-cpu=native"));
    assert!(!text.contains("-arch=x64 "));
}

#[test]
fn given_c_page_when_read_then_archive_table_lists_normal_archive_first() {
    let page = include_str!("../../docs/c-api.md");
    let normal = page
        .find("| Normal (recommended) | `x86_64-unknown-linux-gnu` |")
        .expect("normal row");
    let v3 = page.find("x86-64-v3").expect("v3");
    assert!(normal < v3);
    require(
        page,
        &[
            "aarch64-pc-windows-msvc",
            "x86-64-v4",
            "ld-linux-x86-64.so.2 --help",
        ],
    );
}
