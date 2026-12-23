"""Reference derivatives for the part 3 uncertain forms.

Covers incomplete gamma, gamma inverses, the polygamma family and Struve.

Imported by tools/oracle/uncertain_reference.py. Every function here is written from its
defining formula with mpmath; none uses the Rust code. A row holds `a|b|...` for the inputs and
`d1|d2|...` for the partial derivatives, with `-` for an input that is a whole number and stays
exact (the order n of polygamma).
"""

from collections.abc import Callable

from mpmath import mp, mpf


def gamma_p(a: mpf, x: mpf) -> mpf:
    """Regularized lower incomplete gamma."""
    return mp.gammainc(a, 0, x, regularized=True)


def gamma_q(a: mpf, x: mpf) -> mpf:
    """Regularized upper incomplete gamma."""
    return mp.gammainc(a, x, mp.inf, regularized=True)


def _root(f: Callable[[mpf], mpf], guess: mpf) -> mpf:
    return mp.findroot(
        f,
        (mpf(10) ** (-30), 10 * guess + 200),
        solver="illinois",
        tol=mpf(10) ** (-55),
        maxsteps=500,
    )


def gamma_p_inv(a: mpf, p: mpf) -> mpf:
    """Solve P(a, x) = p for x."""
    return _root(lambda x: gamma_p(a, x) - p, a)


def gamma_q_inv(a: mpf, q: mpf) -> mpf:
    """Solve Q(a, x) = q for x."""
    return _root(lambda x: gamma_q(a, x) - q, a)


def polygamma(n: mpf, x: mpf) -> mpf:
    """Polygamma function of whole order n."""
    return mp.polygamma(int(n), x)


def dilog(x: mpf) -> mpf:
    """Real dilogarithm."""
    return mp.polylog(2, x)


def struve_h(order: int) -> Callable[[mpf], mpf]:
    """Struve H of the given order."""
    return lambda x: mp.struveh(order, x)


def struve_l(order: int) -> Callable[[mpf], mpf]:
    """Return the modified Struve L function of the given order."""
    return lambda x: mp.struvel(order, x)


# name: (function, points, indexes of the inputs that carry a derivative)
Spec = tuple[Callable[..., mpf], list[tuple[float, ...]], tuple[int, ...]]

GAMMA_PTS = [(2.5, 1.5), (0.5, 0.2), (10.0, 14.0), (1.0, 3.0), (30.0, 25.0), (0.3, 6.0)]
INV_PTS = [(2.5, 0.3), (0.5, 0.7), (10.0, 0.2), (1.5, 0.9), (30.0, 0.5)]
X_PTS = [-2.5, -0.3, 0.4, 1.5, 8.0]
STRUVE_PTS = [(-3.0,), (-0.5,), (0.0,), (0.7,), (2.5,), (8.0,)]

SPECS: dict[str, Spec] = {
    "gamma_p": (gamma_p, GAMMA_PTS, (0, 1)),
    "gamma_q": (gamma_q, GAMMA_PTS, (0, 1)),
    "gamma_p_inv": (gamma_p_inv, INV_PTS, (0, 1)),
    "gamma_q_inv": (gamma_q_inv, INV_PTS, (0, 1)),
    "digamma": (mp.digamma, [(v,) for v in X_PTS], (0,)),
    "trigamma": (lambda x: mp.polygamma(1, x), [(v,) for v in X_PTS], (0,)),
    "polygamma": (
        polygamma,
        [(2.0, 1.5), (3.0, 0.7), (5.0, 4.0), (2.0, 10.0)],
        (1,),
    ),
    "hurwitz_zeta": (mp.zeta, [(2.5, 1.5), (1.2, 0.3), (5.0, 10.0), (10.0, 0.5)], (0, 1)),
    "zeta": (mp.zeta, [(v,) for v in (-3.5, -1.5, -0.5, 0.5, 1.2, 2.5, 5.0, 20.0)], (0,)),
    "zetac": (lambda s: mp.zeta(s) - 1, [(v,) for v in (-2.5, 0.5, 1.2, 2.5, 5.0, 20.0)], (0,)),
    "dilog": (dilog, [(v,) for v in (-3.0, -0.7, 0.0, 0.3, 0.8, 0.99)], (0,)),
    "dirichlet_eta": (
        mp.altzeta,
        [(v,) for v in (-3.0, -1.5, 0.5, 0.9999, 1.0, 1.001, 1.2, 2.5, 5.0)],
        (0,),
    ),
    "struve_h0": (struve_h(0), STRUVE_PTS, (0,)),
    "struve_h1": (struve_h(1), STRUVE_PTS, (0,)),
    "struve_l0": (struve_l(0), STRUVE_PTS, (0,)),
    "struve_l1": (struve_l(1), STRUVE_PTS, (0,)),
}


def rows() -> list[str]:
    """Return the tsv rows of part 3."""
    out = []
    for name, (f, points, live) in SPECS.items():
        for pt in points:
            args = [mpf(repr(v)) for v in pt]
            value = mp.nstr(f(*args), 40)
            derivs = []
            for i in range(len(pt)):
                if i not in live:
                    derivs.append("-")
                    continue
                order = tuple(1 if j == i else 0 for j in range(len(pt)))
                derivs.append(mp.nstr(mp.diff(f, tuple(args), order), 40))
            x = "|".join(repr(v) for v in pt)
            d = "|".join(derivs)
            forms = (name, name + "_u", name + "_propagate")
            out.extend(f"{form}\t{x}\t{value}\t{d}" for form in forms)
    return out
