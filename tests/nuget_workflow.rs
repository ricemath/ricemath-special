//! Given nuget.yml, when it is read, then only a `v*` tag publishes, each action has a full
//! commit id, and no `uses:` line names a workflow of another repository.
use std::fs;

fn workflow() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/.github/workflows/nuget.yml");
    fs::read_to_string(path).expect("nuget.yml is readable")
}

#[test]
fn only_a_v_tag_publishes() {
    let text = workflow();
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("environment: nuget"));
    assert!(text.contains("github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')"));
}

#[test]
fn every_action_is_pinned_to_a_full_commit_id() {
    let text = workflow();
    let mut count = 0;
    for line in text
        .lines()
        .filter(|l| l.trim_start().starts_with("- uses:"))
    {
        let spec = line.trim_start().trim_start_matches("- uses:").trim();
        let spec = spec.split_whitespace().next().unwrap();
        let (name, rev) = spec.split_once('@').expect("uses has a revision");
        assert!(!name.starts_with("ricemath/"), "{line}");
        assert!(!name.contains(".github/workflows"), "{line}");
        assert!(
            rev.len() == 40 && rev.bytes().all(|b| b.is_ascii_hexdigit()),
            "{line}"
        );
        count += 1;
    }
    assert!(count > 0);
}
