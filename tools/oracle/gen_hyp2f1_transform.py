"""Write the reference tables of the Gauss hypergeometric function, stage 2 (route O, mpmath).

Run: python3 tools/oracle/gen_hyp2f1_transform.py --date YYYY-MM-DD. The generator shares no code
with
the crate. Two tables are written under tests/data/hyp2f1/:

- hyp2f1_transform.tsv: the full reference set. Columns: function, a, b, c, x, value, kind.
  kind is region (random points over -1 <= x <= 0.9, |a|, |b| <= 30, 1e-3 <= |c| <= 60, with
  extra weight near both ends of x) or limit (c - a - b a whole number).
- hyp2f1_confirm.tsv: the confirmation points of each transformation. Columns: transform, a, b, c,
  x, value. Before it writes a point, this script checks the transformation against mpmath at 50
  digits (relative difference below 1e-40); the value is the mpmath hyp2f1 of the point itself.
  The transformations were written from the task text, not from a read source.
"""

import argparse
import pathlib
import platform

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
OUT = ROOT / "tests" / "data" / "hyp2f1"
DPS = 60
SEED = 20261225
N_REGION = 3200
N_CONFIRM = 40
N_LIMIT = 60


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
    """Return a c with 1e-3 <= |c| <= 60, not within 1e-6 of a whole number <= 0."""
    while True:
        mag = 10 ** rng.uniform(-3, 1.778)
        c = round(mag if rng.random() < 0.7 else -mag, 6)
        if 1e-3 <= abs(c) <= 60 and not (c <= 0 and abs(c - round(c)) < 1e-6):
            return c


def pick_x(rng: Lcg) -> float:
    """Return an x in [-1, 0.9], with extra weight near both ends."""
    pick = rng.random()
    if pick < 0.3:
        return round(rng.uniform(-1.0, -0.5), 4)
    if pick < 0.7:
        return round(rng.uniform(0.5, 0.9), 4)
    return round(rng.uniform(-1.0, 0.9), 4)


def region_points(rng: Lcg) -> list[tuple[float, float, float, float, str]]:
    """Random points over the guaranteed region and three spot points."""
    out = []
    for i in range(N_REGION):
        scale = (30.0, 5.0, 2.0)[i % 3]
        a = round(rng.uniform(-scale, scale), 4)
        b = round(rng.uniform(-scale, scale), 4)
        out.append((a, b, pick_c(rng), pick_x(rng), "region"))
    for a, b, c, x in (
        (1.0, 2.0, 3.0, -1.0),
        (0.5, 0.5, 1.5, -0.9),
        (0.5, 0.5, 1.5, 0.9),
    ):
        out.append((a, b, c, x, "region"))
    return out


def limit_points(rng: Lcg) -> list[tuple[float, float, float, float, str]]:
    """Points with c - a - b a whole number (the limit form of the 1 - x transformation)."""
    out = []
    for _ in range(N_LIMIT):
        a = round(rng.uniform(-12, 12), 3)
        b = round(rng.uniform(-12, 12), 3)
        c = round(a + b + float(int(rng.uniform(-3, 4))), 3)
        if 1e-3 <= abs(c) <= 60 and not (c <= 0 and abs(c - round(c)) < 1e-6):
            out.append((a, b, c, round(rng.uniform(0.3, 0.9), 4), "limit"))
    return out


def far_from_pole(v: float) -> bool:
    """Return True when v is at least 0.01 from every whole number <= 0."""
    return v > 0 or abs(v - round(v)) > 0.01


def pfaff_check(a: mp.mpf, b: mp.mpf, c: mp.mpf, x: mp.mpf) -> mp.mpf:
    """Return the relative difference of F(a,b;c;x) and (1-x)^(-a) F(a,c-b;c;x/(x-1))."""
    direct = mp.hyp2f1(a, b, c, x)
    moved = (1 - x) ** (-a) * mp.hyp2f1(a, c - b, c, x / (x - 1))
    return abs(direct - moved) / abs(direct)


