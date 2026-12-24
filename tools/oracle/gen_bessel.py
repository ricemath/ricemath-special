"""Generate Bessel J, Y, I, K, scaled and spherical tables (O: mpmath, X: scipy.special)."""

import argparse
import importlib
import math
import pathlib
import platform
from typing import Any

import numpy as np

mp, scipy, sp = map(importlib.import_module, ("mpmath", "scipy", "scipy.special"))
HERE = pathlib.Path(__file__).resolve().parent
XS = (1e-8, 1e-3, 0.1, 0.5, 1, 2.5, 5, 10, 24.9, 25, 25.1, 40, 100, 1000, 1e5)
NS = (0, 1, 2, 3, 5, 10, 30, 100)
NEG_NS = (-1, -2, -7)


def jy_env(n: int, x: float) -> float:
    """Amplitude of the oscillation (absolute error scale near the zeros)."""
    return math.sqrt(2 / (math.pi * x)) if x > abs(n) + 1 else 0.0


def sph_env(n: int, x: float) -> float:
    """Amplitude of the spherical oscillation."""
    return 1 / x if x > n + 1 else 0.0


# name: (mp function, scipy function, domain x>0 only, oscillating envelope, sign-symmetric)
def spec(name: str) -> tuple[Any, ...]:
    """Return the mpmath function, the scipy function, the domain flag and the envelope."""
    ms = {
        "bessel_jn": (mp.besselj, sp.jv, False, jy_env),
        "bessel_yn": (mp.bessely, sp.yv, True, jy_env),
        "bessel_in": (mp.besseli, sp.iv, False, None),
        "bessel_ine": (
            lambda n, x: mp.exp(-abs(x)) * mp.besseli(n, x),
            sp.ive,
            False,
            None,
        ),
        "bessel_kn": (mp.besselk, sp.kv, True, None),
        "bessel_kne": (
            lambda n, x: mp.exp(x) * mp.besselk(n, x),
            sp.kve,
            True,
            None,
        ),
        "spherical_bessel_j": (
            lambda n, x: mp.sqrt(mp.pi / (2 * x)) * mp.besselj(n + mp.mpf(1) / 2, x),
            sp.spherical_jn,
            False,
            sph_env,
        ),
        "spherical_bessel_y": (
            lambda n, x: mp.sqrt(mp.pi / (2 * x)) * mp.bessely(n + mp.mpf(1) / 2, x),
            sp.spherical_yn,
            True,
            sph_env,
        ),
    }
    return ms[name]


ALIAS = {
    "bessel_jn": ("bessel_j0", "bessel_j1"),
    "bessel_yn": ("bessel_y0", "bessel_y1"),
    "bessel_in": ("bessel_i0", "bessel_i1"),
    "bessel_ine": ("bessel_i0e", "bessel_i1e"),
    "bessel_kn": ("bessel_k0", "bessel_k1"),
    "bessel_kne": ("bessel_k0e", "bessel_k1e"),
}
FILL = {
    "bessel_j_fill": "bessel_jn",
    "bessel_y_fill": "bessel_yn",
    "bessel_i_fill": "bessel_in",
    "bessel_ie_fill": "bessel_ine",
    "bessel_k_fill": "bessel_kn",
    "bessel_ke_fill": "bessel_kne",
}


def zeros() -> list[tuple[int, Any]]:
    """Points at zeros of J_0, J_1, J_5, Y_0, Y_1 (found by mpmath)."""
    return [
        (0, mp.besseljzero(0, 3)),
        (1, mp.besseljzero(1, 8)),
        (5, mp.besseljzero(5, 2)),
        (0, mp.besselyzero(0, 5)),
        (1, mp.besselyzero(1, 20)),
    ]


def oracle(name: str, mpf: object, n: int, x: float) -> object:
    """Give the reference value; spherical j_n(-x) = (-1)^n j_n(x) for negative x."""
    if name.startswith("spherical") and x < 0:
        return (-1) ** n * mp.re(mpf(n, mp.mpf(-x)))
    return mp.re(mpf(n, mp.mpf(x)))


