"""Write the reference tables of the Faddeeva, complex error function and Voigt rows (mpmath).

Run: python3 tools/oracle/gen_faddeeva.py --date YYYY-MM-DD. The generator shares no code with the
crate. Route O: mpmath at 60 digits (w(z) = exp(-z^2) erfc(-i z); the Voigt derivatives by mpmath
numeric differentiation of the profile, not by a formula of the crate). The area of the Voigt
profile is checked here by a separate mpmath integral of the profile.
"""

import argparse
import itertools
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
DPS = 60

W_X = (0.0, 1e-8, 0.01, 0.1, 0.3, 0.299999, 0.6, 1.0, 2.0, 3.3, 5.0, 6.5, 7.9, 8.1)
W_X += (10.0, 20.0, 50.0, 1e5, 1e10)
W_Y = (0.0, 1e-300, 1e-12, 1e-6, 0.01, 0.1, 0.29, 0.5, 0.99, 1.0, 2.0, 5.0, 10.0, 30.0)
W_LOW = (
    (0.0, -0.1),
    (1.0, -1e-12),
    (-3.0, -1.0),
    (0.5, -5.0),
    (2.0, -10.0),
    (0.0, -26.0),
    (10.0, -20.0),
    (0.0, -30.0),
    (1.0, -40.0),
)
E_Z = (
    (0.0, 0.0),
    (0.1, 0.0),
    (0.5, 0.5),
    (1.0, 0.0),
    (1.0, 1.0),
    (1.45, 1.88),
    (3.0, -2.0),
    (-2.0, 0.7),
    (0.0, 3.0),
    (0.0, 20.0),
    (0.0, 30.0),
    (5.0, 1e-9),
    (8.0, 8.0),
    (-0.9, 0.0),
    (10.0, 0.0),
    (1e-9, 1e-9),
)
V_X = (0.0, 0.1, 0.5, 1.0, 3.0, 10.0, -2.0, 100.0)
V_S = (0.0, 1e-5, 1e-3, 0.1, 1.0, 10.0)
V_G = (0.0, 1e-6, 0.01, 0.5, 1.0, 10.0, 1e4)
NAMES = (
    "faddeeva_w",
    "erf_complex",
    "erfc_complex",
    "erfi_complex",
    "voigt_profile",
    "voigt_profile_dx",
    "voigt_profile_dsigma",
    "voigt_profile_dgamma",
)
SD = "0.01"  # the relative standard deviation of the _u rows (x: absolute)
OVERFLOW = 709.78
SMALL = 1e-290


def w_ref(z: mp.mpf | mp.mpc) -> mp.mpf | mp.mpc:
    """Return the Faddeeva function from its definition."""
    return mp.exp(-z * z) * mp.erfc(-1j * z)


def erf_ref(z: mp.mpf | mp.mpc, kind: str) -> mp.mpf | mp.mpc:
    """Return erf, erfc or erfi of a complex argument."""
    if kind == "erf_complex":
        return mp.erf(z)
    if kind == "erfc_complex":
        return mp.erfc(z)
    return -1j * mp.erf(1j * z)


def v_ref(x: mp.mpf | mp.mpc, s: mp.mpf | mp.mpc, g: mp.mpf | mp.mpc) -> mp.mpf | mp.mpc:
    """Return the profile; sigma = 0 is the Lorentz profile and gamma = 0 the Gaussian."""
    if s == 0:
        return g / (mp.pi * (x * x + g * g))
    if g == 0:
        return mp.exp(-x * x / (2 * s * s)) / (s * mp.sqrt(2 * mp.pi))
    z = mp.mpc(x, g) / (s * mp.sqrt(2))
    return mp.re(w_ref(z)) / (s * mp.sqrt(2 * mp.pi))


