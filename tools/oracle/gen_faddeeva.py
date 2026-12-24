"""Write the reference tables of the Faddeeva, complex error function and Voigt rows (mpmath).

Run: python3 tools/oracle/gen_faddeeva.py --date YYYY-MM-DD. The generator shares no code with the crate.
Route O: mpmath at 50 digits (w(z) = exp(-z^2) erfc(-i z); the Voigt derivatives by mpmath numeric
differentiation of the profile, not by a formula of the crate).
The area of the Voigt profile is checked here by a separate mpmath integral of the profile written as
the convolution of a Gaussian and a Lorentz profile (not through w).
"""

import argparse
import itertools
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
mp.mp.dps = 50

W_X = [0.0, 1e-8, 0.01, 0.1, 0.3, 0.299999, 0.6, 1.0, 2.0, 3.3, 5.0, 6.5, 7.9, 8.1, 10.0, 20.0, 50.0, 1e5, 1e10]
W_Y = [0.0, 1e-300, 1e-12, 1e-6, 0.01, 0.1, 0.29, 0.5, 0.99, 1.0, 2.0, 5.0, 10.0, 30.0]
W_LOW = [(0.0, -0.1), (1.0, -1e-12), (-3.0, -1.0), (0.5, -5.0), (2.0, -10.0), (0.0, -26.0), (10.0, -20.0),
         (0.0, -30.0), (1.0, -40.0)]
E_Z = [(0.0, 0.0), (0.1, 0.0), (0.5, 0.5), (1.0, 0.0), (1.0, 1.0), (1.45, 1.88), (3.0, -2.0), (-2.0, 0.7),
       (0.0, 3.0), (0.0, 20.0), (0.0, 30.0), (5.0, 1e-9), (8.0, 8.0), (-0.9, 0.0), (10.0, 0.0), (1e-9, 1e-9)]
V_X = [0.0, 0.1, 0.5, 1.0, 3.0, 10.0, -2.0, 100.0]
V_S = [0.0, 1e-30, 1e-3, 0.1, 1.0, 10.0]
V_G = [0.0, 1e-6, 0.01, 0.5, 1.0, 10.0, 1e4]
NAMES = ["faddeeva_w", "erf_complex", "erfc_complex", "erfi_complex", "voigt_profile", "voigt_profile_dx",
         "voigt_profile_dsigma", "voigt_profile_dgamma"]


def w_ref(z):
    return mp.exp(-z * z) * mp.erfc(-1j * z)


def erf_ref(z, kind):
    if kind == "erf_complex":
        return mp.erf(z)
    if kind == "erfc_complex":
        return mp.erfc(z)
    return -1j * mp.erf(1j * z)


def v_ref(x, s, g):
    """The profile; sigma = 0: Lorentz; gamma = 0: Gaussian."""
    if s == 0:
        return g / (mp.pi * (x * x + g * g))
    if g == 0:
        return mp.exp(-x * x / (2 * s * s)) / (s * mp.sqrt(2 * mp.pi))
    z = mp.mpc(x, g) / (s * mp.sqrt(2))
    return mp.re(w_ref(z)) / (s * mp.sqrt(2 * mp.pi))


def v_deriv(name, x, s, g):
    """A derivative of the profile by numeric differentiation of v_ref."""
    if name == "voigt_profile_dx":
        return mp.diff(lambda t: v_ref(t, s, g), x)
    if name == "voigt_profile_dsigma":
        if s == 0:
            return mp.mpf(0)  # the profile is even in sigma
        return mp.diff(lambda t: v_ref(x, t, g), s)
    if g == 0:
        return mp.diff(lambda t: v_ref(x, s, t), g, direction=1)
    return mp.diff(lambda t: v_ref(x, s, t), g)


def rnd(v, t):
    return float(t(float(v)))


def fmt(v):
    return repr(float(v))