def rows_for(name: str, t: type, tmax: float) -> list[list[str]]:
    """Make the rows of one function."""
    tiny = float(np.finfo(t).tiny)
    mpf, spf, positive, env = spec(name)
    spherical = name.startswith("spherical")
    ns = [n for n in NS if n >= 0] if spherical else [*NS, *NEG_NS]
    points = [(n, x) for n in ns for x in XS]
    if name in ("bessel_jn", "bessel_yn"):
        zs = zeros()
        points += [(0, float(z)) for k, z in zs[:1]] + [(n, float(z)) for n, z in zs[1:3]]
        if name == "bessel_yn":
            points += [(0, float(zs[3][1])), (1, float(zs[4][1]))]
    if not positive:
        points += [
            (n, -x) for n, x in points if x in (0.5, 2.5, 40, 1000) and not name.endswith("ne")
        ]
    out = []
    for n, x0 in points:
        x = float(t(x0))
        o = oracle(name, mpf, n, x)
        if o != 0 and abs(o) < tiny:
            continue  # below the normal range of the type: relative error is not defined
        if abs(o) > tmax:
            out.append([name, str(n), repr(x), "NoValue", "-", "-", "-", "32"])
            continue
        peer = float(spf(n, x))
        scale = max(abs(o), mp.mpf(env(n, abs(x)) if env else 0), mp.mpf("1e-300"))
        k = 64 + abs(n)
        out.append(
            [name, str(n), repr(x), "-", repr(float(o)), repr(peer), repr(float(scale)), str(k)]
        )
    # invalid rows
    out.extend(
        [name, "1", repr(bad), "InvalidInput:x", "-", "-", "-", "32"]
        for bad in (math.nan, math.inf)
    )
    if positive:
        out.append([name, "1", "-1.0", "InvalidInput:x", "-", "-", "-", "32"])
        out.append([name, "1", "0.0", "NoValue", "-", "-", "-", "32"])
    return out


def fill_rows(fill: str, name: str, t: type, tmax: float) -> list[list[str]]:
    """Make the rows of one fill function."""
    tiny = float(np.finfo(t).tiny)
    mpf, spf, _positive, env = spec(name)
    out = []
    for n in (0, 1, 2, 5, 10, 60):
        for x0 in (0.5, 5, 24.9, 25.1, 60, 1000):
            x = float(t(x0))
            o = oracle(name, mpf, n, x)
            if abs(o) > tmax or (o != 0 and abs(o) < tiny):
                continue
            scale = max(abs(o), mp.mpf(env(n, x) if env else 0), mp.mpf("1e-300"))
            out.append(
                [
                    fill,
                    str(n),
                    repr(x),
                    "-",
                    repr(float(o)),
                    repr(float(spf(n, x))),
                    repr(float(scale)),
                    str(64 + n),
                ]
            )
    return out


def main() -> None:
    """Write the f64 and f32 tables."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    versions = (platform.python_version(), mp.__version__, np.__version__, scipy.__version__)
    header = [
        f"# generator: gen_bessel.py version 1; date {date}",
        "# Python {}; mpmath {}; numpy {}; scipy {}; precision 60 digits".format(*versions),
        "# O: mpmath besselj, bessely, besseli, besselk; X: scipy.special jv, yv, iv, kv, ive,",
        "# kve, spherical_jn, spherical_yn",
        "# bound: |y-o| <= k eps scale; scale = max(|o|, oscillation envelope) for J, Y, j, y;",
        "# k = 64 + |n|",
        "function\tn\tx\terror\to\tpeer\tscale\tk",
    ]
    names = (
        "bessel_jn",
        "bessel_yn",
        "bessel_in",
        "bessel_ine",
        "bessel_kn",
        "bessel_kne",
        "spherical_bessel_j",
        "spherical_bessel_y",
    )
    for suffix, t in (("", np.float64), ("_f32", np.float32)):
        tmax = float(np.finfo(t).max)
        rows = []
        for name in names:
            rows += rows_for(name, t, tmax)
        for fill, name in FILL.items():
            rows += fill_rows(fill, name, t, tmax)
        # Order 0 and 1 wrappers: the same rows under their own names.
        for name, (zero, one) in ALIAS.items():
            rows += [
                [zero if r[1] == "0" else one, *r[1:]]
                for r in rows
                if r[0] == name and r[1] in ("0", "1")
            ]
        path = HERE.parents[1] / "tests/data/bessel" / f"bessel{suffix}.tsv"
        path.parent.mkdir(exist_ok=True)
        path.write_text("\n".join(header + ["\t".join(r) for r in rows]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with (
        mp.workdps(60),
        np.errstate(over="ignore", under="ignore", divide="ignore", invalid="ignore"),
    ):
        main()