def v_deriv(
    name: str, x: mp.mpf | mp.mpc, s: mp.mpf | mp.mpc, g: mp.mpf | mp.mpc
) -> mp.mpf | mp.mpc:
    """Return a derivative of the profile by numeric differentiation of v_ref."""
    if name == "voigt_profile_dx":
        return mp.diff(lambda t: v_ref(t, s, g), x)
    if name == "voigt_profile_dsigma":
        if s == 0:
            return mp.mpf(0)  # the profile is even in sigma
        return mp.diff(lambda t: v_ref(x, t, g), s)
    if g == 0:
        return mp.diff(lambda t: v_ref(x, s, t), g, direction=1)
    return mp.diff(lambda t: v_ref(x, s, t), g)


def rnd(v: mp.mpf | mp.mpc, t: type) -> float:
    """Round v to the type t (float32 or float64)."""
    return float(t(float(v)))


def fmt(v: mp.mpf | mp.mpc) -> str:
    """Write a number with all digits."""
    return repr(float(v))


def check_area() -> None:
    """Check that the area of the profile is 1 by a separate mpmath integral."""
    with mp.workdps(20):
        top = mp.mpf(10) ** 4  # beyond top the profile is g / (pi x^2) up to a relative 1e-7
        for sigma, gamma in ((1, 1), (0.1, 2), (3, 0.01)):
            s, g = mp.mpf(sigma), mp.mpf(gamma)
            points = [0, s, 10 * s, 10 * s + 10 * g, 100, top]
            half = mp.quad(lambda x, s=s, g=g: v_ref(x, s, g), points) + g / (mp.pi * top)
            if abs(2 * half - 1) > mp.mpf(10) ** -6:
                msg = f"area of the profile for sigma {sigma}, gamma {gamma}: {2 * half}"
                raise ValueError(msg)


def row(name: str, args: list[float], vals: list[float], scale: float) -> list[str]:
    """Return one table row."""
    a = [fmt(v) for v in args] + ["-"] * (3 - len(args))
    o = [fmt(v) for v in vals] + ["-"] * (2 - len(vals))
    return [name, *a, "-", *o, fmt(scale), "64"]


def w_rows(t: type, big: float) -> list[list[str]]:
    """Return the rows of faddeeva_w."""
    out = []
    pts = list(itertools.product(W_X, W_Y)) + list(W_LOW)
    pts += list(itertools.product([-x for x in W_X[1:]], (0.1, 1.0)))
    for px, py in pts:
        x, y = rnd(px, t), rnd(py, t)
        w = w_ref(mp.mpc(x, y))
        if (y < 0 and y * y - x * x > OVERFLOW) or abs(w) > big:
            out.append(["faddeeva_w", fmt(x), fmt(y), "-", "NoValue", "-", "-", "1", "64"])
        elif abs(w) >= SMALL:
            out.append(row("faddeeva_w", [x, y], [w.real, w.imag], abs(w)))
    return out


def erf_rows(t: type, big: float) -> list[list[str]]:
    """Return the rows of the complex error functions."""
    out = []
    for name in NAMES[1:4]:
        for px, py in E_Z:
            x, y = rnd(px, t), rnd(py, t)
            e = erf_ref(mp.mpc(x, y), name)
            if abs(e) > big:
                out.append([name, fmt(x), fmt(y), "-", "NoValue", "-", "-", "1", "64"])
            else:
                out.append(row(name, [x, y], [e.real, e.imag], max(1, abs(e))))
    return out


