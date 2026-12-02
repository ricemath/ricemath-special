"""Generate independent zeta oracle tables and float-mirror bounds."""

import argparse
import importlib
import math
import pathlib
import platform
import sys
from typing import Protocol

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
special = importlib.import_module("scipy.special")
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
Mirror = importlib.import_module("mirror").Mirror
CASES = [("zeta", s, 1) for s in (-30.5, -7, -2, -0.5, 0, 0.25, 0.999, 1.001, 2, 3.5, 20, 80)]
CASES += [("zetac", s, 1) for s in (1.5, 2, 10, 40, 100)]
CASES += [("hurwitz_zeta", s, q) for s in (1.1, 2, 5, 30) for q in (1e-3, 0.5, 1, 7.5, 1e3)]
ERRORS = [(f, s, 1, "InvalidInput:s") for f in ("zeta", "zetac", "hurwitz_zeta")
          for s in (math.nan, math.inf)]
ERRORS += [(f, 1, 1, "NoValue") for f in ("zeta", "zetac")]
ERRORS += [("hurwitz_zeta", s, 1, "InvalidInput:s") for s in (1, 0.5)]
ERRORS += [("hurwitz_zeta", 2, q, "InvalidInput:q") for q in (0,)]


def em(s: np.floating, q: np.floating, distance: np.floating) -> np.floating:
    """Eight-term Euler-Maclaurin sum in the selected float type."""
    t = type(s)
    n = max(0, math.ceil(float(t(10) + s - q)))
    total = sum((np.power(q + t(i), -s) for i in range(n)), start=t(0))
    z = q + t(n)
    power = np.power(z, -s)
    total += np.power(z, t(1) - s) / distance + power / t(2)
    term = power * (s / z / t(2))
    for j, b in enumerate(Mirror(t).TRIGAMMA, 1):
        total += b * term
        term *= ((s + t(2 * j - 1)) / z) / t(2 * j + 1)
        term *= ((s + t(2 * j)) / z) / t(2 * j + 2)
    return total


def mirror(f: str, s: np.floating, q: np.floating) -> np.floating:
    """Mirror reflection and the cancellation-free complement independently."""
    t = type(s)
    if f == "hurwitz_zeta":
        return em(s, q, s - t(1))
    if f == "zetac" and s >= 2:
        return em(s, t(2), s - t(1))
    if s >= 0:
        result = em(s, t(1), s - t(1))
    elif s / t(2) == np.floor(s / t(2)):
        result = t(0)
    else:
        m = Mirror(t)
        sine = m.sin_pi(s / t(2))
        log = s * np.log(t(2)) + (s - t(1)) * np.log(t(np.pi))
        log += np.log(abs(sine)) + m.ln_gamma(t(1) - s) + np.log(em(t(1) - s, t(1), -s))
        result = np.copysign(np.exp(log), sine)
    return result - t(1) if f == "zetac" else result


class OracleReal(Protocol):
    """Numeric operations needed from the dynamically loaded mpmath result."""

    def __abs__(self) -> "OracleReal":
        """Return the magnitude at oracle precision."""
        ...

    def __float__(self) -> float:
        """Round to a Python float for table output."""
        ...

    def __lt__(self, _other: float) -> bool:
        """Compare with a float range boundary."""
        ...

    def __gt__(self, _other: float) -> bool:
        """Compare with a float range boundary."""
        ...

    def __add__(self, _other: "OracleReal") -> "OracleReal":
        """Add condition-scale contributions at oracle precision."""
        ...


def oracle(f: str, s: object, q: object) -> OracleReal:
    """Evaluate only through mpmath at the active precision."""
    return mp.zeta(s, q) if f == "hurwitz_zeta" else mp.zeta(s) - (f == "zetac")


def rows(t: type) -> list[str]:
    """Compute references, derivatives, cross-checks and measured bounds."""
    result: list[list[str]] = []
    worst: dict[str, float] = dict.fromkeys(("zeta", "zetac", "hurwitz_zeta"), 0.0)
    for f, s0, q0 in CASES:
        s, q = t(s0), t(q0)
        a, b = mp.mpf(float(s)), mp.mpf(float(q))
        o = oracle(f, a, b)
        if 0 < abs(o) < float(np.finfo(t).tiny):
            continue
        fields = [f, repr(float(s)), repr(float(q))]
        if abs(o) > float(np.finfo(t).max):
            result.append([*fields, "NoValue", "-", "-", "-", "-"])
            continue
        scale = abs(o) + abs(a * mp.diff(lambda u, f=f, b=b: oracle(f, u, b), a))
        if f == "hurwitz_zeta":
            scale += abs(b * mp.diff(lambda u, f=f, a=a: oracle(f, a, u), b))
        peer = special.zetac(float(s)) if f == "zetac" else special.zeta(float(s), float(q))
        if f == "zeta":
            peer = special.zeta(float(s))
        error = abs(mp.mpf(float(mirror(f, s, q))) - o) / (float(np.finfo(t).eps) * scale)
        worst[f] = max(worst[f], float(error))
        result.append([*fields, "-", *(repr(float(v)) for v in (o, peer, scale)), ""])
    for row in result:
        if row[-1] == "":
            row[-1] = str(2 ** math.ceil(math.log2(max(16, 4 * worst[row[0]]))))
    result += [[f, repr(s), repr(q), e, "-", "-", "-", "-"] for f, s, q, e in ERRORS]
    return ["\t".join(row) for row in result]


def main() -> None:
    """Write both tables with provenance and the bound rule."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    header = [f"# generator: tools/oracle/gen_zeta.py version 1, date {date}",
              (f"# Python {platform.python_version()}, mpmath {mp.__version__}, "
              f"numpy {np.__version__}, scipy {scipy.__version__}"),
              ("# O: mpmath 60 digits; X: scipy.special zeta/zetac; |y-o| <= k eps scale; "
              "scale = |o| + |s do/ds| + |q do/dq|; k = pow2 >= max(16, 4*mirror error); "
              "subnormal rows omitted"),
              "function\ta1\ta2\terror\to\tx\tscale\tk"]
    for name, t in (("zeta.tsv", np.float64), ("zeta_f32.tsv", np.float32)):
        (HERE.parents[1] / "tests/data" / name).write_text(
            "\n".join(header + rows(t)) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60), np.errstate(all="ignore"):
        main()
