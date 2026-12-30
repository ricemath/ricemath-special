//! The Fortran page has the Languages line, the footer and the page mark of the other language pages.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("page exists")
}

#[test]
fn fortran_page_has_the_frame_of_the_go_page() {
    let go = read("go/README.md");
    let fortran = read("fortran/README.md");
    let languages = go
        .lines()
        .find(|l| l.starts_with("**Languages:**"))
        .expect("go page has a Languages line");
    assert!(
        fortran.lines().any(|l| l == languages),
        "Languages line differs"
    );
    let footer = &go[go.rfind("---\n**[justanyone.com]").expect("go footer")..];
    assert!(
        fortran.trim_end().ends_with(footer.trim_end()),
        "footer differs"
    );
    assert!(fortran.contains("<!-- user-page -->"));
}