def one_minus_check(a: mp.mpf, b: mp.mpf, c: mp.mpf, x: mp.mpf) -> mp.mpf:
    """Return the relative difference of F(a,b;c;x) and its two-term form in 1 - x."""
    y = 1 - x
    d = c - a - b
    first = mp.gamma(c) * mp.gamma(d) / (mp.gamma(c - a) * mp.gamma(c - b))
    second = y**d * mp.gamma(c) * mp.gamma(-d) / (mp.gamma(a) * mp.gamma(b))
    moved = first * mp.hyp2f1(a, b, 1 - d, y) + second * mp.hyp2f1(c - a, c - b, 1 + d, y)
    direct = mp.hyp2f1(a, b, c, x)
    return abs(direct - moved) / abs(direct)


def confirm_points(rng: Lcg) -> list[tuple[str, float, float, float, float]]:
    """Return N_CONFIRM checked points for each transformation."""
    out = []
    for name in ("pfaff", "one_minus"):
        count = 0
        while count < N_CONFIRM:
            a = round(rng.uniform(-8, 8), 3)
            b = round(rng.uniform(-8, 8), 3)
            c = round(rng.uniform(0.5, 14), 3)
            if name == "pfaff":
                x = round(rng.uniform(-1.0, -0.05), 3)
                ok = True
            else:
                x = round(rng.uniform(0.3, 0.9), 3)
                ok = all(far_from_pole(v) for v in (a, b, c - a, c - b, c - a - b))
                ok = ok and abs(c - a - b - round(c - a - b)) > 0.01
            if not ok:
                continue
            with mp.workdps(50):
                args = (mp.mpf(a), mp.mpf(b), mp.mpf(c), mp.mpf(x))
                check = pfaff_check if name == "pfaff" else one_minus_check
                if check(*args) > mp.mpf(10) ** -40:
                    continue
            out.append((name, a, b, c, x))
            count += 1
    return out


def main() -> None:
    """Write the two tables."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rng = Lcg(SEED)
    points = region_points(rng) + limit_points(rng)
    head = (
        f"# date {args.date}; python {platform.python_version()}; mpmath {mp.__version__}; "
        f"precision {DPS} digits; seed {SEED}"
    )
    lines = [
        "# hyp2f1 stage 2 reference table: tools/oracle/gen_hyp2f1_transform.py, version 1",
        head,
        "# region: -1 <= x <= 0.9, |a|, |b| <= 30, 1e-3 <= |c| <= 60; limit: c - a - b whole",
        "function\ta\tb\tc\tx\tvalue\tkind",
    ]
    with mp.workdps(DPS):
        for a, b, c, x, kind in points:
            f = mp.hyp2f1(mp.mpf(a), mp.mpf(b), mp.mpf(c), mp.mpf(x))
            r = f / mp.gamma(mp.mpf(c))
            for name, v in (("hyp2f1", f), ("hyp2f1_regularized", r)):
                text = mp.nstr(v, 30, min_fixed=1, max_fixed=0)
                lines.append(f"{name}\t{a!r}\t{b!r}\t{c!r}\t{x!r}\t{text}\t{kind}")
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "hyp2f1_transform.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")
    conf = [
        "# hyp2f1 transformation confirmation: tools/oracle/gen_hyp2f1_transform.py, version 1",
        head,
        "# each point passed the mpmath identity check at 50 digits (relative difference < 1e-40)",
        "transform\ta\tb\tc\tx\tvalue",
    ]
    with mp.workdps(DPS):
        for name, a, b, c, x in confirm_points(rng):
            f = mp.hyp2f1(mp.mpf(a), mp.mpf(b), mp.mpf(c), mp.mpf(x))
            text = mp.nstr(f, 30, min_fixed=1, max_fixed=0)
            conf.append(f"{name}\t{a!r}\t{b!r}\t{c!r}\t{x!r}\t{text}")
    (OUT / "hyp2f1_confirm.tsv").write_text("\n".join(conf) + "\n", encoding="utf-8")
    print(f"wrote {len(points)} points and {len(conf) - 4} confirmation points")


if __name__ == "__main__":
    main()
