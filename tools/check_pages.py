#!/usr/bin/env python3
"""Check the user pages of ricemath-special (standard library only).

Usage: python3 -I tools/check_pages.py [--self-test]
"""
import glob
import os
import re
import sys

B = "https://github.com/ricemath/ricemath-special/blob/main/"
U = B + "docs/pages/under-construction.md#"
_LANGS = [
    ("Rust", B + "README.md"), ("Go", B + "go/README.md"),
    ("Python", B + "python/README.md"),
    ("JavaScript and TypeScript", B + "wasm/js/README.md"),
    ("C", B + "docs/c-api.md"), ("R (under construction)", U + "r"),
    ("Perl", B + "docs/perl.md"), ("Java (under construction)", U + "java"),
    ("Ada (under construction)", U + "ada"),
    ("Kotlin (under construction)", U + "kotlin"),
    ("Fortran (under construction)", U + "fortran"),
    ("MATLAB and Octave", B + "docs/matlab.md"),
    ("C# and .NET (under construction)", U + "csharp"),
    ("Excel", B + "docs/excel.md"), ("PHP (under construction)", U + "php"),
    ("Swift (under construction)", U + "swift"),
    ("Visual Basic (under construction)", U + "vb"),
]
LANGUAGES = "**Languages:** " + " | ".join("[%s](%s)" % t for t in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + B + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + B + "LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
REF = "docs/pages/functions.md"
SKIP_NOTES = ("functions.md", "under-construction.md")


def norm(name):
    return name.replace("_", "").lower()


def root_functions(lib_text):
    names = []
    for m in re.finditer(r"^pub use [\w:]+::\{?([^;]*?)\}?;", lib_text, re.M):
        for n in m.group(1).split(","):
            n = n.strip()
            if n and n[0].islower():
                names.append(n)
    return names


def sections(text):
    """Map normalised function name to its In plain words paragraph ('' if none)."""
    out = {}
    parts = re.split(r"^### ", text, flags=re.M)[1:]
    for part in parts:
        head, _, body = part.partition("\n")
        m = re.search(r"[A-Za-z_][A-Za-z0-9_]*", head)
        if not m:
            continue
        key = norm(m.group(0))
        pm = re.search(r"\*\*In plain words:\*\*[ \t]*(.+?)(?:\n\s*\n|\Z)", body, re.S)
        out[key] = " ".join(pm.group(1).split()) if pm else ""
    return out


def strip_new(key, names):
    if key.startswith("new") and key[3:] in names:
        return key[3:]
    return key


def check_reference(text, funcs):
    errs = []
    secs = sections(text)
    for f in funcs:
        if norm(f) not in secs:
            errs.append("no ### header for %s" % f)
        elif not secs[norm(f)]:
            errs.append("no In plain words paragraph for %s" % f)
    return errs


def check_page(name, text, funcs, ref):
    errs = []
    if MARK not in text:
        return errs
    if LANGUAGES not in text:
        errs.append("%s: the Languages line is missing or changed" % name)
    if FOOTER not in text:
        errs.append("%s: the footer is missing or changed" % name)
    base = os.path.basename(name)
    if base not in SKIP_NOTES and "## Release notes" not in text:
        errs.append("%s: no ## Release notes section" % name)
    body = text.split("\n## Technical notes")[0].lower()
    for b in BANNED:
        if b.lower() in body:
            errs.append("%s: banned text '%s'" % (name, b))
    if base == "under-construction.md":
        return errs
    names = {norm(f) for f in funcs}
    secs = {strip_new(k, names): v for k, v in sections(text).items()}
    left = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, re.M):
        left |= {norm(n) for n in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", m.group(1))}
    for f in funcs:
        k = norm(f)
        if k in secs:
            if base != "functions.md" and secs[k] != ref.get(k):
                errs.append("%s: the In plain words paragraph of %s differs from functions.md" % (name, f))
        elif k not in left and base != "functions.md":
            errs.append("%s: no section for %s and no 'Not in this language' line" % (name, f))
    return errs


def run(root):
    def rd(p):
        with open(os.path.join(root, p), encoding="utf-8") as h:
            return h.read()
    funcs = root_functions(rd("src/lib.rs"))
    ftext = rd(REF)
    errs = check_reference(ftext, funcs)
    ref = sections(ftext)
    pages = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
    for pat in ("docs/*.md", "docs/pages/*.md"):
        pages += sorted(os.path.relpath(p, root) for p in glob.glob(os.path.join(root, pat)))
    for p in dict.fromkeys(pages):
        if os.path.exists(os.path.join(root, p)):
            errs += check_page(p, rd(p), funcs, ref)
    return errs


def self_test():
    funcs = ["rafter_length", "slope"]
    good = ("# T\n\n" + LANGUAGES + "\n\n### rafter_length\n\n**In plain words:** Tells the length.\n\n"
            "**Inputs:** x\n\n### slope\n\n**In plain words:** Tells the slope.\n\n## Release notes\n\nNone.\n\n"
            + FOOTER + "\n")
    ref = sections(good)
    assert check_reference(good, funcs) == []
    assert check_page("a.md", good, funcs, ref) == []
    assert check_page("a.md", "plain page", funcs, ref) == []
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
    assert check_reference(cases["missing section"], funcs), "reference missing"
    ok = good.replace("### slope", "### NewSlope")
    assert check_page("go.md", ok, funcs, ref) == []
    left = good.replace("### slope", "### x").replace("**In plain words:** Tells the slope.", "")
    assert check_page("a.md", left + "\nNot in this language: slope\n", funcs, ref) == []
    tech = good.replace(FOOTER, "## Technical notes\n\nSee PLAN.md.\n\n" + FOOTER)
    assert check_page("a.md", tech, funcs, ref) == []
    print("self-test ok")


def main():
    if "--self-test" in sys.argv:
        self_test()
        return 0
    errs = run(".")
    for e in errs:
        print("check_pages: " + e)
    if errs:
        return 1
    print("check_pages: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
