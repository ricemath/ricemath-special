"""Re-evaluate the independent D4.6/D4.7 references without calling the crate."""

from pathlib import Path

import mpmath as mp


def main() -> None:
    """Check negative erfcx directly and Dawson by high-precision differentiation."""
    root = Path(__file__).resolve().parents[2]
    count = 0
    with mp.workdps(100):
        for row in (root / "tests/sverif/generated/identity_points.tsv").read_text().splitlines():
            if row.startswith(("#", "function")):
                continue
            name, text, reference = row.split("\t")
            x = mp.mpf(text)
            if name == "erfcx":
                value = mp.exp(x * x) * mp.erfc(-x)
            elif name == "dawson":
                value = mp.diff(lambda t: mp.sqrt(mp.pi) * mp.exp(-t * t) * mp.erfi(t) / 2, x)
            else:
                message = f"unexpected function: {name}"
                raise ValueError(message)
            if abs(value - mp.mpf(reference)) > abs(value) * mp.mpf("1e-34"):
                message = f"independent reference differs: {row}"
                raise ValueError(message)
            count += 1
    if count != 10:
        message = f"expected ten identity references, found {count}"
        raise ValueError(message)
    print("independent identity re-evaluation: 10 references agree at 34 significant digits")


if __name__ == "__main__":
    main()
