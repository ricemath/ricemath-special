"""Check that an exact number stays exact in the Rust files of tools/exact_scope.txt.

Rule: an exact number (integer, fraction of two integers, standard number, mathematical constant)
is rounded one time. A fraction is `1.0 / 3.0`, never rounded decimal text. A decimal literal
passes when its value is an integer or has a power of two as denominator, or when a mark covers it:
  // cited: <source>                  measured, fitted or chosen number, on its line
  // cited-begin: <source> ... // cited-end      the same for a block of lines
  // exact-ok: <reason>               tolerance or limit of an algorithm, on its line
  // exact-ok-begin: <reason> ... // exact-ok-end   table of constants with a formula or generator
A mark with no text stops the check. Code after a line `#[cfg(test)]` is not read.
Standard library only. Usage: python3 -I tools/check_exact_numbers.py [--self-test]
"""

import bisect
import re
import sys
from dataclasses import dataclass, field
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
RAW_RE = re.compile(r"b?r(#*)\"")
IDENT_START = re.compile(r"[A-Za-z_]")
IDENT_CHAR = re.compile(r"[A-Za-z0-9_]")
NUM_RE = re.compile(r"([0-9_]*)(?:\.([0-9_]*))?(?:[eE]([+-]?[0-9_]+))?(.*)", re.DOTALL)
MARKS = ("cited", "exact-ok")


@dataclass
class Scan:
    """Result of reading one text: number tokens and the `//` comment of each line."""

    numbers: list[tuple[int, str]] = field(default_factory=list)
    comments: dict[int, str] = field(default_factory=dict)


class Lexer:
    """Walk over Rust text and keep the number tokens of the code."""

    def __init__(self, text: str) -> None:
        """Store the text and the offsets of its line starts."""
        self.s = text
        self.i = 0
        self.starts = [m.end() for m in re.finditer("\n", text)]
        self.scan = Scan()

    def line(self, pos: int) -> int:
        """Return the line number (from 1) of a text offset."""
        return bisect.bisect_right(self.starts, pos) + 1

    def peek(self, k: int = 0) -> str:
        """Return the character at the offset k from here, or an empty string."""
        j = self.i + k
        return self.s[j] if j < len(self.s) else ""

    def line_comment(self) -> None:
        """Read a `//` comment and keep its text."""
        end = self.s.find("\n", self.i)
        end = len(self.s) if end < 0 else end
        text = self.s[self.i + 2 : end].lstrip("/! \t")
        self.scan.comments[self.line(self.i)] = text.rstrip()
        self.i = end

    def block_comment(self) -> None:
        """Skip a block comment; block comments nest."""
        depth = 0
        while self.i < len(self.s):
            pair = self.s[self.i : self.i + 2]
            if pair == "/*":
                depth += 1
                self.i += 2
            elif pair == "*/":
                depth -= 1
                self.i += 2
                if depth == 0:
                    return
            else:
                self.i += 1

    def string(self) -> None:
        """Skip a string literal with escapes."""
        self.i += 1
        while self.i < len(self.s) and self.s[self.i] != '"':
            self.i += 2 if self.s[self.i] == "\\" else 1
        self.i += 1

    def raw_string(self, match: re.Match[str]) -> None:
        """Skip a raw string literal."""
        close = '"' + match.group(1)
        end = self.s.find(close, self.i + match.end())
        self.i = len(self.s) if end < 0 else end + len(close)

    def quote(self) -> None:
        """Skip a character literal; a lifetime is not one."""
        if self.peek(1) == "\\":
            end = self.s.find("'", self.i + 3)
            self.i = len(self.s) if end < 0 else end + 1
        elif self.peek(2) == "'":
            self.i += 3
        else:
            self.i += 1

    def ident(self) -> None:
        """Skip an identifier or a keyword."""
        while IDENT_CHAR.match(self.peek()):
            self.i += 1

    def is_tuple_index(self) -> bool:
        """Tell whether the number here follows a single dot (a tuple index)."""
        j = self.i - 1
        return j >= 0 and self.s[j] == "." and (j == 0 or self.s[j - 1] != ".")

    def digits(self) -> None:
        """Skip digits and underscores."""
        while self.peek().isdigit() or self.peek() == "_":
            self.i += 1

    def fraction(self) -> None:
        """Skip the decimal point and the digits after it, when they belong to the number."""
        nxt = self.peek(1)
        if self.peek() == "." and nxt != "." and not IDENT_START.match(nxt):
            self.i += 1
            self.digits()

    def exponent(self) -> None:
        """Skip an exponent such as `e-3`."""
        if self.peek() in ("e", "E"):
            sign = 1 if self.peek(1) in ("+", "-") else 0
            if self.peek(1 + sign).isdigit():
                self.i += 1 + sign
                self.digits()

    def number(self) -> None:
        """Read a number token and keep it when it is a decimal literal."""
        start = self.i
        if self.peek() == "0" and self.peek(1) in ("x", "o", "b"):
            self.ident()
            return
        self.digits()
        if self.is_tuple_index_at(start):
            return
        self.fraction()
        self.exponent()
        self.ident()
        token = self.s[start : self.i]
        if is_decimal(token):
            self.scan.numbers.append((self.line(start), token))

    def is_tuple_index_at(self, start: int) -> bool:
        """Tell whether the number that began at start is a tuple index."""
        here, self.i = self.i, start
        result = self.is_tuple_index()
        self.i = here
        return result

    def step(self) -> None:
        """Read one token or one character."""
        c = self.peek()
        raw = RAW_RE.match(self.s, self.i) if c in ("r", "b") else None
        if self.s.startswith("//", self.i):
            self.line_comment()
        elif self.s.startswith("/*", self.i):
            self.block_comment()
        elif raw:
            self.raw_string(raw)
        elif c == '"':
            self.string()
        elif c == "'":
            self.quote()
        elif IDENT_START.match(c):
            self.ident()
        elif c.isdigit():
            self.number()
        else:
            self.i += 1

    def run(self) -> Scan:
        """Read the whole text."""
        while self.i < len(self.s):
            self.step()
        return self.scan


