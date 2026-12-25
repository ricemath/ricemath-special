"""Generate the oracle rows of src/stable.rs (mpmath only); run with python3 -I and --date YYYY-MM-DD.

Row: function, arguments (comma separated), expected values (comma separated) or ERR.
mpmath is the oracle only: no code of the crate is used. The arguments of the f32 table are
rounded to f32 first, then the expected value is computed from the rounded arguments.
"""

import argparse
import importlib
import math
import pathlib
import platform
import random
import struct

mp = importlib.import_module("mpmath")
HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parent.parent / "tests" / "data"
DPS = 1500  # 1500 digits: exact enough for 1 + e^-700 and cosm1(1e-300)
INF = math.inf


def f32(v: float) -> float:
    """Round to the nearest f32 (as a Python float); out of range gives inf."""
    try:
        return struct.unpack("f", struct.pack("f", v))[0]
    except OverflowError:
        return math.copysign(INF, v)


def grid(lo: float, hi: float, n: int, both: bool = True) -> list[float]:
    """Magnitudes 10**lo .. 10**hi (n of them), with both signs when asked."""
    mags = [10 ** (lo + (hi - lo) * i / (n - 1)) for i in range(n)]
    return mags + [-m for m in mags] if both else mags


def ev(name: str, a: list[float]):
    """The exact value as an mpf (or a pair), or None for an error row."""
    m = mp.mpf
    x = [m(v) for v in a]
    if name == "log1pexp":
        return mp.log(1 + mp.exp(x[0]))
    if name == "log1mexp":
        return None if x[0] > 0 else (-INF if x[0] == 0 else mp.log(1 - mp.exp(x[0])))
    if name == "logaddexp":
        return mp.log(mp.exp(x[0]) + mp.exp(x[1]))
    if name == "logsubexp":
        if x[0] < x[1]:
            return None
        return -INF if x[0] == x[1] else mp.log(mp.exp(x[0]) - mp.exp(x[1]))
    if name == "logsumexp":
        return mp.log(sum(mp.exp(v) for v in x))
    if name == "logit":
        if not 0 <= x[0] <= 1:
            return None
        return -INF if x[0] == 0 else INF if x[0] == 1 else mp.log(x[0] / (1 - x[0]))
    if name == "expit":
        return 1 / (1 + mp.exp(-x[0]))
    if name == "log_expit":
        return -mp.log(1 + mp.exp(-x[0]))
    if name == "xlogy":
        return 0 if x[0] == 0 else x[0] * mp.log(x[1])
    if name == "xlog1py":
        return 0 if x[0] == 0 else x[0] * mp.log(1 + x[1])
    if name == "entr":
        return -INF if x[0] < 0 else 0 if x[0] == 0 else -x[0] * mp.log(x[0])
    if name == "rel_entr":
        if x[0] > 0 and x[1] > 0:
            return x[0] * mp.log(x[0] / x[1])
        return 0 if x[0] == 0 and x[1] >= 0 else INF
    if name == "sinc":
        return 1 if x[0] == 0 else mp.sin(x[0]) / x[0]
    if name == "sinc_pi":
        return 1 if x[0] == 0 else mp.sinpi(x[0]) / (mp.pi * x[0])
    if name == "cosm1":
        return mp.cos(x[0]) - 1
    if name == "exprel":
        return 1 if x[0] == 0 else mp.expm1(x[0]) / x[0]
    if name == "powm1":
        if x[0] < 0 and x[1] != int(x[1]):
            return None
        return x[0] ** x[1] - 1
    if name == "sqrt1pm1":
        return None if x[0] < -1 else mp.sqrt(1 + x[0]) - 1
    if name == "log1pmx":
        return None if x[0] <= -1 else mp.log(1 + x[0]) - x[0]
    if name == "hypot3":
        return mp.sqrt(x[0] ** 2 + x[1] ** 2 + x[2] ** 2)
    msg = f"unknown function {name}"
    raise ValueError(msg)


