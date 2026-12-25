//! Checks the package descriptions and keywords of Cargo.toml, python/pyproject.toml and wasm/js/package.json.
//! Each group a description names must appear in the documentation or source of that package.

const CARGO: &str = include_str!("../Cargo.toml");
const PYPROJECT: &str = include_str!("../python/pyproject.toml");
const PACKAGE_JSON: &str = include_str!("../wasm/js/package.json");
const FUNCTIONS: &str = include_str!("../docs/pages/functions.md");
const PY_STUBS: &str = include_str!("../python/pyrmathspecial/__init__.pyi");
const JS_WRAPPER: &str = include_str!("../wasm/js/special.js");

/// Returns the text between the first `key` and the next `"`, for a TOML or JSON string value.
fn value_after(text: &str, key: &str) -> String {
    let start = text.find(key).expect("key present") + key.len();
    let rest = &text[start..];
    let end = rest.find('"').expect("closing quote");
    rest[..end].to_string()
}

/// Returns the quoted words of the list that starts at `key`.
fn list_after(text: &str, key: &str) -> Vec<String> {
    let start = text.find(key).expect("key present") + key.len();
    let rest = &text[start..];
    let end = rest.find(']').expect("closing bracket");
    rest[..end]
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

fn cargo_description() -> String {
    value_after(CARGO, "description = \"")
}

fn python_description() -> String {
    value_after(PYPROJECT, "description = \"")
}

fn js_description() -> String {
    value_after(PACKAGE_JSON, "\"description\": \"")
}

// Given the Cargo.toml, when its description is measured, then it has at most 250 characters.
#[test]
fn cargo_description_has_at_most_250_characters() {
    assert!(cargo_description().chars().count() <= 250);
}

// Given the Python and JavaScript package files, when their descriptions are measured, then each has at most 200 characters.
#[test]
fn python_and_js_descriptions_have_at_most_200_characters() {
    assert!(python_description().chars().count() <= 200);
    assert!(js_description().chars().count() <= 200);
}

// Given the Cargo.toml, when its keywords are counted, then there are at most 5, and the old no-std keyword is gone.
#[test]
fn cargo_has_at_most_five_keywords_without_no_std() {
    let keywords = list_after(CARGO, "keywords = [");
    assert!(keywords.len() <= 5, "{keywords:?}");
    assert!(!keywords.iter().any(|k| k == "no-std"));
}

// Given the three descriptions, when they are read, then none claims no_std or no allocation, which only the no-default-features build has.
#[test]
fn no_description_claims_no_std_or_allocation() {
    for text in [cargo_description(), python_description(), js_description()] {
        let lower = text.to_lowercase();
        assert!(
            !lower.contains("no_std") && !lower.contains("no-std"),
            "{text}"
        );
        assert!(!lower.contains("allocat"), "{text}");
    }
}

// Given each description and its source, when each named group is looked up, then the package has that group.
#[test]
fn each_named_group_is_in_its_package() {
    // Pairs of (phrase in the description, token in the package source).
    let cargo_groups = [
        ("gamma", "gamma_p"),
        ("beta", "beta_inc"),
        ("error", "erf"),
        ("dawson", "dawson"),
        ("incomplete gamma and beta", "gamma_p"),
        ("bessel", "bessel"),
        ("airy", "airy"),
        ("hypergeometric", "hyp1f1"),
        ("lambert w", "lambert"),
        ("faddeeva", "faddeeva"),
        ("polylogarithm", "polylog"),
        ("fresnel", "fresnel"),
        ("exponential integral", "expint"),
        ("zeta", "zeta"),
        ("distribution", "binomial"),
    ];
    for (phrase, token) in cargo_groups {
        assert!(
            cargo_description().to_lowercase().contains(phrase),
            "{phrase}"
        );
        assert!(FUNCTIONS.to_lowercase().contains(token), "{token}");
    }
    let py_groups = [
        ("gamma", "gamma_p"),
        ("beta", "beta_inc"),
        ("error", "erf"),
        ("dawson", "dawson"),
        ("incomplete gamma and beta", "gamma_p"),
        ("fresnel", "fresnel"),
        ("exponential integral", "expint"),
        ("zeta", "zeta"),
        ("binomial", "binomial"),
        ("f distribution", "f_cdf"),
    ];
    for (phrase, token) in py_groups {
        assert!(
            python_description().to_lowercase().contains(phrase),
            "{phrase}"
        );
        assert!(PY_STUBS.to_lowercase().contains(token), "{token}");
    }
    let js_groups = [
        ("gamma", "gamma_p"),
        ("beta", "beta_inc"),
        ("error", "erf"),
        ("dawson", "dawson"),
        ("incomplete gamma and beta", "gamma_p"),
        ("struve", "struve"),
        ("dilogarithm", "dilog"),
        ("zeta", "zeta"),
        ("exponential integral", "expint"),
        ("binomial", "binomial"),
        ("f distribution", "f_cdf"),
    ];
    for (phrase, token) in js_groups {
        assert!(js_description().to_lowercase().contains(phrase), "{phrase}");
        assert!(JS_WRAPPER.to_lowercase().contains(token), "{token}");
    }
}

// Given the JavaScript package, when its keywords are read, then the no-std keyword is gone.
#[test]
fn js_keywords_drop_no_std() {
    let keywords = list_after(PACKAGE_JSON, "\"keywords\": [");
    assert!(!keywords.iter().any(|k| k == "no-std"));
}
