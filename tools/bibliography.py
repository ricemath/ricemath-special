"""Register of the sources and methods of the public functions (standard library only).

  python3 -I tools/bibliography.py --check   fail (exit 1) with the name and what to write
  python3 -I tools/bibliography.py --write   write the generated files
  --root DIR                                 use another tree (the tests use a small sample)

Files: docs/bibliography/works.toml, functions.toml, first-gaps.txt, docs/missing-citations.txt,
docs/methods/<module>.md. Generated: works.bib, docs/pages/bibliography.md, the "# References"
part of the rustdoc of each registered function, a "Sources" line in docs/pages/functions.md (when
a marker line exists there) and one README.md line between two bibliography markers.
"""

import pathlib
import re
import sys
import tomllib
from collections.abc import Iterator

KINDS = {
    "published",
    "textbook",
    "derived",
    "definition",
    "algorithm",
    "constants",
    "same-as",
}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
READ_WORDS = {
    "direct": "read directly",
    "via": "read through another work",
    "none": "not read",
}
BEGIN = "<!-- bibliography:begin -->"
END = "<!-- bibliography:end -->"


def load_toml(path: pathlib.Path) -> dict:
    """Read one TOML file."""
    with path.open("rb") as fh:
        return tomllib.load(fh)


def public_functions(root: pathlib.Path) -> dict[str, pathlib.Path]:
    """Map each top-level `pub fn` of src/*.rs and src/*/mod.rs to its file."""
    result = {}
    files = sorted((root / "src").glob("*.rs")) + sorted(
        (root / "src").glob("*/mod.rs")
    )
    for path in files:
        if "generated" in path.parts or path.name == "lib.rs":
            continue
        for name in re.findall(
            r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE
        ):
            result.setdefault(name, path)
    return result


def read_gaps(path: pathlib.Path) -> dict[str, str]:
    """Read `name<TAB>reason` lines."""
    gaps = {}
    if path.is_file():
        for raw in path.read_text(encoding="utf-8").splitlines():
            line = raw.strip()
            if not line or line.startswith("#"):
                continue
            name, _, reason = line.partition("\t")
            gaps[name.strip()] = reason.strip()
    return gaps


def read_names(path: pathlib.Path) -> set[str]:
    """Read one name per line."""
    if not path.is_file():
        return set()
    return {
        ln.split("#", 1)[0].strip()
        for ln in path.read_text(encoding="utf-8").splitlines()
        if ln.split("#", 1)[0].strip()
    }


def anchor(heading: str) -> str:
    """Return the anchor of a heading."""
    return re.sub(r"[^a-z0-9_-]", "", heading.strip().lower().replace(" ", "-"))


def headings(path: pathlib.Path) -> set[str]:
    """Return the heading anchors of a file."""
    if not path.is_file():
        return set()
    return {
        anchor(m)
        for m in re.findall(
            r"^#{1,6}\s+(.*?)\s*$", path.read_text(encoding="utf-8"), re.MULTILINE
        )
    }


class Data:
    """The register and the source tree."""

    def __init__(self, root: pathlib.Path) -> None:
        """Load the register."""
        self.root = root
        bib = root / "docs" / "bibliography"
        self.works = (
            load_toml(bib / "works.toml") if (bib / "works.toml").is_file() else {}
        )
        self.funcs = (
            load_toml(bib / "functions.toml")
            if (bib / "functions.toml").is_file()
            else {}
        )
        self.gaps = read_gaps(root / "docs" / "missing-citations.txt")
        self.first = read_names(bib / "first-gaps.txt")
        self.public = public_functions(root)

    def complete(self, name: str, seen: tuple = ()) -> bool:
        """Tell whether a function is complete."""
        entry = self.funcs.get(name)
        if entry is None or name in seen:
            return False
        kind = entry.get("kind")
        if kind == "same-as":
            return self.complete(entry.get("of", ""), (*seen, name))
        if kind in ("definition", "derived"):
            return self.has_section(entry)
        return any(
            r.get("read") in ("direct", "via")
            and r.get("locator", "missing") not in ("", "missing")
            for r in entry.get("refs", [])
        )

    def has_section(self, entry: dict) -> bool:
        """Tell whether the method heading exists."""
        method = entry.get("method", "")
        if "#" not in method:
            return False
        rel, _, head = method.partition("#")
        return anchor(head) in headings(self.root / rel)


