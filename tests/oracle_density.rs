//! The `--density` option of `tools/oracle/gen_fixtures.py`.
//!
//! The gate needs no mpmath, numpy or scipy (AGENTS.md, fixture rule), so the check of a dense run is
//! ignored by default. After `gen_fixtures.py --date YYYY-MM-DD --density 10 --out DIR`, run it with
//! `SPECIAL_DENSE_DIR=DIR cargo test --test oracle_density -- --ignored` (DIR as an absolute path).

use std::path::Path;

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn data_rows(text: &str) -> usize {
    // the first line that is not a comment names the columns
    text.lines().filter(|l| !l.starts_with('#')).count() - 1
}

#[test]
fn readme_describes_density_and_out() {
    let readme = read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/oracle/README.md"));
    assert!(readme.contains("`--density K`"));
    assert!(readme.contains("`--out DIR`"));
}

#[test]
#[ignore = "needs a dense run of the generator in SPECIAL_DENSE_DIR"]
fn dense_files_have_the_rows_and_the_density_line() {
    let dir = std::env::var("SPECIAL_DENSE_DIR").expect("SPECIAL_DENSE_DIR is not set");
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    for name in ["values.tsv", "values_f32.tsv"] {
        let base = read(&fixtures.join(name));
        let dense = read(&Path::new(&dir).join(name));
        assert!(
            dense.lines().any(|l| l.starts_with("# density: 10 ")),
            "{name}: no density line"
        );
        assert!(
            data_rows(&dense) >= 5 * data_rows(&base),
            "{name}: {} rows, {} in tests/fixtures/",
            data_rows(&dense),
            data_rows(&base)
        );
    }
}