def cases(rnd: random.Random) -> list[tuple[str, list[float]]]:
    """The argument lists: tiny, huge, both signs, around the switch points, special values."""
    out: list[tuple[str, list[float]]] = []

    def add(name: str, pts: list[list[float]]) -> None:
        out.extend((name, p) for p in pts)

    def one(vs: list[float]) -> list[list[float]]:
        return [[v] for v in vs]

    wide = grid(-12, 2.8, 100)  # up to ~630
    add(
        "log1pexp",
        one(
            wide
            + [
                0.0,
                -0.0,
                0.5,
                -0.5,
                18.0,
                36.0,
                37.5,
                -36.0,
                -37.5,
                30.0,
                -30.0,
                700.0,
                -700.0,
            ]
        ),
    )
    add(
        "log1mexp",
        one(
            grid(-16, 2.8, 80, False)
            and [-v for v in grid(-16, 2.8, 210, False)]
            + [-math.log(2), -0.69, -0.6931, -0.6932, -0.7, 0.0]
        ),
    )
    add("log1mexp", [[1.0], [1e-300]])
    pairs = [[rnd.uniform(-700, 700), rnd.uniform(-700, 700)] for _ in range(180)]
    pairs += [
        [a, a + d]
        for a in (-3.0, 0.0, 5.0, 700.0)
        for d in (1e-12, 0.5, 1.0, 20.0, 40.0, 700.0, -1e-12, -0.5, -20.0, -40.0)
    ]
    add(
        "logaddexp",
        pairs
        + [
            [1.0, 1.0],
            [-5.0, -5.0],
            [700.0, 700.0],
            [0.0, -INF],
            [-INF, 0.0],
            [INF, 0.0],
        ],
    )
    sub = [
        [a, a - d]
        for a in (-3.0, 0.0, 5.0, 700.0, -600.0)
        for d in (
            1e-12,
            1e-6,
            0.3,
            0.6931,
            0.6932,
            1.0,
            5.0,
            20.0,
            40.0,
            100.0,
            1e-3,
            0.1,
            0.5,
            2.0,
        )
    ]
    sub += [
        [b + rnd.uniform(1e-3, 50), b]
        for b in [rnd.uniform(-600, 600) for _ in range(230)]
    ]
    add("logsubexp", sub + [[1.0, 1.0], [1.0, -INF], [0.0, 1.0], [-3.0, 2.0]])
    ls = [[rnd.uniform(-700, 700) for _ in range(3)] for _ in range(100)]
    ls += [[a, a + rnd.uniform(-1, 1), a - 40] for a in grid(-3, 2.8, 50)]
    ls += [
        [0.0, 0.0, 0.0],
        [700.0, 700.0, 700.0],
        [-700.0, -700.0, -700.0],
        [1e-20, -1e-20, 0.0],
    ]
    add("logsumexp", ls)
    ps = [v for v in grid(-300, -0.0001, 60, False)] + [
        1 - v for v in grid(-16, -0.0001, 60, False)
    ]
    ps += [
        0.0,
        1.0,
        0.5,
        0.25,
        0.75,
        0.2499999,
        0.7500001,
        0.4999999999,
        0.5000000001,
        0.3,
        0.7,
    ]
    ps += [0.5 + d for d in grid(-17, -0.6, 40)]
    add("logit", one(ps) + [[-0.1], [1.1], [-INF], [INF]])
    xs = grid(-12, 1.5, 100) + [
        0.0,
        1.0,
        20.0,
        30.0,
        36.0,
        700.0,
        -700.0,
        745.0,
        -745.0,
    ]
    add("expit", one(xs))
    add("log_expit", one(xs + [-1000.0]))
    ys = [rnd.choice(grid(-20, 20, 40, False)) for _ in range(200)]
    add(
        "xlogy",
        [[rnd.choice(grid(-20, 10, 30)), y] for y in ys]
        + [
            [0.0, 0.0],
            [0.0, 5.0],
            [2.0, 1.0],
            [-3.0, 4.0],
            [1.0, 1e-300],
            [1e-300, 7.0],
            [1e300, 3.0],
        ],
    )
    add(
        "xlog1py",
        [
            [
                rnd.choice(grid(-20, 10, 30)),
                rnd.choice(grid(-20, 20, 40)) if rnd.random() < 0.5 else -rnd.random(),
            ]
            for _ in range(205)
        ]
        + [[0.0, -1.0], [3.0, 1e-300], [2.0, 0.0], [1.0, 1e20]],
    )
    add(
        "entr",
        one(
            grid(-300, 300, 160, False)
            + [0.0, 1.0, 0.5, 1e-300, 1e300, -1.0, -1e-300, 2.0, 0.999999, 1.000001]
            + grid(-8, -0.1, 40, False)
        ),
    )
    re = [
        [rnd.choice(grid(-30, 30, 40, False)), rnd.choice(grid(-30, 30, 40, False))]
        for _ in range(150)
    ]
    re += [
        [x, x * (1 + d)]
        for x in (0.1, 1.0, 7.0, 1e-5)
        for d in (
            1e-12,
            1e-6,
            0.1,
            0.4,
            0.5,
            0.9,
            1.0,
            1.1,
            2.0,
            -1e-9,
            -0.3,
            -0.5,
            -0.6,
        )
    ]
    re += [
        [0.0, 0.0],
        [0.0, 3.0],
        [0.0, -1.0],
        [-1.0, 2.0],
        [1.0, 0.0],
        [1.0, -2.0],
        [1e-300, 1e300],
        [1e300, 1e-300],
    ]
    add("rel_entr", re)
    add(
        "sinc",
        one(
            grid(-12, 2.5, 100)
            + [0.0, 1.0, math.pi, 2 * math.pi, 1e6, 1e15, 1e-300, 0.5, 3.0]
        ),
    )
    sp = grid(-12, 2.5, 80) + [
        0.0,
        1.0,
        2.0,
        3.0,
        -1.0,
        -4.0,
        0.5,
        -0.5,
        1.5,
        2.5,
        100.0,
        1e6,
        1e15,
        1e17,
        0.999999,
        1.000001,
        1.9999999,
        2.0000001,
        0.25,
        0.75,
        1e-300,
    ]
    sp += [
        n + d
        for n in (1.0, 2.0, 5.0, 20.0, -3.0)
        for d in (1e-9, -1e-9, 1e-4, -1e-4, 0.3, -0.3, 0.45, 0.55)
    ]
    add("sinc_pi", one(sp))
    add(
        "cosm1",
        one(
            grid(-12, 2.7, 100)
            + [0.0, 1.0, math.pi, 2 * math.pi, 1e-5, 1e-300, 1e6, 1.0472, 0.1]
        ),
    )
    add(
        "exprel",
        one(
            grid(-12, 2.8, 100)
            + [
                0.0,
                1e-10,
                1.0,
                -1.0,
                700.0,
                709.0,
                710.0,
                715.0,
                -700.0,
                0.5,
                -0.5,
                1e-5,
                -1e-5,
            ]
        ),
    )
    pw = [
        [
            rnd.choice(grid(-12, 3, 40, False))
            if rnd.random() < 0.5
            else 1 + rnd.choice(grid(-14, -1, 40)),
            rnd.choice(grid(-6, 3, 30)),
        ]
        for _ in range(190)
    ]
    pw += [
        [1.0 + 1e-10, 3.0],
        [2.0, 0.5],
        [0.5, -2.0],
        [-2.0, 3.0],
        [-2.0, 4.0],
        [-2.0, 0.5],
        [0.0, 2.0],
        [0.0, 0.0],
        [10.0, 0.0],
        [1.0, 5.0],
        [1e-300, 1e-5],
        [3.0, 1e-17],
        [1.0 + 2**-52, 2.0**50],
    ]
    add("powm1", pw)
    add(
        "sqrt1pm1",
        one(
            grid(-16, 300, 100)
            + [-v for v in grid(-16, -0.0001, 60, False)]
            + [0.0, -1.0, 3.0, 1e-5, -0.5, -2.0, -1.0000001]
        ),
    )
    lm = grid(-12, 0.3, 130, False) + [-v for v in grid(-12, -0.0001, 60, False)]
    lm += [
        0.4999,
        0.5,
        0.5001,
        -0.4999,
        -0.5,
        -0.5001,
        0.0,
        1e-4,
        1.0,
        5.0,
        1e10,
        1e-300,
        -0.99,
        -0.999999,
        -1.0,
        -2.0,
    ]
    add("log1pmx", one(lm))
    h = [
        [
            rnd.choice(grid(-10, 10, 40)),
            rnd.choice(grid(-10, 10, 40)),
            rnd.choice(grid(-10, 10, 40)),
        ]
        for _ in range(240)
    ]
    h += [
        [a, a * 0.7, a * 0.3]
        for a in (
            1e-200,
            1e-160,
            1e-154,
            1e154,
            1e160,
            1e200,
            1e300,
            1e-300,
            3e-308,
            1e30,
            1e-30,
            1e18,
            1e19,
        )
    ]
    h += [
        [0.0, 0.0, 0.0],
        [3.0, 0.0, 4.0],
        [2.0, 3.0, 6.0],
        [-1.0, 1.0, -1.0],
        [1e308, 1e308, 1e308],
        [1e-320, 1e-320, 0.0],
    ]
    add("hypot3", h)
    return out


