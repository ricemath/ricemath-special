"""Generate independent reflection and derivative references for D4.6 and D4.7.

mpmath is used only as a reference value provider. No crate code is imported.
Run: python3 -I tools/sverif/identity_points.py.
"""
import importlib
from pathlib import Path

mp = importlib.import_module("mpmath")
ROOT = Path(__file__).resolve().parents[2]


def main() -> None:
    """Write high-precision values at exact binary inputs absent from the old grids."""
    rows = [f"# tools/sverif/identity_points.py; mpmath {mp.__version__}; precision 100 digits",
            "# erfcx: negative argument reference; dawson: derivative from mp.diff",
            "function\tx\treference"]
    with mp.workdps(100):
        for text in ("0.375", "1.125", "2.875", "5.875", "6.625"):
            x = mp.mpf(text)
            reflection = 2 * mp.exp(x*x) - mp.exp(x*x) * mp.erfc(x)
            derivative = mp.diff(lambda t: mp.sqrt(mp.pi) * mp.exp(-t*t) * mp.erfi(t) / 2, x)
            rows.extend([f"erfcx\t{text}\t{mp.nstr(reflection, 35)}",
                         f"dawson\t{text}\t{mp.nstr(derivative, 35)}"])
    (ROOT / "tests/sverif/generated/identity_points.tsv").write_text("\n".join(rows) + "\n")
    print("identity references: 5 negative reflections and 5 independent derivatives")


if __name__ == "__main__":
    main()
