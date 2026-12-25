"""Write src/fresnel_trig_consts.rs: Chebyshev fits of the auxiliary functions.

Run: python3 -I tools/oracle/gen_fresnel_trig.py
mpmath is the oracle only (BSD licence); no mpmath code is copied. The fits are
  Fresnel  hf(x) = pi x f(x),  hg(x) = pi^2 x^3 g(x)       (both go to 1)
  trig     tf(x) = x f(x),     tg(x) = x^2 g(x)            (both go to 1)
  Ei       te(x) = x exp(-x) Ei(x)                         (goes to 1)
On each interval [a, b] the fit is a Chebyshev series in t = (2x - a - b)/(b - a). The last
interval of each family is a polynomial series in u = x^-4 (Fresnel) or x^-1 (Ei) or x^-2 (trig)
mapped to [-1, 1] from [0, u_max]. The degree is the smallest one whose measured error on a
fine grid is below the target, with a cap.
"""

import importlib
import itertools
import pathlib

mp = importlib.import_module("mpmath")
mp.mp.dps = 70
ROOT = pathlib.Path(__file__).resolve().parents[2]
TARGET = mp.mpf("3e-17")
CAP = 40


def fresnel_fg(x: object) -> object:
    """Oracle helper `fresnel_fg`."""
    x = mp.mpf(x)
    c, s = mp.fresnelc(x), mp.fresnels(x)
    arg = mp.pi * x * x / 2
    f = (mp.mpf(1) / 2 - s) * mp.cos(arg) - (mp.mpf(1) / 2 - c) * mp.sin(arg)
    g = (mp.mpf(1) / 2 - c) * mp.cos(arg) + (mp.mpf(1) / 2 - s) * mp.sin(arg)
    return f, g


def trig_fg(x: object) -> object:
    """Oracle helper `trig_fg`."""
    x = mp.mpf(x)
    ci, si = mp.ci(x), mp.si(x) - mp.pi / 2
    return ci * mp.sin(x) - si * mp.cos(x), -ci * mp.cos(x) - si * mp.sin(x)


def fresnel_h(x: object) -> object:
    """Oracle helper `fresnel_h`."""
    f, g = fresnel_fg(x)
    return [mp.pi * x * f, mp.pi**2 * x**3 * g]


def trig_h(x: object) -> object:
    """Oracle helper `trig_h`."""
    f, g = trig_fg(x)
    return [x * f, x * x * g]


def fresnel_direct(x: object) -> object:
    """Oracle helper `fresnel_direct`."""
    f, g = fresnel_fg(x)
    return [f, g]


def ei_h(x: object) -> object:
    """Oracle helper `ei_h`."""
    return [x * mp.exp(-x) * mp.ei(x)]


def cheb_fit(func: object, nfun: object, lo: object, hi: object, var: object) -> object:
    """Fit func (list of nfun values) on [lo, hi] with variable change var: t -> x."""
    result = None
    for deg in range(4, CAP + 1):
        n = deg + 1
        nodes = [mp.cos(mp.pi * (k + mp.mpf(1) / 2) / n) for k in range(n)]
        vals = [func(var(lo + (hi - lo) * (t + 1) / 2)) for t in nodes]
        coefs = []
        for j in range(nfun):
            cj = []
            for m in range(n):
                s = sum(vals[k][j] * mp.cos(mp.pi * m * (k + mp.mpf(1) / 2) / n) for k in range(n))
                cj.append(s * (1 if m else mp.mpf(1) / 2) * 2 / n)
            coefs.append(cj)
        worst = mp.mpf(0)
        for i in range(61):
            t = -1 + mp.mpf(2) * (i + mp.mpf(1) / 50) / 60.04
            v = func(var(lo + (hi - lo) * (t + 1) / 2))
            for j in range(nfun):
                worst = max(worst, abs(clenshaw(coefs[j], t) - v[j]) / abs(v[j]))
        result = (coefs, worst)
        if worst < TARGET:
            return result
    return result