def fmt(v: float) -> str:
    return "inf" if v == INF else "-inf" if v == -INF else repr(float(v))


def table(rnd: random.Random, single: bool) -> list[str]:
    rows = []
    for name, a in cases(rnd):
        if single:
            a = [f32(v) for v in a]
            wide_exp = name in (
                "log1pexp",
                "logaddexp",
                "logsubexp",
                "logsumexp",
                "exprel",
                "expit",
                "log_expit",
            )
            if any(abs(v) > 1e38 or (v != 0 and abs(v) < 1e-37) for v in a) or (
                wide_exp and any(abs(v) > 80 for v in a)
            ):
                continue
        with mp.workdps(DPS):
            r = ev(name, a)
            if r is None:
                exp = "ERR"
            elif isinstance(r, mp.mpc):
                exp = "nan"
            elif name == "logsumexp" and not math.isfinite(float(r)):
                continue
            else:
                got = float(r)
                # skip values that are subnormal or out of range for the f32 table
                if single and got != 0 and (abs(got) < 1e-37 or abs(got) > 1e38):
                    continue
                exp = fmt(got)
                if not single and got != 0 and (abs(got) < 1e-290):
                    continue
        rows.append(f"{name}\t{','.join(fmt(v) for v in a)}\t{exp}")
    return rows


def main() -> None:
    """Write both tables."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    head = (
        f"# generator: tools/oracle/gen_stable.py version 1, date {date}\n"
        f"# Python {platform.python_version()}, mpmath {mp.__version__}, precision {DPS} digits\n"
        "function\targs\texpected\n"
    )
    for single, name in ((False, "stable.tsv"), (True, "stable_f32.tsv")):
        rows = table(random.Random(20261224), single)
        (OUT / name).write_text(head + "\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
