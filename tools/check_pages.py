"""Check the user pages of ricemath-special: python3 -I tools/check_pages.py [--self-test]."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASE = "https://github.com/ricemath/ricemath-special/blob/main/"
_LANGS = [
    ("Rust", BASE + "README.md"), ("Go", BASE + "go/README.md"),
    ("Python", BASE + "python/README.md"),
    ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    ("C", BASE + "docs/c-api.md"), ("R", BASE + "r/README.md"),
    ("Perl", BASE + "docs/perl.md"),
    ("Java", BASE + "java/README.md"), ("Ada", BASE + "docs/ada.md"),
    ("Kotlin", BASE + "kotlin/README.md"),
    ("Fortran", BASE + "fortran/README.md"),
    ("MATLAB and Octave", BASE + "docs/matlab.md"),
    ("C# and .NET", BASE + "csharp/README.md"),
    ("Excel", BASE + "docs/excel.md"), ("PHP", BASE + "php/README.md"),
    ("Swift", BASE + "swift/README.md"),
    ("Visual Basic", BASE + "vb/README.md"),
    ("COBOL", BASE + "cobol/README.md"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    f"Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({BASE}LICENSE-MIT) "
    f"or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = [
    "factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
    "route O", "route X", "not yet published", "names no overlap",
]
REGISTRY_NAMES = ("nuget", "maven central", "npm", "cpan", "pypi", "crates.io")
INSTALL_COMMAND = re.compile(
    r"\b(?:dotnet add package|npm install|cpanm|pip install|cargo add|alr with|pkg install)\b"
    r"|\bcom\.ricemath:[\w.-]+:[\d.]+\b|\bimplementation\s+['\"]",
    re.IGNORECASE,
)
REGISTRY_FALLBACK = "if the registry does not have this version"
REF = "docs/pages/functions.md"
# These pages name every function of functions.md: a section or "Not in this language".
STRICT_PAGES = (
    "python/README.md", "docs/c-api.md", "r/README.md", "java/README.md", "csharp/README.md",
    "docs/matlab.md", "cobol/README.md",
)
SKIP_NOTES = ("functions.md", "under-construction.md")
PREP = "<!-- package: in preparation -->"
NO_FUNCS = ("numbers-with-an-uncertainty.md",)
NAME = r"[A-Za-z_][A-Za-z0-9_]*"
FLAGS = re.MULTILINE


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def root_functions(lib_text: str) -> list[str]:
    """Return the function names that the crate root re-exports."""
    names = []
    for match in re.finditer(r"^pub use [\w:]+::\{?([^;]*?)\}?;", lib_text, FLAGS):
        for raw in match.group(1).split(","):
            item = raw.strip()
            if item and item[0].islower():
                names.append(item)
    return names


def sections(text: str) -> dict[str, str]:
    """Map each normalised ### name to its In plain words paragraph ('' if none)."""
    out = {}
    for part in re.split(r"^### ", text, flags=FLAGS)[1:]:
        head, _, body = part.partition("\n")
        found = re.search(NAME, head)
        if not found:
            continue
        para = re.search(r"\*\*In plain words:\*\*[ \t]*(.+?)(?:\n\s*\n|\Z)", body, re.DOTALL)
        out[norm(found.group(0))] = " ".join(para.group(1).split()) if para else ""
    return out


def check_reference(text: str, funcs: list[str]) -> list[str]:
    """Check that functions.md has a header and a paragraph for each function."""
    errs = []
    secs = sections(text)
    for func in funcs:
        if norm(func) not in secs:
            errs.append(f"{REF}: no ### header for {func}")
        elif not secs[norm(func)]:
            errs.append(f"{REF}: no In plain words paragraph for {func}")
    return errs


