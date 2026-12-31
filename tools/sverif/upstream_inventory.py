"""Inventory public callables of the pinned reference packages without reading their code.

Only scoped SVERIF-2 functions are mapped. Neither means no scope decision is made;
this is deliberately distinct from an exclusion and from a completeness claim.
Run: python3 -I tools/sverif/upstream_inventory.py [--check].
"""
import argparse
import importlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MAPPINGS = {
    "gamma": "gamma", "loggamma": "ln_gamma", "gammaln": "ln_gamma",
    "gammasgn": "gamma_sign", "sign": "gamma_sign", "digamma": "digamma",
    "psi": "digamma", "polygamma": "polygamma", "beta": "beta",
    "betaln": "ln_beta", "gammaprod": "gamma_ratio", "rf": "pochhammer",
    "poch": "pochhammer", "erf": "erf", "erfc": "erfc", "erfcx": "erfcx",
    "erfi": "erfi", "erfinv": "erf_inv", "erfcinv": "erfc_inv",
    "dawsn": "dawson", "gammainc": "gamma_p", "gammaincc": "gamma_q",
    "gammaincinv": "gamma_p_inv", "gammainccinv": "gamma_q_inv",
    "betainc": "beta_inc", "betaincc": "beta_inc_c", "betaincinv": "beta_inc_inv",
    "ndtr": "normal_cdf", "log_ndtr": "ln_normal_cdf", "ndtri": "normal_quantile",
    "ndtri_exp": "ln_normal_quantile", "binomial": "binomial", "binom": "binomial",
    "expint": "expint_en", "expn": "expint_en", "exp1": "expint_e1",
    "e1": "expint_e1", "zeta": "zeta", "zetac": "zetac",
    "altzeta": "dirichlet_eta", "polylog": "dilog", "spence": "dilog",
}
# These are formula/domain mappings, not signature equivalence or whole-package coverage.
NOTES = {
    "sign": "sign(gamma(x)), not sign(x)",
    "psi": "order zero; higher orders map to polygamma",
    "gammainc": "mpmath requires regularized=True and lower limits 0,x; scipy is regularized",
    "loggamma": "real part gives ln(abs(Gamma)) on real non-poles",
    "gammaprod": "one numerator and one denominator argument",
    "polylog": "order two only; PLAN.md scope cut 7 excludes general polylog",
    "spence": "dilog(x) = spence(1-x), real x <= 1",
    "zeta": "one argument maps to zeta; two to hurwitz_zeta in its real domain",
}


def inventory() -> str:
    """Return deterministic rows; reject different reference package versions."""
    rows = ["# tools/sverif/upstream_inventory.py; public means callable and no leading underscore",
            "# scoped = formula/domain mapping only; neither = no decision, not an exclusion",
            "package\tversion\tupstream\tclass\tlocal\treason"]
    for package, version in [("mpmath", "1.3.0"), ("scipy.special", "1.16.3")]:
        module = importlib.import_module(package)
        actual = importlib.import_module(package.split(".")[0]).__version__
        if actual != version:
            message = f"{package}: expected {version}, got {actual}"
            raise ValueError(message)
        for name in sorted(dir(module)):
            if name.startswith("_") or not callable(getattr(module, name)):
                continue
            local = MAPPINGS.get(name, "-")
            kind = "neither" if local == "-" else "scoped"
            reason = NOTES.get(name, "real spec domain only" if kind == "scoped"
                               else "not classified by the 44-function SVERIF scope")
            rows.append(f"{package}\t{actual}\t{name}\t{kind}\t{local}\t{reason}")
    return "\n".join(rows) + "\n"


def main() -> None:
    """Write or check the inventory evidence, without importing the crate."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    path = ROOT / "docs/sverif/upstream-inventory.tsv"
    text = inventory()
    if args.check:
        if path.read_text() != text:
            message = "upstream inventory differs; regenerate it"
            raise ValueError(message)
    else:
        path.write_text(text)
    print(f"upstream inventory: {len(text.splitlines()) - 3} public callables")


if __name__ == "__main__":
    main()
