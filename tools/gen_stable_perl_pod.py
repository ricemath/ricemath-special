"""Insert the POD of the stable helpers into the Perl module (python3 -I this file)."""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FUNCS = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
PM = ROOT / "perl/lib/Math/RiceMath/Special.pm"
ARGS = {
    "log1pexp": "x",
    "log1mexp": "x",
    "logaddexp": "a b",
    "logsubexp": "a b",
    "logit": "p",
    "expit": "x",
    "log_expit": "x",
    "xlogy": "x y",
    "xlog1py": "x y",
    "entr": "x",
    "rel_entr": "x y",
    "sinc": "x",
    "sinc_pi": "x",
    "cosm1": "x",
    "exprel": "x",
    "powm1": "x y",
    "sqrt1pm1": "x",
    "log1pmx": "x",
    "hypot3": "x y z",
}


def plain(name: str) -> str:
    """Return the In plain words text of one function."""
    found = re.search(rf"^#### {name}\n\n\*\*In plain words:\*\* (.+)$", FUNCS, re.MULTILINE)
    if found is None:
        message = f"no plain-words text for {name}"
        raise SystemExit(message)
    return found.group(1)


def main() -> None:
    """Write the entries before =head1 ERRORS."""
    out = []
    for name, arguments in ARGS.items():
        call = ", ".join("$" + a for a in arguments.split())
        out.append(
            f"=head2 {name}\n\n{plain(name)} Call: C<my $result = {name}({call});> Inputs: "
            f"plain numbers, no unit. "
            f"Result: One number. Errors: C<InvalidInput> when an input is outside the "
            f"domain; see the user page. "
            f'Example: C<printf "%.10g\\n", '
            f"{name}({', '.join(['0.5'] * len(arguments.split()))});>\n\n"
            f"=head2 {name}_f32\n\nSingle precision form of L</{name}>. C<my $result = "
            f"{name}_f32({call});> Same domains and errors.\n"
        )
    out.append(
        "=head2 logsumexp\n\nGives ln of the sum of e^x over an array, without overflow. "
        "Call: C<my $result = logsumexp(\\@x);> "
        "Inputs: a reference to an array of numbers; an empty array gives negative infinity. "
        "Result: One number. "
        'Errors: C<InvalidInput> when a value is not a number. Example: C<printf "%.10g\\n", '
        "logsumexp([0, 0]);>\n\n"
        "=head2 logsumexp_f32\n\nSingle precision form of L</logsumexp>. C<my $result = "
        "logsumexp_f32(\\@x);> Same domains and errors.\n\n"
        "=head2 logsumexp_weighted\n\nGives ln|sum(w e^x)| and the sign of the sum. Call: "
        "C<my ($value, $sign) = logsumexp_weighted(\\@x, \\@w);> "
        "Inputs: two array references of the same length. Result: a list of two numbers. "
        "Errors: C<InvalidInput> when the lengths differ. "
        "Example: C<my ($v, $s) = logsumexp_weighted([0, 0], [1, -3]);>\n\n"
        "=head2 logsumexp_weighted_f32\n\nSingle precision form of L</logsumexp_weighted>. "
        "Same domains and errors.\n"
    )
    text = PM.read_text(encoding="utf-8")
    names = [*ARGS, "logsumexp", "logsumexp_weighted"]
    targets = "|".join(re.escape(name) for name in names)
    text = re.sub(
        rf"^=head2 (?:{targets})(?:_f32)?\n.*?(?=^=head[12] |\Z)",
        "",
        text,
        flags=re.MULTILINE | re.DOTALL,
    )
    text = text.replace("=head1 ERRORS", "\n".join(out) + "\n=head1 ERRORS", 1)
    PM.write_text(text, encoding="utf-8")


main()