def is_decimal(token: str) -> bool:
    """Tell whether a number token is a decimal literal."""
    match = NUM_RE.fullmatch(token)
    if not match:
        return False
    _, frac, exp, suffix = match.groups()
    return frac is not None or exp is not None or suffix.lstrip("_").startswith("f")


def literal_value(token: str) -> Fraction:
    """Return the exact decimal value of a decimal literal."""
    whole, frac, exp, _ = NUM_RE.fullmatch(token).groups()  # type: ignore[union-attr]
    whole = whole.replace("_", "") or "0"
    frac = (frac or "").replace("_", "")
    value = Fraction(int(whole + frac), 10 ** len(frac))
    return value * Fraction(10) ** int((exp or "0").replace("_", ""))


def is_exact(token: str) -> bool:
    """Tell whether the value is an integer or has a power of two as denominator."""
    den = literal_value(token).denominator
    return den & (den - 1) == 0


def cut_tests(text: str) -> str:
    """Return the text before the first line `#[cfg(test)]`."""
    lines = text.split("\n")
    for n, line in enumerate(lines):
        if line.strip() == "#[cfg(test)]":
            return "\n".join(lines[:n]) + "\n"
    return text


def mark_of(comment: str) -> tuple[str, str] | None:
    """Split a comment into a mark name and its text; None when it is no mark."""
    match = re.match(r"(cited|exact-ok)(-begin|-end)?(?::(.*)|$)", comment, re.DOTALL)
    if not match:
        return None
    name, kind, text = match.groups()
    if kind != "-end" and text is None:
        return None
    return name + (kind or ""), (text or "").strip()


def mark_errors(scan: Scan, name: str) -> tuple[set[int], list[tuple[int, str]]]:
    """Return the lines that marks cover and the errors of empty marks."""
    covered: set[int] = set()
    errors: list[tuple[int, str]] = []
    open_from: int | None = None
    last = max(scan.comments, default=0)
    for line in sorted(scan.comments):
        mark = mark_of(scan.comments[line])
        if mark is None:
            continue
        kind, text = mark
        if kind.endswith("-end"):
            if kind == name + "-end" and open_from is not None:
                covered.update(range(open_from, line + 1))
                open_from = None
        elif kind in (name, name + "-begin"):
            if not text:
                errors.append((line, f"mark {kind} has no text"))
            elif kind == name:
                covered.add(line)
            elif open_from is None:
                open_from = line
    if open_from is not None:
        covered.update(range(open_from, last + 1_000_000))
    return covered, errors


def check_text(name: str, text: str) -> list[str]:
    """Return the messages of the errors of one file text."""
    scan = Lexer(cut_tests(text)).run()
    skip: set[int] = set()
    found: list[tuple[int, str]] = []
    for mark in MARKS:
        covered, errors = mark_errors(scan, mark)
        skip |= covered
        found += errors
    found += [
        (line, f"literal {token} is not exact; use a fraction or mark")
        for line, token in scan.numbers
        if line not in skip and not is_exact(token)
    ]
    return [f"{name}:{line}: {msg}" for line, msg in sorted(found)]


PASSING = [
    "1.0 / 3.0",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end\n",
    "1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end\n",
    "7 + 0xFF + 0b1 + 0o7 + 1_000",
    "pair.0 + pair.1.0",
    "1..2",
    "1.max(2)",
    "3u8",
    'let s = "0.1";',
    "let x = 1; // 0.1",
    "/* a /* 0.1 */ 0.2 */ let x = 1;",
    'let s = r#"0.3"#;',
    "3f64 + 2_f32 + 1_000.5",
    "fn f() {}\n#[cfg(test)]\nmod t { const A: f64 = 0.3; }\n",
    "fn f<'a>(x: &'a f64) {}",
    "let c = '0'; let d = '\\''; 2.0",
]
FAILING = [
    "0.3333333333333333",
    "0.1_f64",
    "0.1f32",
    "1e-7",
    "2.5e-3",
    "3.1_41",
    "1_000.1",
    "1.1e0",
    "0.1; // cited:",
    "0.1; // exact-ok:",
    "// cited-begin:\n1\n",
    "// cited-end\n0.1",
    "0.1; // note: cited: x",
]


def self_test() -> int:
    """Run the cases in memory; return the exit code."""
    bad = [f"should pass: {t!r}" for t in PASSING if check_text("t.rs", t)]
    bad += [f"should fail: {t!r}" for t in FAILING if not check_text("t.rs", t)]
    message = check_text("t.rs", "a\n\n0.3333333333333333")
    if message != ["t.rs:3: literal 0.3333333333333333 is not exact; use a fraction or mark"]:
        bad.append(f"wrong message: {message}")
    if bad:
        print("\n".join(bad))
        return 1
    print("check_exact_numbers self-test: ok")
    return 0


def check_scope() -> int:
    """Check each file of the scope; return the exit code."""
    errors: list[str] = []
    for raw in Path(SCOPE).read_text(encoding="utf-8").splitlines():
        path = Path(raw.strip())
        if not raw.strip():
            continue
        if not path.is_file():
            print(f"{SCOPE}: {raw.strip()} is not a file")
            return 1
        errors += check_text(raw.strip(), path.read_text(encoding="utf-8"))
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or the check of the scope."""
    return self_test() if "--self-test" in argv else check_scope()


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
