//! Release checks for the optional C uncertainty header: the archive layout, the page order,
//! the note example and the plain header. Each test runs in well under a minute.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "../../tests/tool_present/mod.rs"]
mod tool_present;

type TestResult = Result<(), Box<dyn core::error::Error>>;

const WORKFLOW: &str = include_str!("../../.github/workflows/c-release.yml");
const PAGE: &str = include_str!("../../docs/c-api.md");

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn library() -> Result<PathBuf, Box<dyn core::error::Error>> {
    let target = root().join("target");
    for profile in ["release", "debug"] {
        let lib = target.join(profile).join("libricemath_special_capi.a");
        if lib.exists() {
            return Ok(lib);
        }
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-special-capi",
        ])
        .status()?;
    assert!(status.success(), "build of the static library");
    Ok(target.join("debug").join("libricemath_special_capi.a"))
}

/// Stage `include/` and `lib/` like the workflow, pack, extract; return the extracted package.
fn extracted_archive(name: &str) -> Result<PathBuf, Box<dyn core::error::Error>> {
    let dir = std::env::temp_dir().join(format!("ricemath-release-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let stage = dir.join("stage/package");
    fs::create_dir_all(stage.join("include"))?;
    fs::create_dir_all(stage.join("lib"))?;
    for header in [
        "ricemath_special.h",
        "ricemath_special_uncertain.h",
        "ricemath_special_bessel.h",
    ] {
        fs::copy(
            root().join("capi/include").join(header),
            stage.join("include").join(header),
        )?;
    }
    fs::copy(library()?, stage.join("lib/libricemath_special_capi.a"))?;
    let archive = dir.join("package.tar.gz");
    let status = Command::new("tar")
        .arg("-czf")
        .arg(&archive)
        .arg("-C")
        .arg(dir.join("stage"))
        .arg("package")
        .status()?;
    assert!(status.success(), "tar pack");
    let out = dir.join("out");
    fs::create_dir_all(&out)?;
    let status = Command::new("tar")
        .arg("-xzf")
        .arg(&archive)
        .arg("-C")
        .arg(&out)
        .status()?;
    assert!(status.success(), "tar extract");
    Ok(out.join("package"))
}

fn compile(
    compiler: &str,
    std: &str,
    package: &Path,
    source: &Path,
    exe: &Path,
) -> Result<bool, Box<dyn core::error::Error>> {
    Ok(Command::new(compiler)
        .arg(std)
        .args(["-Wall", "-Wextra", "-Werror", "-I"])
        .arg(package.join("include"))
        .arg(source)
        .arg(package.join("lib/libricemath_special_capi.a"))
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(exe)
        .status()?
        .success())
}

// Given a locally built archive, when it is extracted and consumers are built, then both headers
// are present, a plain-only consumer builds without the measured types and a measured consumer links.
#[test]
#[cfg(unix)]
fn archive_holds_both_headers_and_both_consumers_build() -> TestResult {
    if !(tool_present::tool_present("tar", "--version")
        && tool_present::tool_present("cc", "--version")
        && tool_present::tool_present("c++", "--version"))
    {
        return Ok(());
    }
    let package = extracted_archive("consumers")?;
    for header in [
        "ricemath_special.h",
        "ricemath_special_uncertain.h",
        "ricemath_special_bessel.h",
    ] {
        assert!(package.join("include").join(header).is_file(), "{header}");
    }
    let plain_header = fs::read_to_string(package.join("include/ricemath_special.h"))?;
    assert!(!plain_header.contains("rm_measured"));
    let dir = package.join("..");
    let plain_c = dir.join("plain.c");
    fs::write(
        &plain_c,
        "#include <stddef.h>\n#include \"ricemath_special.h\"\nint main(void){double v;return rm_special_gamma(4.5,&v,NULL)==0?0:1;}\n",
    )?;
    let plain_bad = dir.join("plain_bad.c");
    fs::write(
        &plain_bad,
        "#include \"ricemath_special.h\"\nint main(void){rm_measured m={1.0,0.1};(void)m;return 0;}\n",
    )?;
    let cpp = dir.join("both.cpp");
    fs::write(
        &cpp,
        "#include \"ricemath_special.h\"\n#include \"ricemath_special_uncertain.h\"\n#include \"ricemath_special_uncertain.h\"\nint main(){rm_measured x={4.5,0.1};rm_measured_out r;return rm_special_gamma_u(x,&r,nullptr)==0&&r.std_dev>0?0:1;}\n",
    )?;
    let example = root().join("capi/examples/uncertain_note.c");
    assert!(compile(
        "cc",
        "-std=c99",
        &package,
        &plain_c,
        &dir.join("p99")
    )?);
    assert!(Command::new(dir.join("p99")).status()?.success());
    assert!(!compile(
        "cc",
        "-std=c99",
        &package,
        &plain_bad,
        &dir.join("bad")
    )?);
    assert!(compile(
        "cc",
        "-std=c99",
        &package,
        &example,
        &dir.join("u99")
    )?);
    assert!(compile(
        "c++",
        "-std=c++11",
        &package,
        &cpp,
        &dir.join("ucpp")
    )?);
    assert!(Command::new(dir.join("ucpp")).status()?.success());
    assert!(compile(
        "c++",
        "-std=c++11",
        &package,
        &plain_c,
        &dir.join("pcpp")
    )?);
    let _ = fs::remove_dir_all(dir);
    Ok(())
}

// Given the example, when it runs with normal, warning and unavailable results, then it reads note
// after status 0, explains the notes through rm_special_note_text and hides unavailable values.
#[test]
#[cfg(unix)]
fn note_example_handles_normal_warning_and_unavailable_results() -> TestResult {
    if !(tool_present::tool_present("tar", "--version")
        && tool_present::tool_present("cc", "--version"))
    {
        return Ok(());
    }
    let package = extracted_archive("note")?;
    let dir = package.join("..");
    let example = root().join("capi/examples/uncertain_note.c");
    let exe = dir.join("note");
    assert!(compile("cc", "-std=c99", &package, &example, &exe)?);
    let out = Command::new(&exe).output()?;
    let text = String::from_utf8(out.stdout)?;
    assert!(out.status.success(), "{text}");
    assert!(text.contains("gamma_u(4.5 +- 0.1) = "), "{text}");
    assert!(text.contains("[near_limit"), "{text}");
    let line = text
        .lines()
        .find(|l| l.starts_with("unavailable output"))
        .ok_or("no unavailable line")?;
    assert!(
        line.contains("no value") && line.contains("unavailable"),
        "{line}"
    );
    assert!(!line.contains("+-"), "{line}");
    assert!(text.trim_end().ends_with("uncertain_note ok"), "{text}");
    let _ = fs::remove_dir_all(dir);
    Ok(())
}

// Given the page, when its headings are read, then the plain guide comes first and the section
// Numbers with an uncertainty follows, ending with the lower-level form.
#[test]
fn page_keeps_plain_guide_first_and_uncertainty_section_later() {
    let at = |needle: &str| {
        PAGE.find(needle)
            .unwrap_or_else(|| panic!("missing {needle}"))
    };
    assert!(!PAGE[..at("## Errors")].contains("ricemath_special_uncertain"));
    let errors = at("\n## Errors");
    let accuracy = at("\n## Accuracy");
    let section = at("\n## Numbers with an uncertainty");
    let help = at("\n## Help");
    assert!(errors < accuracy && accuracy < section && section < help);
    let body = &PAGE[section..help];
    let side = body.find("### Plain call and measured call side by side");
    let notes = body.find("### Errors and notes");
    let low = body.find("### Lower-level form: propagation");
    assert!(side < notes && notes < low && side.is_some());
    assert!(body.contains("rm_special_note_text"));
    assert!(body.contains("near_limit") && body.contains("unavailable"));
    assert!(body.contains("rm_special_gamma(4.5") && body.contains("rm_special_gamma_u(x"));
}

// Given the workflow, when it is read, then it copies both headers and checks both in the listing.
#[test]
fn workflow_packs_and_lists_both_headers() {
    assert!(WORKFLOW.contains("cp capi/include/\"$LIB_HEADER\" \"$package/include/\""));
    assert!(WORKFLOW.contains("cp capi/include/\"$LIB_HEADER_UNCERTAIN\" \"$package/include/\""));
    assert!(WORKFLOW.contains("grep -q \"include/$LIB_HEADER_UNCERTAIN\" listing.txt"));
    assert!(WORKFLOW.contains("LIB_HEADER_UNCERTAIN: ricemath_special_uncertain.h"));
}

// Given the release archive, when C and C++ consumers include the Bessel header,
// then the exported function links and prints the documented result.
#[test]
#[cfg(unix)]
fn bessel_header_and_example_work_from_extracted_archive() -> TestResult {
    assert!(WORKFLOW.contains("LIB_HEADER_BESSEL: ricemath_special_bessel.h"));
    assert!(WORKFLOW.contains("cp capi/include/\"$LIB_HEADER_BESSEL\""));
    assert!(WORKFLOW.contains("grep -q \"include/$LIB_HEADER_BESSEL\""));
    let package = extracted_archive("bessel")?;
    assert!(package.join("include/ricemath_special_bessel.h").is_file());
    let source = root().join("capi/examples/bessel.c");
    for (compiler, standard, name) in [
        ("cc", "-std=c99", "bessel-c"),
        ("c++", "-std=c++11", "bessel-cpp"),
    ] {
        let exe = package.join(name);
        assert!(compile(compiler, standard, &package, &source, &exe)?);
        let result = Command::new(&exe).output()?;
        assert!(result.status.success());
        assert_eq!(String::from_utf8(result.stdout)?, "J0(0) = 1\n");
    }
    Ok(())
}