def check_area():
    """The area of the profile is 1: the convolution integral of a Gaussian and a Lorentz profile."""
    mp.mp.dps = 20
    for s, g in [(1, 1), (0.1, 2), (3, 0.01)]:
        s, g = mp.mpf(s), mp.mpf(g)

        def v(x):
            return mp.quad(
                lambda u: mp.exp(-u * u / (2 * s * s)) / (s * mp.sqrt(2 * mp.pi)) * g / (mp.pi * ((x - u) ** 2 + g * g)),
                [-mp.inf, -5 * s, 0, 5 * s, mp.inf],
            )

        # the Lorentz tails make the outer integral slow; integrate the tail by the 1/x^2 law
        lim = mp.mpf(10) ** 4
        inner = mp.quad(v, [-lim, -20, -3, 0, 3, 20, lim])
        tail = 2 * g / mp.pi * (1 / lim)  # both tails of g / (pi x^2)
        assert abs(inner + tail - 1) < mp.mpf(10) ** -4, (s, g, inner + tail)
    mp.mp.dps = 50


def rows_for(t, tmax):
    out = []
    big = mp.mpf(tmax)

    def emit(name, args, vals, scale):
        a = [fmt(v) for v in args] + ["-"] * (3 - len(args))
        o = [fmt(v) for v in vals] + ["-"] * (2 - len(vals))
        out.append([name, *a, "-", *o, fmt(scale), "64"])

    pts = [(x, y) for x, y in itertools.product(W_X, W_Y)] + W_LOW
    pts += [(-x, y) for x, y in itertools.product(W_X[1:], [0.1, 1.0])]
    for x, y in pts:
        x, y = rnd(x, t), rnd(y, t)
        z = mp.mpc(x, y)
        if y < 0 and y * y - x * x > 709.78:
            out.append(["faddeeva_w", fmt(x), fmt(y), "-", "NoValue", "-", "-", "1", "64"])
            continue
        w = w_ref(z)
        if abs(w) > big:
            out.append(["faddeeva_w", fmt(x), fmt(y), "-", "NoValue", "-", "-", "1", "64"])
            continue
        if abs(w) < 1e-290:
            continue
        emit("faddeeva_w", [x, y], [w.real, w.imag], abs(w))
    for name in NAMES[1:4]:
        for x, y in E_Z:
            x, y = rnd(x, t), rnd(y, t)
            e = erf_ref(mp.mpc(x, y), name)
            if abs(e) > big:
                out.append([name, fmt(x), fmt(y), "-", "NoValue", "-", "-", "1", "64"])
                continue
            emit(name, [x, y], [e.real, e.imag], max(1, abs(e)))
    for x, s, g in itertools.product(V_X, V_S, V_G):
        x, s, g = rnd(x, t), rnd(s, t), rnd(g, t)
        if s == 0 and g == 0:
            continue
        v0 = v_ref(mp.mpf(x), mp.mpf(s), mp.mpf(g))
        for name in NAMES[4:]:
            if name == "voigt_profile":
                o, scale = v0, abs(v0)
            else:
                o = v_deriv(name, mp.mpf(x), mp.mpf(s), mp.mpf(g))
                scale = abs(o) + (abs(v0) / s if s > 0 and name == "voigt_profile_dsigma" else 0)
            if abs(o) < 1e-290 or abs(o) > big or scale == 0:
                continue
            emit(name, [x, s, g], [o], scale)
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    check_area()
    header = [
        f"# generator: gen_faddeeva.py version 1; date {date}",
        f"# Python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; precision 50 digits",
        "# O: mpmath exp(-z^2) erfc(-i z) for w; mp.erf/erfc for the complex error functions; Voigt: Re w, and mp.diff for the derivatives",
        "# inputs of the f32 file are rounded to f32 and the oracle is computed at the rounded inputs",
        "# the area of the profile is 1: checked by a separate mpmath convolution integral at generation",
        "# columns: function a1 a2 a3 (arguments; '-' none) error (- or NoValue) o1 o2 (Re/Im, or the value in o1) scale k",
        "# bound: |y - o| <= k eps scale; scale = |w| (w), max(1, |erf|) (erf family), |V| (profile), |dV| + |V|/sigma (dsigma)",
        "function\ta1\ta2\ta3\terror\to1\to2\tscale\tk",
    ]
    folder = ROOT / "tests/data/faddeeva"
    folder.mkdir(parents=True, exist_ok=True)
    for suffix, t in (("", np.float64), ("_f32", np.float32)):
        rows = rows_for(t, float(np.finfo(t).max))
        text = "\n".join([*header, *("\t".join(r) for r in rows)]) + "\n"
        (folder / f"faddeeva{suffix}.tsv").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