def spec_work_reads(root: pathlib.Path) -> Iterator[tuple[str, str, str]]:
    """Yield (spec, work, read) for each spec citation with a `work:` key."""
    for spec in sorted((root / "spec").glob("*.yaml")):
        text = spec.read_text(encoding="utf-8")
        cite = text.split("\ncitations:", 1)[-1].split("\nvalidation:", 1)[0]
        for item in re.split(r"\n  - ", "\n" + cite):
            w = re.search(r"^\s*work:\s*(\S+)", item, re.MULTILINE)
            r = re.search(r"^\s*read:\s*(\w+)", item, re.MULTILINE)
            if w and r:
                yield spec.name, w.group(1).strip("\"'"), r.group(1)


def check_ref(d: "Data", name: str, ref: dict) -> list[str]:
    """Check one ref."""
    w = ref.get("work")
    read = ref.get("read")
    errors = []
    if w not in d.works:
        errors.append(f"{name}: ref names work {w!r} that is not in works.toml")
    if read not in READS:
        errors.append(f"{name}: ref {w}: read must be direct, via or none")
    if ref.get("role") not in ROLES:
        errors.append(f"{name}: ref {w}: role must be one of {sorted(ROLES)}")
    if read == "via" and ref.get("via") not in d.works:
        errors.append(f"{name}: ref {w}: read is via; `via` must be the key of a work")
    if read in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"):
        errors.append(
            f"{name}: ref {w}: a direct or via ref needs a locator (page, section)"
        )
    return errors


def check_entry(d: "Data", src_text: str, name: str, entry: dict) -> list[str]:
    """Check one function entry."""
    errors = []
    base = name.split("::", maxsplit=1)[0]
    if "::" not in name and name not in d.public:
        errors.append(f"{name}: entry for a name that is not a public function in src/")
    if "::" in name and not re.search(rf"\b{re.escape(base)}\b", src_text):
        errors.append(f"{name}: type {base} does not exist in src/")
    kind = entry.get("kind")
    if kind not in KINDS:
        return [*errors, f"{name}: kind must be one of {sorted(KINDS)}"]
    if kind == "same-as":
        if entry.get("of") not in d.funcs:
            errors.append(f"{name}: same-as needs `of` = a function that has an entry")
        if entry.get("refs"):
            errors.append(f"{name}: same-as has no refs")
    else:
        method = entry.get("method", "")
        if "#" not in method:
            errors.append(f"{name}: method must be docs/methods/<module>.md#<heading>")
        elif not d.has_section(entry):
            errors.append(f"{name}: heading missing for {method}; write the section")
    for ref in entry.get("refs", []):
        errors += check_ref(d, name, ref)
    return errors


def check(root: pathlib.Path) -> list[str]:
    """Return every failure."""
    d = Data(root)
    errors = [
        f'{name}: public function with no entry; add ["{name}"] to docs/bibliography/'
        "functions.toml and a section to docs/methods, or add it to docs/missing-citations.txt"
        for name in sorted(d.public)
        if name not in d.funcs and name not in d.gaps
    ]
    src_text = "".join(
        p.read_text(encoding="utf-8") for p in (root / "src").glob("*.rs")
    )
    for name, entry in sorted(d.funcs.items()):
        errors += check_entry(d, src_text, name, entry)
    errors += check_gaps(d)
    errors += check_specs(root, d)
    for rel, text in sorted(render(root, d).items()):
        path = root / rel
        if not path.is_file() or path.read_text(encoding="utf-8") != text:
            errors.append(
                f"{rel}: differs from what --write gives; run tools/bibliography.py --write"
            )
    return errors


def check_specs(root: pathlib.Path, d: "Data") -> list[str]:
    """Check the spec citations against the register."""
    errors = []
    for spec, work, read in spec_work_reads(root):
        reg = [
            r
            for e in d.funcs.values()
            for r in e.get("refs", [])
            if r.get("work") == work
        ]
        top = max((RANK[r["read"]] for r in reg if r.get("read") in RANK), default=0)
        if work not in d.works:
            errors.append(f"spec/{spec}: work {work!r} is not in works.toml")
        elif RANK.get(read, 0) > top:
            errors.append(
                f"spec/{spec}: read {read} for {work} says more than the register"
            )
    return errors


