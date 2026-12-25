"""Write the tables of the complex zeta row (mpmath, exact arithmetic).

Run: python3 tools/oracle/gen_zeta_complex.py --date YYYY-MM-DD. The generator shares no code with
the crate. It writes
  src/zeta_complex/consts.rs                     method constants: Euler-Maclaurin coefficients
                                                 B_2k/(2k)!, the Stieltjes table and the Taylor
                                                 coefficients of the Riemann-Siegel function Psi
                                                 (formal power series division, no quotient);
  tests/data/zeta_complex/zeta_complex.tsv       reference rows (mpmath at 50 digits).
Conrey characters are computed here from the definition with exact fractions.
"""

import argparse
import itertools
import math
import pathlib
import platform
from fractions import Fraction
from typing import Any

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
mp.workprec(175).__enter__()  # about 52 decimal digits

EM_TERMS = 14


def rs(x: float) -> str:
    """Shortest round-trip text of a float, with digit separators (clippy unreadable_literal)."""
    text = repr(x)
    sign = "-" if text.startswith("-") else ""
    text = text.lstrip("-")
    mant, _, exp = text.partition("e")
    whole, _, frac = mant.partition(".")
    whole = "_".join(reversed([whole[::-1][i : i + 3][::-1] for i in range(0, len(whole), 3)]))
    frac = "_".join(frac[i : i + 3] for i in range(0, len(frac), 3))
    return sign + whole + "." + (frac or "0") + ("e" + exp if exp else "")


