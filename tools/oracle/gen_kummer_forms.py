"""Check dM/dx and dU/dx and write tests/data/hyp1f1/forms.tsv.

Uses mpmath at 50 digits; no code shared with the crate.

Run: python3 -I tools/oracle/gen_kummer_forms.py [--date YYYY-MM-DD] [--out PATH]
Checks (numerical derivative of the mpmath functions, 24 points each):
  dM/dx = (a/b) M(a+1, b+1, x)      dU/dx = -a U(a+1, b+1, x)
Rows written: kind, then points separated by ';'.
Fields: a,b,x,sx,value,deriv (deriv = mp.diff, numerical).
The f32 rows use inputs that are exact in f32, and the same value fields.
"""

import argparse
import importlib
import pathlib
import struct
from collections.abc import Callable

mp = importlib.import_module("mpmath")
DPS = 50
setattr(mp.mp, "dps", DPS)


def f32(v: float) -> float:
    """Round to the nearest f32 and return it as a float."""
    return float(struct.unpack("f", struct.pack("f", v))[0])


M_PTS = [
    (a, b, x)
    for a in (-2.5, -1.25, 0.25, 0.5, 1.25, 2.5, 4.5)
    for b in (0.5, 1.5, 3.0, 7.25)
    for x in (-4.0, -0.5, 0.75, 3.0)
]
U_PTS = [
    (a, b, x)
    for a in (-2.5, -1.5, -0.5, -0.25)
    for b in (-1.5, 0.3, 0.5, 1.5, 2.5)
    for x in (0.05, 0.25, 0.75)
]


def check(f: Callable, rhs: Callable, pts: list) -> tuple:
    """Return (n, worst relative difference) of the numerical derivative against the formula."""
    worst = mp.mpf(0)
    for a, b, x in pts:
        d = mp.diff(lambda t, a=a, b=b: f(a, b, t), x)
        r = rhs(a, b, x)
        worst = max(worst, abs(d - r) / max(abs(r), mp.mpf(10) ** -30))
    return len(pts), worst


def dm(a: float, b: float, x: float) -> object:
    """Right side of the M derivative formula."""
    return mp.mpf(a) / b * mp.hyp1f1(a + 1, b + 1, x)


def du(a: float, b: float, x: float) -> object:
    """Right side of the U derivative formula."""
    return -mp.mpf(a) * mp.hyperu(a + 1, b + 1, x)


def rows(f: Callable, pts: list, sx_list: tuple) -> list:
    """Rows a,b,x,sx,value,derivative as text."""
    out = []
    for a, b, x in pts:
        for sx in sx_list:
            d = mp.diff(lambda t, a=a, b=b: f(a, b, t), x)
            out.append(f"{a!r},{b!r},{x!r},{sx!r},{mp.nstr(f(a, b, x), 25)},{mp.nstr(d, 25)}")
    return out


def p32(pts: list) -> list:
    """Points rounded to f32."""
    return [(f32(a), f32(b), f32(x)) for a, b, x in pts]


def main() -> None:
    """Run the checks and write the data file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", default="2026-12-24")
    ap.add_argument("--out", default="tests/data/hyp1f1/forms.tsv")
    args = ap.parse_args()
    lines = []
    ok = {}
    for name, f, rhs, pts in (
        ("dM/dx", mp.hyp1f1, dm, M_PTS),
        ("dU/dx", mp.hyperu, du, U_PTS),
    ):
        n, w = check(f, rhs, pts)
        ok[name] = w < mp.mpf(10) ** -12
        print(f"{name}: {n} points, worst relative difference {mp.nstr(w, 3)}, agrees: {ok[name]}")
        lines.append(f"# deriv_check {name},{n},{mp.nstr(w, 3)},{int(ok[name])}")
    sxs = (0.01, 0.1)
    lines.append("hyp1f1_u\t" + ";".join(rows(mp.hyp1f1, M_PTS, sxs)))
    if ok["dU/dx"]:
        lines.append("hyperu_u\t" + ";".join(rows(mp.hyperu, U_PTS, sxs)))
    # f32 rows: inputs rounded to f32.
    lines.extend(
        (
            "hyp1f1_f32\t" + ";".join(rows(mp.hyp1f1, p32(M_PTS), (0.0,))),
            "ln_hyp1f1_f32\t" + ";".join(rows(mp.hyp1f1, p32(M_PTS), (0.0,))),
            "hyp1f1_regularized_f32\t"
            + ";".join(
                f"{a!r},{b!r},{x!r},0.0,{mp.nstr(mp.hyp1f1(a, b, x) / mp.gamma(b), 25)},0"
                for a, b, x in p32(M_PTS)
            ),
        )
    )
    lines.append("hyperu_f32\t" + ";".join(rows(mp.hyperu, p32(U_PTS), (0.0,))))
    hdr = (
        "# generator tools/oracle/gen_kummer_forms.py v1; "
        f"python mpmath {mp.__version__}; date {args.date}; dps {DPS}\n"
        "# kind<TAB>points separated by ';', fields a,b,x,sx,value,deriv "
        "(deriv: numerical derivative in x)\n"
    )
    pathlib.Path(args.out).write_text(hdr + "\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
