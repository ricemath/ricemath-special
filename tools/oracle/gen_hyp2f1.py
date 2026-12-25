"""Write the reference table of the Gauss hypergeometric function (route O, mpmath).

Run: python3 tools/oracle/gen_hyp2f1.py --date YYYY-MM-DD. The generator shares no code with the
crate. Reference: mpmath hyp2f1 at 60 digits; the regularized value is hyp2f1 / gamma(c). The inputs
are drawn with a fixed seed over the region -1 <= x <= 0.9, |a| <= 30, |b| <= 30, 1e-3 <= |c| <= 60,
plus polynomial cases (a or b a whole number <= 0) at x values inside and outside the region.
Output: tests/data/hyp2f1/hyp2f1_core.tsv with the columns
function, a, b, c, x, value, kind (region or poly). Each point has one row for each function.
"""

import argparse
import pathlib
import platform
from typing import Any

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
DPS = 60
SEED = 20261224
N_REGION = 3200
POLY_X = (-5.0, -1.5, -1.0, -0.5, 0.3, 0.9, 1.0, 1.7, 3.0, 10.0)


class Lcg:
    """A small seeded generator (64-bit linear congruential, high bits) for reproducible inputs."""

    def __init__(self, seed: int) -> None:
        """Start from a seed."""
        self.state = seed

    def random(self) -> float:
        """Return the next number in [0, 1)."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % (
            1 << 64
        )
        return (self.state >> 11) / float(1 << 53)

    def uniform(self, lo: float, hi: float) -> float:
        """Return the next number in [lo, hi)."""
        return lo + (hi - lo) * self.random()


def pick_c(rng: Lcg) -> float:
    """Return a c with 1e-3 <= |c| <= 60, not within 1e-9 of a whole number <= 0."""
    while True:
        mag = 10 ** rng.uniform(-3, 1.778)
        c = round(mag if rng.random() < 0.7 else -mag, 6)
        if 1e-3 <= abs(c) <= 60 and not (c <= 0 and abs(c - round(c)) < 1e-6):
            return c


def region_points(rng: Lcg) -> list[tuple[float, float, float, float, str]]:
    """Points over the guaranteed region."""
    out = []
    for i in range(N_REGION):
        scale = (30.0, 5.0, 2.0)[i % 3]
        a = round(rng.uniform(-scale, scale), 4)
        b = round(rng.uniform(-scale, scale), 4)
        c = pick_c(rng)
        pick = rng.random()
        if pick < 0.1:
            x = round(rng.uniform(0.8, 0.9), 4)
        elif pick < 0.2:
            x = round(rng.uniform(-1.0, -0.8), 4)
        else:
            x = round(rng.uniform(-1.0, 0.9), 4)
        out.append((a, b, c, x, "region"))
    for a, b, c, x in (
        (1.0, 1.0, 2.0, 0.5),
        (0.5, 0.5, 1.5, 0.25),
        (0.5, 0.5, 1.5, 0.81),
    ):
        out.append((a, b, c, x, "region"))
    return out


def poly_points(rng: Lcg) -> list[tuple[float, float, float, float, str]]:
    """Polynomial cases: a or b a whole number <= 0."""
    out = []
    for n in range(13):
        for x in POLY_X:
            other = round(rng.uniform(-30, 30), 4)
            c = pick_c(rng)
            if n % 2:
                out.append((float(-n), other, c, x, "poly"))
            else:
                out.append((other, float(-n), c, x, "poly"))
    return out


SEED2 = 20261225
N_STAGE2 = 3200
N_CONFIRM = 32
TRANSFORMS = ("euler", "pfaff_a", "pfaff_b")


def stage2_points(rng: Lcg) -> list[tuple[float, float, float, float]]:
    """Full-region points with extra weight near x = -1 and x = 0.9, plus x = -1 and spot points."""
    out = []
    for i in range(N_STAGE2):
        scale = (30.0, 8.0, 2.0)[i % 3]
        a = round(rng.uniform(-scale, scale), 4)
        b = round(rng.uniform(-scale, scale), 4)
        pick = rng.random()
        if pick < 0.3:
            x = round(rng.uniform(-1.0, -0.6), 4)
        elif pick < 0.5:
            x = round(rng.uniform(0.6, 0.9), 4)
        else:
            x = round(rng.uniform(-0.6, 0.6), 4)
        out.append((a, b, pick_c(rng), x))
    out.append((1.0, 2.0, 3.0, -1.0))
    out.append((1.0, 1.0, 2.0, -1.0))
    out.extend(
        (
            round(rng.uniform(-30, 30), 4),
            round(rng.uniform(-30, 30), 4),
            pick_c(rng),
            -1.0,
        )
        for _ in range(40)
    )
    return out


def transformed(name: str, a: Any, b: Any, c: Any, x: Any) -> Any:
    """Return the transformed expression of an identity, evaluated by mpmath."""
    if name == "euler":
        return (1 - x) ** (c - a - b) * mp.hyp2f1(c - a, c - b, c, x)
    if name == "pfaff_a":
        return (1 - x) ** (-a) * mp.hyp2f1(a, c - b, c, x / (x - 1))
    return (1 - x) ** (-b) * mp.hyp2f1(c - a, b, c, x / (x - 1))


def stage2(date: str) -> None:
    """Write the full reference set and the confirmation table of each transformation."""
    rng = Lcg(SEED2)
    pts = stage2_points(rng)
    head = [
        "# hyp2f1 transform reference table: tools/oracle/gen_hyp2f1.py --stage2, version 1",
        (
            f"# date {date}; python {platform.python_version()}; mpmath {mp.__version__}; "
            f"precision {DPS} digits; seed {SEED2}"
        ),
    ]
    lines = [*head, "function\ta\tb\tc\tx\tvalue"]
    conf = [*head, "transform\ta\tb\tc\tx\tdirect\ttransformed"]
    with mp.workdps(DPS):
        for a, b, c, x in pts:
            f = mp.hyp2f1(mp.mpf(a), mp.mpf(b), mp.mpf(c), mp.mpf(x))
            r = f / mp.gamma(mp.mpf(c))
            for name, v in (("hyp2f1", f), ("hyp2f1_regularized", r)):
                text = mp.nstr(v, 30, min_fixed=1, max_fixed=0)
                lines.append(f"{name}\t{a!r}\t{b!r}\t{c!r}\t{x!r}\t{text}")
        for name in TRANSFORMS:
            for _ in range(N_CONFIRM):
                a = round(rng.uniform(-12, 12), 3)
                b = round(rng.uniform(-12, 12), 3)
                c = pick_c(rng)
                x = round(rng.uniform(-1.0, 0.9), 3)
                ma, mb, mc, mx = (mp.mpf(v) for v in (a, b, c, x))
                lhs = mp.hyp2f1(ma, mb, mc, mx)
                rhs = transformed(name, ma, mb, mc, mx)
                if abs(lhs - rhs) > mp.mpf(10) ** (-40) * abs(lhs):
                    message = f"identity {name} fails at {a} {b} {c} {x}"
                    raise SystemExit(message)
                t1 = mp.nstr(lhs, 30, min_fixed=1, max_fixed=0)
                t2 = mp.nstr(rhs, 30, min_fixed=1, max_fixed=0)
                conf.append(f"{name}\t{a!r}\t{b!r}\t{c!r}\t{x!r}\t{t1}\t{t2}")
    d = ROOT / "tests" / "data" / "hyp2f1"
    (d / "hyp2f1_transform.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")
    (d / "hyp2f1_confirm.tsv").write_text("\n".join(conf) + "\n", encoding="utf-8")
    print(f"wrote {len(pts)} points and {N_CONFIRM * len(TRANSFORMS)} confirmations")


def main() -> None:
    """Write the table."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    parser.add_argument("--stage2", action="store_true")
    args = parser.parse_args()
    if args.stage2:
        stage2(args.date)
        return
    rng = Lcg(SEED)
    points = region_points(rng) + poly_points(rng)
    lines = [
        "# hyp2f1 reference table: tools/oracle/gen_hyp2f1.py, version 1",
        (
            f"# date {args.date}; python {platform.python_version()}; mpmath {mp.__version__}; "
            f"precision {DPS} digits; seed {SEED}"
        ),
        "# region: -1 <= x <= 0.9, |a|, |b| <= 30, 1e-3 <= |c| <= 60; poly: a or b whole <= 0",
        "function\ta\tb\tc\tx\tvalue\tkind",
    ]
    with mp.workdps(DPS):
        for a, b, c, x, kind in points:
            f = mp.hyp2f1(mp.mpf(a), mp.mpf(b), mp.mpf(c), mp.mpf(x))
            r = f / mp.gamma(mp.mpf(c))
            for name, v in (("hyp2f1", f), ("hyp2f1_regularized", r)):
                text = mp.nstr(v, 30, min_fixed=1, max_fixed=0)
                lines.append(f"{name}\t{a!r}\t{b!r}\t{c!r}\t{x!r}\t{text}\t{kind}")
    out = ROOT / "tests" / "data" / "hyp2f1" / "hyp2f1_core.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {out} with {len(points)} points")


if __name__ == "__main__":
    main()