def psi_coefficients() -> list[float]:
    """Taylor coefficients in u = p - 1/2 of Psi(p) = cos(2 pi (p^2 - p - 1/16)) / cos(2 pi p)."""
    with mp.workdps(250):
        j_max = 45
        n_len = 4 * j_max + 4
        two_pi = 2 * mp.pi
        num = [mp.mpf(0)] * n_len
        c5, s5 = mp.cos(5 * mp.pi / 8), mp.sin(5 * mp.pi / 8)
        for j in range(j_max):
            if 4 * j < n_len:
                num[4 * j] += c5 * (-1) ** j * two_pi ** (2 * j) / mp.factorial(2 * j)
            if 4 * j + 2 < n_len:
                num[4 * j + 2] += s5 * (-1) ** j * two_pi ** (2 * j + 1) / mp.factorial(2 * j + 1)
        den = [mp.mpf(0)] * n_len
        for j in range(n_len // 2):
            if 2 * j < n_len:
                den[2 * j] = (-1) ** j * two_pi ** (2 * j) / mp.factorial(2 * j)
        quo = [mp.mpf(0)] * n_len
        for n in range(n_len):
            acc = num[n] - sum(den[k] * quo[n - k] for k in range(1, n + 1))
            quo[n] = acc / den[0]
        coef = [-q for q in quo]  # the denominator cos(2 pi p) = -cos(2 pi u)
        # keep the terms that matter on |u| <= 1/2
        last = max(n for n in range(n_len) if abs(coef[n]) * mp.mpf("0.5") ** n > mp.mpf(10) ** -20)
        last += 2
        for p in (mp.mpf("0.1"), mp.mpf("0.37"), mp.mpf("0.5"), mp.mpf("0.9"), mp.mpf(0)):
            exact = mp.cos(2 * mp.pi * (p * p - p - mp.mpf(1) / 16)) / mp.cos(2 * mp.pi * p)
            u = p - mp.mpf(1) / 2
            series = sum(coef[n] * u**n for n in range(last + 1))
            assert abs(series - exact) < mp.mpf(10) ** -19, (p, series, exact)
        return [float(coef[n]) for n in range(last + 1)]


def write_consts() -> None:
    """Write src/zeta_complex/consts.rs."""
    out = [
        (
            "// Method constants of the complex zeta row. "
            "Made by tools/oracle/gen_zeta_complex.py; do not edit."
        ),
        "",
    ]
    with mp.workdps(60):
        em = [float(mp.bernoulli(2 * k) / mp.factorial(2 * k)) for k in range(1, EM_TERMS + 1)]
        st = [float(mp.stieltjes(k)) for k in range(21)]
    out.extend(
        (
            "/// `B_2k / (2k)!` for `k = 1..=14` (Euler-Maclaurin).",
            f"pub(crate) const EM_C: [f64; {EM_TERMS}] = [",
        )
    )
    out += [f"    {rs(v)}," for v in em]
    out += ["];", "", "/// The Stieltjes constants `gamma_0 ..= gamma_20`."]
    out.append("pub(crate) const STIELTJES: [f64; 21] = [")
    out += [f"    {rs(v)}," for v in st]
    out += ["];", ""]
    with mp.workdps(60):
        stir = [float(mp.bernoulli(2 * k) / (2 * k * (2 * k - 1))) for k in range(1, 8)]
    out += [
        "/// `B_2k / (2k (2k - 1))` for `k = 1..=7` (Stirling series of ln Gamma).",
        "pub(crate) const STIRLING: [f64; 7] = [",
    ]
    out += [f"    {rs(v)}," for v in stir]
    out += ["];", ""]
    psi = psi_coefficients()
    out.extend(
        (
            "/// Taylor coefficients of `Psi(p)` in `u = p - 1/2`, from `u^0` up (odd ones are 0).",
            f"pub(crate) const PSI: [f64; {len(psi)}] = [",
        )
    )
    out += [f"    {rs(v)}," for v in psi]
    out.append("];")
    (ROOT / "src" / "zeta_complex" / "consts.rs").write_text(
        "\n".join(out) + "\n", encoding="utf-8"
    )


# ---------------------------------------------------------------- Conrey characters (exact)
def factor(q: int) -> list[tuple[int, int]]:
    """Prime factorisation of q as (p, e)."""
    res, p = [], 2
    while q > 1:
        if q % p == 0:
            e = 0
            while q % p == 0:
                q //= p
                e += 1
            res.append((p, e))
        p += 1
    return res


def split2(x: int, e: int) -> tuple[int, int]:
    """Return (eps, a) with x = eps * 5^a modulo 2^e."""
    pe = 2**e
    for eps in (1, -1):
        y = eps * x % pe
        v = 1
        for a in range(2 ** (e - 2)):
            if v == y:
                return eps, a
            v = v * 5 % pe
    raise ValueError


def conrey_phase(q: int, n: int, m: int) -> Fraction | None:
    """Return the phase (in turns) of chi_q(m, n), or None when gcd(m, q) > 1."""
    if math.gcd(m, q) != 1:
        return None
    total = Fraction(0)
    for p, e in factor(q):
        pe = p**e
        mi, ni = m % pe, n % pe
        if p == 2:
            if e == 1:
                continue
            if e == 2:
                total += Fraction(1, 2) if (mi == ni == 3) else 0
                continue

            ea, a = split2(mi, e)
            eb, b = split2(ni, e)
            total += Fraction((1 - ea) * (1 - eb), 8) + Fraction(a * b, 2 ** (e - 2))
        else:
            phi = pe // p * (p - 1)
            g = next(
                g
                for g in range(2, pe)
                if math.gcd(g, p) == 1
                and all(
                    pow(g, phi // r, p * p if e > 1 else p) != 1
                    for r in {f for f, _ in factor(p - 1)} | ({p} if e > 1 else set())
                )
                and (pow(g, p - 1, p * p) != 1 or e == 1)
            )
            tab, v = {}, 1
            for k in range(phi):
                tab[v] = k
                v = v * g % pe
            total += Fraction(tab[mi] * tab[ni] % phi, phi)
    return total % 1


def char_values(q: int, n: int) -> list[Any]:
    """chi(1..q) as mpmath numbers."""
    res = []
    for m in range(1, q + 1):
        ph = conrey_phase(q, n, m)
        res.append(
            mp.mpc(0) if ph is None else mp.expjpi(2 * mp.mpf(ph.numerator) / ph.denominator)
        )
    return res


def char_props(q: int, n: int) -> tuple[int, int, int, int]:
    """order, conductor, is_even, is_principal from the definition."""
    phases = {m: conrey_phase(q, n, m) for m in range(1, q + 1) if math.gcd(m, q) == 1}
    order = 1
    for ph in phases.values():
        assert ph is not None
        order = math.lcm(order, ph.denominator)
    cond = next(
        d
        for d in range(1, q + 1)
        if q % d == 0 and all(ph == 0 for m, ph in phases.items() if m % d == 1 % d)
    )
    even = int(phases[q - 1] == 0) if q > 1 else 1
    return order, cond, even, int(n % q == 1 % q)


CHARS = [
    (1, 1),
    (3, 2),
    (4, 3),
    (5, 2),
    (5, 4),
    (5, 3),
    (7, 3),
    (7, 6),
    (8, 3),
    (8, 5),
    (8, 7),
    (9, 2),
    (9, 8),
    (15, 2),
    (15, 4),
    (16, 3),
    (16, 15),
    (24, 5),
    (24, 7),
    (32, 3),
    (35, 2),
    (63, 5),
    (45, 2),
    (100, 3),
    (13, 2),
    (12, 5),
    (20, 3),
    (21, 2),
]
SIG = (-5.5, -1.0, -0.5, 0.0, 0.25, 0.5, 0.75, 1.5, 2.0, 5.0, 20.0)
TIM = (0.0, 0.1, 1.0, 14.1347, 50.0, 100.0, 500.0, 1000.0, 5000.0, 10000.0)
ZERO_BASE = (
    list(range(1, 61))
    + list(range(120, 140))
    + [
        200,
        250,
        300,
        400,
        500,
        631,
        700,
        1000,
        1500,
        2000,
        2500,
        3000,
        3500,
        4000,
        4500,
        5000,
        5500,
        6000,
        6500,
        7000,
        7005,
        7500,
        8000,
        8500,
        9000,
        9500,
        9999,
        10000,
    ]
)
ZERO_N = sorted(
    ZERO_BASE + [x for x in range(10, 600, 3) if x not in ZERO_BASE][: 200 - len(ZERO_BASE)]
)


def fmt(v: float) -> str:
    """Return a 25-digit decimal text of a real."""
    return str(mp.nstr(v, 25))


HARDY_T = (0.5, 5.0, 14.134725, 14.2, 21.0, 40.0, 100.0, 200.5, 500.5, 1000.5, 2000.0, 5000.25)
HARDY_T += (10000.0, 20000.5, 50000.0, 100000.25, 300000.0, 1e6)
GRAM_N = (-1, 0, 1, 2, 10, 100, 126, 127, 1000, 5000, 9999, 10000, 10001)
L_ARGS = (
    mp.mpc(2, 0),
    mp.mpc(0.5, 14.1347),
    mp.mpc(0.5, 0),
    mp.mpc(3, -5),
    mp.mpc(1, 0),
    mp.mpc(0.5, 100),
)


def function_rows() -> list[tuple]:
    """Return the rows of the zeta, Hurwitz, theta, Z, Gram, zero and Stieltjes tables."""
    rows = []
    for sg, t in itertools.product(SIG, TIM):
        if sg == 1.0 and t == 0.0:
            continue
        z = mp.zeta(mp.mpc(sg, t))
        rows.append(("zeta_complex", sg, t, 0, 0, z.real, z.imag))
    for sg, t, a in itertools.product(
        (0.0, 0.5, 1.5, 3.0, 10.0), (0.0, 1.0, 30.0, 300.0, 2000.0), (0.1, 0.5, 1.0, 2.5, 17.3)
    ):
        z = mp.zeta(mp.mpc(sg, t), mp.mpf(a))
        rows.append(("hurwitz_zeta_complex", sg, t, a, 0, z.real, z.imag))
    rows.extend(
        ("riemann_siegel_theta", t, 0, 0, 0, mp.siegeltheta(t), 0)
        for t in (0.5, 5.0, 14.13, 40.0, 50.0, 100.0, 1000.0, 10000.0, 1e5, 1e6)
    )
    rows.extend(("hardy_z", t, 0, 0, 0, mp.siegelz(t), 0) for t in HARDY_T)
    rows.extend(("gram_point", n, 0, 0, 0, mp.grampoint(n), 0) for n in GRAM_N)
    rows.extend(("zeta_zero", n, 0, 0, 0, mp.zetazero(n).imag, 0) for n in ZERO_N)
    rows.extend(("stieltjes_gamma", k, 0, 0, 0, mp.stieltjes(k), 0) for k in range(21))
    return rows


def character_rows() -> list[tuple]:
    """Return the rows of the character values, properties and L-function tables."""
    rows = []
    for q, n in CHARS:
        vals = char_values(q, n)
        for m in sorted({1, 2, 3, q - 1 if q > 1 else 1, q, q + 2, 7, 11}):
            v = mp.mpc(0) if math.gcd(m, q) != 1 else vals[(m - 1) % q]
            rows.append(("dirichlet_value", q, n, m, 0, v.real, v.imag))
        order, cond, even, princ = char_props(q, n)
        rows.append(("dirichlet_props", q, n, order, cond, even, princ))
        for s in L_ARGS:
            if s == 1 and princ:
                continue
            if s == 1:
                l_val = -sum(vals[a - 1] * mp.digamma(mp.mpf(a) / q) for a in range(1, q + 1)) / q
            else:
                l_val = mp.dirichlet(s, [vals[-1], *vals[:-1]]) if q > 1 else mp.zeta(s)
            rows.append(("dirichlet_l", q, n, float(s.real), float(s.imag), l_val.real, l_val.imag))
    return rows


def write_data(date: str) -> None:
    """Write the two tables under tests/data/zeta_complex/."""
    chars = character_rows()
    rows = function_rows() + [r for r in chars if r[0] == "dirichlet_l"]
    chars = [r for r in chars if r[0] != "dirichlet_l"]
    head = (
        "# generator: tools/oracle/gen_zeta_complex.py 1 "
        f"python {platform.python_version()} mpmath "
        f"{mp.__version__} date {date} precision 50 digits"
    )
    for fname, table in (("zeta_complex.tsv", rows), ("dirichlet_characters.tsv", chars)):
        lines = [head, "function\ta\tb\tc\td\tre\tim"]
        for r in table:
            cells = [str(x) if isinstance(x, int) else repr(x) for x in r[1:5]]
            lines.append("\t".join([r[0], *cells, fmt(mp.mpf(r[5])), fmt(mp.mpf(r[6]))]))
        out = ROOT / "tests" / "data" / "zeta_complex" / fname
        out.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Entry point."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    write_consts()
    write_data(args.date)


if __name__ == "__main__":
    main()