def clenshaw(c: object, t: object) -> object:
    """Oracle helper `clenshaw`."""
    b1 = b2 = mp.mpf(0)
    for a in reversed(c[1:]):
        b1, b2 = 2 * t * b1 - b2 + a, b1
    return t * b1 - b2 + c[0]


def family(name: str, func: object, nfun: int, edges: list, tail: tuple | None) -> object:
    """Intervals between edges (x) plus a tail (power, start) in u = x^-power from start."""
    out = []
    spans = list(itertools.pairwise(edges))
    for a, b in spans:
        coefs, worst = cheb_fit(func, nfun, mp.mpf(a), mp.mpf(b), lambda x: x)
        out.append((a, b, coefs, worst))
    if tail is None:
        return name, out, None
    tail_power, tail_from = tail
    umax = mp.mpf(tail_from) ** (-tail_power)
    coefs, worst = cheb_fit(func, nfun, mp.mpf(0), umax, lambda u: u ** (-mp.mpf(1) / tail_power))
    return name, out, (tail_from, coefs, worst)


def fmt(v: object) -> object:
    """Rust literal with `_` after every third fraction digit (clippy unreadable_literal)."""
    text = repr(float(v))
    mant, _, exp = text.partition("e")
    whole, _, frac = mant.partition(".")
    if len(frac) > 3:
        frac = "_".join(frac[i : i + 3] for i in range(0, len(frac), 3))
    return whole + "." + frac + ("e" + exp if exp else "")


def emit(lines: object, fam: object) -> object:
    """Oracle helper `emit`."""
    name, ivs, tail = fam
    tcoefs, tworst = (tail[1], tail[2]) if tail else (None, mp.mpf(0))
    upper = name.upper()
    count = len(ivs)
    nf = len(ivs[0][2])
    lines.append(f"/// Edges of the {name} intervals; the last edge starts the tail.")
    lines.append(f"pub(crate) const {upper}_EDGES: [f64; {count + 1}] = [")
    edges = [i[0] for i in ivs] + [ivs[-1][1]]
    lines.append("    " + ", ".join(fmt(e) for e in edges) + ",")
    lines.append("];")
    for j in range(nf):
        lines.append(f"/// Chebyshev series {j} of the {name} intervals (a row per interval).")
        lines.append(f"pub(crate) const {upper}_C{j}: [&[f64]; {count}] = [")
        for _a, _b, coefs, _w in ivs:
            lines.append("    &[" + ", ".join(fmt(c) for c in coefs[j]) + "],")
        lines.append("];")
        if tcoefs:
            lines.append(f"/// Chebyshev series {j} of the {name} tail.")
            lines.append(
                f"pub(crate) const {upper}_T{j}: &[f64] = &["
                + ", ".join(fmt(c) for c in tcoefs[j])
                + "];"
            )
    return max([i[3] for i in ivs] + [tworst])


def main() -> None:
    """Oracle helper `main`."""
    fres = family("fresnel", fresnel_h, 2, [1, 1.4, 2, 2.8, 4, 6], (4, 6))
    trig = family("trig", trig_h, 2, [1, 1.5, 2.2, 3.3, 5, 7.5, 11, 16, 24, 35, 50], (2, 50))
    small = family("fsmall", fresnel_direct, 2, [0, 0.5, 1], None)
    ei = family("ei", ei_h, 1, [4, 6, 9, 13, 19, 28, 45], (1, 45))
    lines = [
        "//! Chebyshev fits of the auxiliary functions, written by",
        "//! `tools/oracle/gen_fresnel_trig.py`. Do not edit.",
        "//! (mpmath, 70 digits). An interval series uses `t = (2x - a - b)/(b - a)`;",
        "//! a tail series is in `t = 2 u / u_max - 1` with `u = x^-4` (Fresnel), `x^-2` (trig)",
        "//! or `x^-1` (Ei).",
        "",
    ]
    for fam in (fres, trig, ei, small):
        w = emit(lines, fam)
        print(
            fam[0],
            "worst",
            float(w),
            "degrees",
            [len(i[2][0]) - 1 for i in fam[1]],
            len(fam[2][1][0]) - 1 if fam[2] else 0,
        )
    (ROOT / "src/fresnel_trig_consts.rs").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