def check_gaps(d: "Data") -> list[str]:
    """Check the gap list."""
    errors = []
    for name in sorted(d.gaps):
        if d.complete(name):
            errors.append(
                f"{name}: complete, so remove it from docs/missing-citations.txt"
            )
        if name not in d.first:
            errors.append(
                f"{name}: not in docs/bibliography/first-gaps.txt; the list only gets shorter"
            )
        if name not in d.public and name not in d.funcs:
            errors.append(f"{name}: gap name that does not exist in src/")
    errors.extend(
        f"{name}: in first-gaps.txt but does not exist in src/"
        for name in sorted(d.first)
        if name not in d.public and name not in d.funcs
    )
    errors.extend(
        f"{name}: not complete; add it to docs/missing-citations.txt with a reason"
        for name in sorted(d.public)
        if name in d.funcs and name not in d.gaps and not d.complete(name)
    )
    return errors


def work_line(key: str, w: dict) -> str:
    """Write one work in plain words."""
    authors = ", ".join(w.get("authors", [])) or "no author named"
    return f"{authors} ({w.get('year', 'n.d.')}), {w.get('title', key)}"


def ref_text(d: "Data", ref: dict) -> str:
    """Write one ref in plain words."""
    wk = str(ref.get("work"))
    w = d.works.get(wk, {})
    loc = ref.get("locator", "missing")
    return (
        f"{work_line(wk, w)} (locator: {loc}; "
        f"{READ_WORDS.get(str(ref.get('read')), '?')}; role: {ref.get('role')})"
    )


def bibtex(d: "Data") -> str:
    """Write works.bib."""
    out = []
    for key, w in sorted(d.works.items()):
        kind = w.get("kind")
        typ = {"paper": "article", "book": "book", "report": "techreport"}.get(
            kind, "misc"
        )
        if kind not in WORK_KINDS:
            typ = "misc"
        out.extend(
            (
                f"@{typ}{{{key},",
                "  author = {" + " and ".join(w.get("authors", [])) + "},",
                "  title = {" + w.get("title", key) + "},",
            )
        )
        out.append(f"  year = {{{w.get('year', '')}}},")
        for k in (
            "container",
            "volume",
            "issue",
            "pages",
            "publisher",
            "edition",
            "doi",
            "url",
        ):
            if k in w:
                tag = "journal" if k == "container" else k
                out.append(f"  {tag} = {{{w[k]}}},")
        out.extend(("}", ""))
    return "\n".join(out)


def page(d: "Data") -> str:
    """Write the bibliography page."""
    lines = [
        "# Sources and methods",
        "",
        "Each work, the functions that use it and its read state.",
        "",
    ]
    for key, w in sorted(d.works.items()):
        lines.extend((f"## {key}", ""))
        lines.extend(
            (
                f"{work_line(key, w)}. Kind: {w.get('kind')}. Checked: {w.get('checked', 'no')}.",
                "",
            )
        )
        used = [
            f"- `{name}`: {READ_WORDS.get(r.get('read'))}, locator {r.get('locator', 'missing')}"
            for name, e in sorted(d.funcs.items())
            for r in e.get("refs", [])
            if r.get("work") == key
        ]
        lines += used or ["- no function uses this work"]
        lines.append("")
    lines.extend(("## Gaps", ""))
    for name, reason in sorted(d.gaps.items()):
        lines.append(f"- `{name}`: {reason or 'no reason written'}")
    return "\n".join(lines) + "\n"


def counts(d: "Data") -> tuple[int, int, int]:
    """Return total, complete and gap counts."""
    total = len(d.public)
    gaps = sum(1 for n in d.public if n in d.gaps)
    return total, total - gaps, gaps


def render_readme(root: pathlib.Path, d: "Data") -> str | None:
    """Write the README line."""
    readme = root / "README.md"
    if not readme.is_file():
        return None
    text = readme.read_text(encoding="utf-8")
    if BEGIN not in text or END not in text:
        return None
    total, done, gaps = counts(d)
    line = (
        f"{done} of {total} public functions show a complete source and method; "
        f"{gaps} are in the gap list ([sources](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/bibliography.md))."
    )
    head, rest = text.split(BEGIN, 1)
    _, tail = rest.split(END, 1)
    return f"{head}{BEGIN}\n{line}\n{END}{tail}"