def voigt_rows(t: type, big: float, tiny: float) -> list[list[str]]:
    """Return the rows of the profile, its derivatives and the _u form."""
    out = []
    for px, ps, pg in itertools.product(V_X, V_S, V_G):
        x, s, g = rnd(px, t), rnd(ps, t), rnd(pg, t)
        if s == g == 0:
            continue
        mx, ms, mg = mp.mpf(x), mp.mpf(s), mp.mpf(g)
        v0 = v_ref(mx, ms, mg)
        ds = {n: v_deriv(n, mx, ms, mg) for n in NAMES[5:]}
        # the condition of the profile: |V| + |x V_x| + |sigma V_sigma| + |gamma V_gamma|
        cond = (
            abs(v0)
            + abs(mx * ds["voigt_profile_dx"])
            + abs(ms * ds["voigt_profile_dsigma"])
            + abs(mg * ds["voigt_profile_dgamma"])
        )
        rho = max(abs(mx), ms, mg)
        scales = {}
        for name in NAMES[4:]:
            if name == "voigt_profile":
                o, scale = v0, cond
            else:
                o = ds[name]
                length = ms if (name == "voigt_profile_dsigma" and s > 0) else rho
                scale = abs(o) + cond / length
            if ms > 0 and mg <= ms:  # Gaussian-dominated: exp(-Re z^2) has condition Re z^2
                scale *= 1 + max(0, (mx * mx - mg * mg) / (2 * ms * ms))
            if abs(o) < tiny or abs(o) > big or scale == 0:
                continue
            out.append(row(name, [x, s, g], [o], scale))
            scales[name] = scale
        if all(n in scales for n in NAMES[5:]):
            # voigt_profile_u: standard deviations SD, SD sigma and SD gamma, not correlated
            sd = [mp.mpf(SD), mp.mpf(SD) * ms, mp.mpf(SD) * mg]
            o = mp.sqrt(sum((ds[n] * d) ** 2 for n, d in zip(NAMES[5:], sd, strict=True)))
            sc = mp.sqrt(sum((scales[n] * d) ** 2 for n, d in zip(NAMES[5:], sd, strict=True)))
            if o > 1e3 * tiny**0.5 and sc > 0:  # the variance must not underflow in the type
                out.append(row("voigt_profile_u", [x, s, g], [o], sc))
    return out


def main() -> None:
    """Run the generator at the working precision."""
    with mp.workdps(DPS):
        write_tables()


def write_tables() -> None:
    """Write the f64 and f32 tables."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    check_area()
    versions = (platform.python_version(), mp.__version__, np.__version__, scipy.__version__)
    header = [
        f"# generator: gen_faddeeva.py version 1; date {date}",
        "# Python {}; mpmath {}; numpy {}; scipy {}; precision 60 digits".format(*versions),
        "# O: mpmath exp(-z^2) erfc(-i z) for w; mp.erf and mp.erfc for the complex error",
        "# functions; Voigt: Re w, and mp.diff for the derivatives",
        "# inputs of the f32 file are rounded to f32; the oracle is computed at the rounded inputs",
        "# the area of the profile is 1: checked by a separate mpmath integral at generation",
        "# columns: function a1 a2 a3 (arguments; '-' none) error (- or NoValue) o1 o2",
        "# (Re and Im, or the value in o1; the std_dev for voigt_profile_u) scale k",
        "# Gaussian-dominated rows (gamma <= sigma > 0): scale is multiplied by",
        "# 1 + max(0, (x^2 - gamma^2) / (2 sigma^2))",
        "# bound: |y - o| <= k eps scale; scale = |w| (w), max(1, |erf|) (erf family),",
        "# |V| + |x V_x| + |sigma V_sigma| + |gamma V_gamma| (profile),",
        "# |dV| + that / max(|x|, sigma, gamma) (derivatives; sigma for dsigma when sigma > 0)",
        "# voigt_profile_u: std_dev of x is 0.01, of sigma 0.01 sigma, of gamma 0.01 gamma",
        "function\ta1\ta2\ta3\terror\to1\to2\tscale\tk",
    ]
    folder = ROOT / "tests/data/faddeeva"
    folder.mkdir(parents=True, exist_ok=True)
    for suffix, t in (("", np.float64), ("_f32", np.float32)):
        big, tiny = float(np.finfo(t).max), float(np.finfo(t).tiny)
        rows = w_rows(t, big) + erf_rows(t, big) + voigt_rows(t, big, tiny)
        text = "\n".join([*header, *("\t".join(r) for r in rows)]) + "\n"
        (folder / f"faddeeva{suffix}.tsv").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