def check_frame(name: str, text: str) -> list[str]:
    """Check the Languages line, the footer, the release notes and the banned text."""
    errs = []
    if LANGUAGES not in text:
        errs.append(f"{name}: the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(f"{name}: the footer is missing or changed")
    if Path(name).name not in SKIP_NOTES and "## Release notes" not in text:
        errs.append(f"{name}: no ## Release notes section")
    body = text.split("\n## Technical notes", maxsplit=1)[0].lower()
    errs += [f"{name}: banned text '{b}'" for b in BANNED if b.lower() in body]
    return errs


def check_functions(name: str, text: str, funcs: list[str], ref: dict[str, str]) -> list[str]:
    """Check the function sections of one page against functions.md."""
    errs = []
    names = {norm(f) for f in funcs}
    secs = {k[3:] if k[3:] in names and k.startswith("new") else k: v
            for k, v in sections(text).items()}
    left = set()
    for match in re.finditer(r"^Not in this language:(.*)$", text, FLAGS):
        left |= {norm(n) for n in re.findall(NAME, match.group(1))}
    for func in funcs:
        key = norm(func)
        if key in secs:
            if secs[key] != ref.get(key):
                errs.append(f"{name}: the In plain words paragraph of {func} differs")
        elif func.endswith("_f32") and norm(func[:-4]) in secs:
            continue  # the f32 form is named in the section of its base function
        elif key not in left:
            errs.append(f"{name}: no section for {func} and no 'Not in this language' line")
    return errs


def all_functions(text: str) -> list[str]:
    """Return every ### name of functions.md, in page order."""
    found = []
    for part in re.split(r"^### ", text, flags=FLAGS)[1:]:
        match = re.match(NAME, part.partition("\n")[0].strip("`"))
        if match:
            found.append(match.group(0))
    return found


def check_page(name: str, text: str, funcs: list[str], ref: dict[str, str]) -> list[str]:
    """Check one page. A page without the user-page line is not checked."""
    if MARK not in text:
        return []
    errs = check_frame(name, text)
    lower = text.lower()
    for registry in REGISTRY_NAMES:
        if re.search(rf"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:the\s+)?{re.escape(registry)}\b", lower):
            errs.append(
                f"{name}: registry availability claim for {registry}; "
                "give the install command first"
            )
    fallback = lower.find(REGISTRY_FALLBACK)
    if fallback >= 0 and not INSTALL_COMMAND.search(text[:fallback]):
        errs.append(f"{name}: the install command must come before the source-build steps")
    if PREP not in text and Path(name).name not in SKIP_NOTES + NO_FUNCS:
        errs += check_functions(name, text, funcs, ref)
    return errs


def run(root: Path) -> list[str]:
    """Check functions.md and every user page of the repository."""
    funcs = root_functions((root / "src/lib.rs").read_text(encoding="utf-8"))
    ftext = (root / REF).read_text(encoding="utf-8")
    errs = check_reference(ftext, funcs)
    ref = sections(ftext)
    every = all_functions(ftext)
    pages = [
        "java/README.md", "README.md", "python/README.md", "wasm/js/README.md",
        "go/README.md", "r/README.md", "csharp/README.md", "cobol/README.md",
        "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md",
    ]
    for pattern in ("docs/*.md", "docs/pages/*.md", "docs/guide/numbers-with-an-uncertainty.md"):
        pages += sorted(str(p.relative_to(root)) for p in root.glob(pattern))
    for page in dict.fromkeys(pages):
        path = root / page
        if path.exists():
            names = every if page in STRICT_PAGES else funcs
            errs += check_page(page, path.read_text(encoding="utf-8"), names, ref)
    return errs


def self_test() -> None:
    """Run the checks on small pages, with one fault in each bad page."""
    funcs = ["rafter_length", "slope"]
    good = (
        f"# T\n\n{LANGUAGES}\n\n### rafter_length\n\n**In plain words:** Tells the length.\n\n"
        "**Inputs:** x\n\n### slope\n\n**In plain words:** Tells the slope.\n\n"
        f"## Release notes\n\nNone.\n\n{FOOTER}\n"
    )
    ref = sections(good)
    assert not check_reference(good, funcs)
    assert not check_page("a.md", good, funcs, ref)
    assert not check_page("a.md", "plain page", funcs, ref)
    cases = {
        "missing section": good.replace("### slope", "### other"),
        "changed words": good.replace("Tells the slope.", "Tells more."),
        "missing footer": good.replace("home page of", "home of"),
        "banned text": good.replace("None.", "See PLAN.md."),
        "missing languages": good.replace("**Languages:**", "Languages:"),
        "missing release notes": good.replace("## Release notes", "## Other"),
    }
    for label, text in cases.items():
        assert check_page("a.md", text, funcs, ref), label
    assert check_reference(cases["missing section"], funcs)
    assert not check_page("go.md", good.replace("### slope", "### NewSlope"), funcs, ref)
    left = good.replace("### slope", "### x").replace("**In plain words:** Tells the slope.", "")
    assert not check_page("a.md", left + "\nNot in this language: slope\n", funcs, ref)
    both = good.replace("### slope", "### x").replace("**In plain words:** Tells the slope.", "")
    assert check_page("py.md", both, funcs, ref), "strict: a function with no section and no line"
    f32 = good + "\n"
    more = [*funcs, "slope_f32"]
    assert not check_page("a.md", f32, more, ref), "f32 form of a documented function"
    assert all_functions("### `a`\n\n### b_c\n\ntext") == ["a", "b_c"]
    tech = good.replace(FOOTER, f"## Technical notes\n\nSee PLAN.md.\n\n{FOOTER}")
    assert not check_page("a.md", tech, funcs, ref)
    head = good.partition("### rafter_length")[0]
    tail = good[good.index("## Release"):]
    prep = f"{head}{PREP}\nThe X package is in preparation.\n\n{tail}"
    assert not check_page("kotlin/README.md", prep, funcs, ref), "in preparation: no functions"
    assert check_page("kotlin/README.md", prep.replace(PREP, ""), funcs, ref), "marker gone"
    bad_registry = good + "\nThe package is not on NuGet yet.\n"
    errors = check_page("bad-page.md", bad_registry, funcs, ref)
    assert any(
        "bad-page.md" in error and "nuget" in error for error in errors
    ), "registry claim names page"
    late_install = (
        good + "\nIf the registry does not have this version, build it from the source.\n"
    )
    late_install += "\n`dotnet add package Example`\n"
    late_errors = check_page("late-install.md", late_install, funcs, ref)
    assert any("late-install.md" in error for error in late_errors)
    wanted = {
        "r/README.md",
        "java/README.md",
        "csharp/README.md",
        "docs/matlab.md",
        "cobol/README.md",
    }
    assert wanted <= set(STRICT_PAGES)
    print("check_pages: self-test ok")


def main() -> int:
    """Run the self-test or the check on the repository."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    errs = run(ROOT)
    for err in errs:
        print(f"check_pages: {err}", file=sys.stderr)
    if errs:
        return 1
    print("check_pages: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
