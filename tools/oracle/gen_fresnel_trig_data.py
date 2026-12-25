"""Write tests/data/fresnel_trig/fresnel_trig.tsv: mpmath rows for fresnel.rs, trig_integrals.rs.

Run: python3 -I tools/oracle/gen_fresnel_trig_data.py
Columns: function, x, value (60 digits), zero flag (z: an absolute 2e-16 is added to the bound).
mpmath is the oracle only and shares no code with the crate.
"""

import importlib
import pathlib

mp = importlib.import_module("mpmath")
mp.mp.dps = 80
ROOT = pathlib.Path(__file__).resolve().parents[2]
H = mp.mpf(1) / 2


def fres_fg(x: object) -> object:
    """Oracle helper `fres_fg`."""
    c, s, a = mp.fresnelc(x), mp.fresnels(x), mp.pi * x * x / 2
    return (H - s) * mp.cos(a) - (H - c) * mp.sin(a), (H - c) * mp.cos(a) + (H - s) * mp.sin(a)


def trig_fg(x: object) -> object:
    """Oracle helper `trig_fg`."""
    ci, si = mp.ci(x), mp.si(x) - mp.pi / 2
    return ci * mp.sin(x) - si * mp.cos(x), -ci * mp.cos(x) - si * mp.sin(x)


def cin(x: object) -> object:
    """Oracle helper `cin`."""
    x = abs(x)
    if x < 1:
        return sum(
            (-1) ** (n + 1) * x ** (2 * n) / (2 * n * mp.factorial(2 * n)) for n in range(1, 45)
        )
    return mp.euler + mp.log(x) - mp.ci(x)


# name, function, domain (both: odd or even over all x; pos: x > 0; nonneg: x >= 0), upper limit
FUNCS = [
    ("fresnel_c", mp.fresnelc, "both", 1e6),
    ("fresnel_s", mp.fresnels, "both", 1e6),
    ("fresnel_f", lambda x: fres_fg(x)[0], "nonneg", 1e6),
    ("fresnel_g", lambda x: fres_fg(x)[1], "nonneg", 1e6),
    ("sin_integral", mp.si, "both", 1e6),
    ("sin_integral_si", lambda x: mp.si(x) - mp.pi / 2, "both", 1e6),
    ("cos_integral", mp.ci, "pos", 1e6),
    ("cos_integral_cin", cin, "both", 1e6),
    ("sinh_integral", mp.shi, "both", 700.0),
    ("cosh_integral", mp.chi, "pos", 700.0),
    ("trig_integral_f", lambda x: trig_fg(x)[0], "pos", 1e6),
    ("trig_integral_g", lambda x: trig_fg(x)[1], "pos", 1e6),
]
ZERO_NEAR = {"cos_integral", "cosh_integral"}


def grid(limit: object) -> object:
    """Oracle helper `grid`."""
    xs = set()
    for d in range(-300, -20, 20):
        xs.add(10.0**d)
    for d in range(-20, 7):
        for m in (1.0, 2.5, 5.0):
            xs.add(m * 10.0**d)
    i = 0
    while 0.05 * 1.37**i < 2000.0:
        xs.add(0.05 * 1.37**i)
        i += 1
    for edge in (1.0, 1.4, 2.0, 2.8, 4.0, 5.0, 6.0, 7.5, 11.0, 16.0, 24.0, 35.0, 45.0, 50.0):
        for e in (-1e-9, 0.0, 1e-9):
            xs.add(edge * (1 + e))
    for z in (0.5238224, 0.6165054856, 3.3842, 6.4271, 9.4248):
        xs.update({z * (1 - 1e-4), z, z * (1 + 1e-4)})
    return sorted(x for x in xs if x <= limit)


def main() -> None:
    """Oracle helper `main`."""
    rows = ["# function\tx\tvalue\tzero"]
    for name, func, domain, limit in FUNCS:
        for x in grid(limit):
            signs = (1, -1) if domain == "both" else (1,)
            for sg in signs:
                xv = sg * x
                v = func(mp.mpf(xv))
                zero = "z" if name in ZERO_NEAR and abs(v) < 0.5 else "-"
                rows.append(f"{name}\t{xv!r}\t{mp.nstr(v, 40)}\t{zero}")
    for xv in (1.0, 2.5, 0.3, -1.0, 40.0, 1e5):
        c, sn = mp.fresnelc(xv), mp.fresnels(xv)
        rows.append(f"fresnel\t{xv!r}\t{mp.nstr(sn, 40)},{mp.nstr(c, 40)}\t-")
    pairs = [
        (xv, mp.nstr(mp.si(xv), 40), mp.nstr(mp.ci(xv), 40))
        for xv in (1.0, 2.5, 0.3, 10.0, 40.0, 1e5)
    ]
    rows.extend(f"sin_cos_integral\t{xv!r}\t{si},{ci}\tz" for xv, si, ci in pairs)
    target = ROOT / "tests/data/fresnel_trig/fresnel_trig.tsv"
    target.write_text("\n".join(rows) + "\n", encoding="utf-8")
    print(len(rows) - 1, "rows")


if __name__ == "__main__":
    main()
