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


def main() -> None:
    """Write the table."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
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
