//! Given each workflow, when it is read, then each `$LIB_` name is defined, each job that calls
//! `cpanm` installs it first, and each job that runs Java has the setup-java step.
//! The folder `.github/workflows` is absent from the unpacked crate file: then the tests pass.
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

fn workflows() -> Option<Vec<(String, String)>> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        let _ = std::io::Write::write_all(
            &mut std::io::stderr(),
            b"SKIP: .github/workflows is not in this tree\n",
        );
        return None;
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir).expect("workflow folder is readable") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
            out.push((
                name,
                fs::read_to_string(&path).expect("workflow is readable"),
            ));
        }
    }
    Some(out)
}

/// Names `LIB_X` used after a `$`, `${` or in `env.`, and names defined as `LIB_X:`.
fn lib_names(text: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut used, mut defined) = (BTreeSet::new(), BTreeSet::new());
    for line in text.lines() {
        let mut rest = line;
        while let Some(i) = rest.find("LIB_") {
            let before = &rest[..i];
            let tail = &rest[i..];
            let len = tail
                .bytes()
                .take_while(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_')
                .count();
            let name = tail[..len].to_string();
            if tail[len..].starts_with(':') && line.trim_start().starts_with(&name) {
                defined.insert(name);
            } else if before.ends_with('$') || before.ends_with("${") || before.ends_with("env.") {
                used.insert(name);
            }
            rest = &tail[len..];
        }
    }
    (used, defined)
}

/// The jobs of a workflow as (name, text): a job starts at a line with two spaces and a name.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_head =
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':');
        if is_head {
            out.push((line.trim().to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn calls(text: &str, program: &str) -> Option<usize> {
    text.lines().position(|l| {
        !l.trim_start().starts_with('#')
            && !l.contains("name:")
            && l.split_whitespace().any(|w| w == program)
    })
}

#[test]
fn every_lib_name_that_is_used_is_defined() {
    let Some(all) = workflows() else { return };
    let mut bad = Vec::new();
    for (file, text) in &all {
        let (used, defined) = lib_names(text);
        for name in used.difference(&defined) {
            bad.push(format!("{file}: {name} is used and not defined"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn lib_check_names_an_undefined_name() {
    let (used, defined) = lib_names("env:\n  LIB_A: 1\nrun: echo \"$LIB_A $LIB_B\"\n");
    let missing: Vec<_> = used.difference(&defined).cloned().collect();
    assert_eq!(missing, vec!["LIB_B".to_string()]);
}

#[test]
fn cpanm_is_installed_with_perl5lib_before_its_first_call() {
    let Some(all) = workflows() else { return };
    let mut bad = Vec::new();
    for (file, text) in &all {
        for (job, body) in jobs(text) {
            let Some(call) = calls(&body, "cpanm") else {
                continue;
            };
            let install = body
                .lines()
                .position(|l| l.contains("apt-get install") && l.contains("cpanminus"));
            let lines: Vec<&str> = body.lines().collect();
            match install {
                Some(i) if i < call => {
                    let setup = lines[i..call].join("\n");
                    if !setup.contains("PERL5LIB=$HOME/perl5/lib/perl5")
                        || !setup.contains("GITHUB_ENV")
                    {
                        bad.push(format!("{file} {job}: PERL5LIB is not in GITHUB_ENV"));
                    }
                }
                _ => bad.push(format!(
                    "{file} {job}: cpanm is not installed before its call"
                )),
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn pytest_is_installed_before_its_first_call() {
    let Some(all) = workflows() else { return };
    let mut bad = Vec::new();
    for (file, text) in &all {
        for (job, body) in jobs(text) {
            let lines: Vec<&str> = body.lines().collect();
            let Some(call) = lines
                .iter()
                .position(|l| l.contains("-m pytest") || l.trim_start().starts_with("pytest "))
            else {
                continue;
            };
            if !lines[..call]
                .iter()
                .any(|l| l.contains("pip install") && l.contains("pytest"))
            {
                bad.push(format!(
                    "{file} {job}: pytest is not installed before its call"
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn java_jobs_have_the_setup_java_step() {
    let Some(all) = workflows() else { return };
    let mut bad = Vec::new();
    for (file, text) in &all {
        for (job, body) in jobs(text) {
            let uses_java = ["javac", "java", "mvn"]
                .iter()
                .any(|p| calls(&body, p).is_some());
            if uses_java && !body.contains("actions/setup-java@") {
                bad.push(format!("{file} {job}: no setup-java step"));
            }
        }
        assert!(
            !text.contains("JAVA_HOME_25"),
            "{file}: names a machine Java"
        );
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