def render_functions_page(root: pathlib.Path, d: "Data") -> str | None:
    """Write the Sources lines of the functions page."""
    funcs_page = root / "docs" / "pages" / "functions.md"
    if not funcs_page.is_file():
        return None
    lines = funcs_page.read_text(encoding="utf-8").split("\n")
    changed = False
    for i, ln in enumerate(lines):
        m = re.match(r"^(#+) `?(\w+)`?\s*$", ln)
        if not (m and m.group(2) in d.funcs and i + 2 < len(lines)):
            continue
        src = sources_line(d, m.group(2))
        if lines[i + 2].startswith("Sources: ") and lines[i + 2] != src:
            lines[i + 2] = src
            changed = True
    return "\n".join(lines) if changed else None


def render(root: pathlib.Path, d: "Data") -> dict[str, str]:
    """Return each generated file."""
    out = {
        "docs/bibliography/works.bib": bibtex(d),
        "docs/pages/bibliography.md": page(d),
    }
    extra = {
        "README.md": render_readme(root, d),
        "docs/pages/functions.md": render_functions_page(root, d),
    }
    out.update({rel: text for rel, text in extra.items() if text is not None})
    by_file = {}
    for name in d.funcs:
        if name in d.public:
            by_file.setdefault(d.public[name], []).append(name)
    for path, names in by_file.items():
        text = path.read_text(encoding="utf-8")
        new = rewrite_rustdoc(d, text, names)
        if new != text:
            out[str(path.relative_to(root))] = new
    return out


def sources_line(d: "Data", name: str) -> str:
    """Write the Sources line of a function."""
    e = d.funcs.get(name, {})
    if e.get("kind") == "same-as":
        target = d.funcs.get(e.get("of"), {}).get("method", "its page")
        return f"Sources: same as `{e.get('of')}`; method in {target}."
    refs = "; ".join(ref_text(d, r) for r in e.get("refs", [])) or "none"
    return f"Sources: {refs}. Method: {e.get('method', 'none')}."


def references_lines(d: "Data", name: str) -> list[str]:
    """Write the References lines of a function."""
    e = d.funcs[name]
    if e.get("kind") == "same-as":
        of = e.get("of")
        target = d.funcs.get(of, {}).get("method", "")
        return [f"/// Same method and sources as [`{of}`]; method: `{target}`."]
    out = [
        f"/// Method: `{e.get('method', '')}`. Sources (a locator is written only if it was read):",
        "///",
    ]
    out.extend(
        "/// - " + ref_text(d, r).replace("SciPy", "`SciPy`").replace("LeVeque", "`LeVeque`")
        for r in e.get("refs", [])
    )
    if not e.get("refs"):
        out.append("/// - none: the method is written in the page named above.")
    if name in d.gaps:
        out.extend(
            ("///", f"/// Gap: {d.gaps[name] or 'in docs/missing-citations.txt'}.")
        )
    return out


def rewrite_rustdoc(d: "Data", text: str, names: list[str]) -> str:
    """Rewrite the References part of the rustdoc."""
    lines = text.split("\n")
    for name in names:
        idx = next(
            (i for i, ln in enumerate(lines) if re.match(rf"^pub fn {name}\b", ln)),
            None,
        )
        if idx is None:
            continue
        start = idx
        while start > 0 and lines[start - 1].startswith(("///", "#[")):
            start -= 1
        block = range(start, idx)
        ref = next((i for i in block if lines[i].strip() == "/// # References"), None)
        if ref is None:
            last = max((i for i in block if lines[i].startswith("///")), default=None)
            if last is None:
                continue
            lines[last + 1 : last + 1] = [
                "///",
                "/// # References",
                "///",
                *references_lines(d, name),
            ]
            continue
        end = ref
        while end + 1 < idx and lines[end + 1].startswith("///"):
            end += 1
        tail = [ln for ln in lines[ref : end + 1] if ln.startswith("/// A bulk call")]
        new = ["/// # References", "///", *references_lines(d, name)]
        if tail:
            new += ["///", *tail]
        lines[ref : end + 1] = new
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    """Run the command."""
    root = pathlib.Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = pathlib.Path(argv[argv.index("--root") + 1]).resolve()
    if "--write" in argv:
        d = Data(root)
        for rel, text in render(root, d).items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(text, encoding="utf-8")
        print("bibliography: written")
        return 0
    if "--check" in argv:
        errors = check(root)
        for e in errors:
            print(f"bibliography: {e}")
        if errors:
            return 1
        print("bibliography: ok")
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
