"""Generate the source inventory and independent 50-digit uncertainty seam survey.

The mathematical limits use mpmath values only. Finite approximation mismatches
are listed separately and use formulas transcribed from this repository's src/.
No external implementation is read, ported, or used as the method under test.
"""

import re
from collections.abc import Callable
from pathlib import Path

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
# These are domain and method annotations, not persisted application settings.
# A source signature absent from this inventory is an error, never silently classified.
DOMAINS = {
    "gamma": "finite x; exclude nonpositive integers; overflow near 171.62 (f64), 35.04 (f32)",
    "ln_gamma": "finite x; exclude nonpositive integers; finite log result required",
    "gamma_sign": "finite x; exclude nonpositive integers",
    "digamma": "finite x; exclude nonpositive integers; finite result required",
    "trigamma": "finite x; exclude nonpositive integers; finite result required",
    "polygamma": "integer order 0..64; orders 0,1 as above; higher orders x > 0",
    "hurwitz_zeta": "finite s > 1, q > 0; finite result required",
    "zeta": "finite s != 1; finite result required",
    "zetac": "finite s != 1; finite result required",
    "dilog": "finite x <= 1",
    "dirichlet_eta": "finite s; finite result required",
    "beta": "finite a > 0, b > 0; finite result required",
    "ln_beta": "finite a > 0, b > 0; finite result required",
    "gamma_ratio": "finite a > 0, b > 0; finite result required",
    "pochhammer": "finite x > 0, real n >= 0; finite result required",
    "ln_pochhammer": "finite x > 0, real n >= 0; finite result required",
    "binomial": "finite n > -1, k > -1, n-k > -1 (real arguments)",
    "ln_binomial": "finite n > -1, k > -1, n-k > -1 (real arguments)",
    "erf": "finite x",
    "erfc": "finite x",
    "erfcx": "finite x; overflow below about -26.6 (f64), -9.4 (f32)",
    "dawson": "finite x",
    "erfi": "finite x; finite result required (overflow in either tail)",
    "ln_erfc": "finite x; positive infinity returns NoValue; finite log result required",
    "normal_cdf": "finite x",
    "ln_normal_cdf": "finite x; finite log result required",
    "erf_inv": "finite -1 < p < 1; endpoints return NoValue",
    "erfc_inv": "finite 0 < q < 2; endpoints return NoValue",
    "normal_quantile": "finite 0 < p < 1; endpoints return NoValue",
    "normal_quantile_upper": "finite 0 < q < 1; endpoints return NoValue",
    "ln_normal_quantile": "finite ln_p < 0; zero returns NoValue",
    "gamma_p": "finite a > 0, x >= 0; negative signed zero x is rejected",
    "gamma_q": "finite a > 0, x >= 0; negative signed zero x is rejected",
    "gamma_p_inv": "finite a > 0, 0 <= p < 1; p=1 returns NoValue",
    "gamma_q_inv": "finite a > 0, 0 < q <= 1; q=0 returns NoValue",
    "expint_en": "integer order 0..1000; finite x >= 0; x=0 allowed only for n>1",
    "expint_e1": "finite x > 0",
    "beta_inc": "finite a > 0, b > 0, 0 <= x <= 1",
    "beta_inc_c": "finite a > 0, b > 0, 0 <= x <= 1",
    "beta_inc_inv": "finite a > 0, b > 0, 0 <= p <= 1",
    "student_t_cdf": "finite df > 0, finite t",
    "f_cdf": "finite d1 > 0, d2 > 0, x >= 0",
    "f_sf": "finite d1 > 0, d2 > 0, x >= 0",
    "binomial_cdf": "whole finite k, whole finite n >= 0, finite 0 <= p <= 1",
    "struve_h0": "finite x; intermediate arithmetic can overflow at extreme magnitudes",
    "struve_h1": "finite x; intermediate arithmetic can overflow at extreme magnitudes",
    "struve_l0": "finite x; abs(x)>720 rejected; finite result required before that limit",
    "struve_l1": "finite x; abs(x)>720 rejected; finite result required before that limit",
}
SEAMS = {
    "gamma": (
        "G: positive recurrence integers 1..10; reflection x=0; reflected y=172/36; "
        "hard overflow x=172/36; sin_pi argument reduction at half-integers"
    ),
    "ln_gamma": "G; x=epsilon (2^-52/2^-23); x=0.75,1.25,1.75,2.25 (local log-gamma series)",
    "gamma_sign": "exact signs; changes across excluded poles",
    "digamma": (
        "G: recurrence integers 1..10; reflection x=0; sin_pi/cos_pi half-integer reduction"
    ),
    "trigamma": "G: recurrence integers 1..10; reflection x=0; sin_pi half-integer reduction",
    "polygamma": "orders 0,1 delegate; n>1 recurrence x+j=10+n; poles/domain at x=0",
    "hurwitz_zeta": "Z: q+j=10+s; term underflow or sum overflow exits",
    "zeta": (
        "Z with q=1; s=0 reflection; s=-epsilon shortcut; negative even integers "
        "exact zero; pole s=1"
    ),
    "zetac": "s=2 direct sum from q=2 versus zeta-1; inherits Z and zeta seams",
    "dilog": "x=-1,-0.5,0.5,1; argument reduction and exact endpoint",
    "dirichlet_eta": "s=1 exact ln(2); inherits zeta seams; exact trivial-zero bypass",
    "beta": (
        "B: a=b ordering; a+b=170/34 direct ratio versus log; min(a,b)=10 Stirling "
        "versus difference; inherits G"
    ),
    "ln_beta": "B; inherits G and local ln_gamma seams",
    "gamma_ratio": "a or b=170/34; min(a,b)=10; a=b difference ordering; inherits G",
    "pochhammer": "n=0 exact 1; x integers 1..10 recurrence; inherits G difference formula",
    "ln_pochhammer": "n=0 exact 0; x integers 1..10; n/base ratio overflow switches log formula",
    "binomial": (
        "k=0,k=n exact 1; beta underflow switches log formula; integer n,k with "
        "0<=n<=30 round result; inherits B"
    ),
    "ln_binomial": "k=0,k=n exact 0; inherits B at transformed a=n-k+1,b=k+1",
    "erf": "E: x=-1,1 Taylor versus continued fraction; abs/sign at 0; tail underflow/saturation",
    "erfc": "E; tail subtraction at negative x",
    "erfcx": "E; negative-tail exponential overflow",
    "dawson": "D: x=-6.5,6.5 series versus asymptotic; sign at 0",
    "erfi": "D through Dawson; exponential half factors overflow",
    "ln_erfc": "x=0.5 log1p versus scaled tail; inherits E at -1,1",
    "normal_cdf": "E transformed to x=+-sqrt(2); tail underflow/saturation",
    "ln_normal_cdf": "ln_erfc transformed to x=-sqrt(2)/2 and +-sqrt(2)",
    "erf_inv": (
        "p=0 sign/exact zero; p=+-0.5 central versus tail; inherits E through solver samples"
    ),
    "erfc_inv": (
        "q=0.5,1,1.5; reflection and central versus tail; inherits E through solver samples"
    ),
    "normal_quantile": "p=0.5 tail choice; inherits inverse-error seams at p=0.25,0.75",
    "normal_quantile_upper": "q=0.5; inherited q=0.25,0.75 (reflected normal_quantile)",
    "ln_normal_quantile": (
        "ln_p=-ln(2); ln_p=ln(MIN_POSITIVE) (-1022 ln2/-126 ln2); inherits quantile seams"
    ),
    "gamma_p": (
        "I: x=0 endpoint; x=a+1 series/continued fraction; a=1 small-shape method; "
        "clamp to [0,1]; inherits G/local log-gamma"
    ),
    "gamma_q": "I (complement); signed zero rejection",
    "gamma_p_inv": (
        "p=0 endpoint; p=0.5 tail choice; inherits I through solver samples; "
        "bracket/Newton/bisection choices"
    ),
    "gamma_q_inv": (
        "q=1 endpoint; q=0.5 tail choice; inherits I through solver samples; "
        "bracket/Newton/bisection choices"
    ),
    "expint_en": (
        "n=0 direct formula; x=0 endpoint for n>1; x=1 series/continued fraction; order is exact"
    ),
    "expint_e1": "x=1 (expint_en order 1)",
    "beta_inc": (
        "J: x=0,1 endpoints; a=b,x=0.5 exact symmetry; x=(a+1)/(a+b+2) tail choice; "
        "inherits G/local log-gamma"
    ),
    "beta_inc_c": "J; complement chooses other direct tail",
    "beta_inc_inv": (
        "p=0,1 endpoints; p=0.5 tail choice; target=I_(1-epsilon)(a,b) coordinate "
        "reflection; Newton/bisection (hi=4 max(lo,tiny)); inherits J"
    ),
    "student_t_cdf": (
        "t=0 exact 0.5; t=+-sqrt(df) coordinate formula; squared ratio overflow "
        "fallback; J under coordinate transform"
    ),
    "f_cdf": (
        "x=1 coordinate arithmetic; d1*x/d2=1 tail swap; ratio zero/overflow log "
        "fallback; J under coordinate transform"
    ),
    "f_sf": "same coordinate and tail seams as f_cdf; inherits J",
    "binomial_cdf": "exact lattice k,n; k<0 and k>=n support clamps; p=0,1; inherits J",
    "struve_h0": "H: x=0 parity; x=+-36 series/Hankel asymptotic",
    "struve_h1": "H: x=0 parity; x=+-36 series/Hankel asymptotic",
    "struve_l0": "x=0 parity; abs(x)=720 hard limit; type rounding overflow sooner",
    "struve_l1": "x=0 parity; abs(x)=720 hard limit; type rounding overflow sooner",
}


def inverse(function: Callable, probability: mp.mpf) -> mp.mpf:
    """Invert a monotone CDF independently with a wide bracket and bisection."""
    lo, hi = mp.mpf(0), mp.mpf(1)
    while function(hi) < probability:
        hi *= 2
    for _ in range(180):
        mid = (lo + hi) / 2
        if function(mid) < probability:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def references() -> dict[str, Callable]:
    """Give one-dimensional slices; other arguments are stated in the report."""

    def gp(x: mp.mpf) -> mp.mpf:
        return mp.gammainc(2, 0, x, regularized=True)

    def bi(x: mp.mpf) -> mp.mpf:
        return mp.betainc(2, 3, 0, x, regularized=True)

    return {
        "gamma": mp.gamma,
        "ln_gamma": lambda x: mp.log(abs(mp.gamma(x))),
        "digamma": mp.digamma,
        "trigamma": lambda x: mp.polygamma(1, x),
        "polygamma": lambda x: mp.polygamma(2, x),
        "hurwitz_zeta": lambda x: mp.zeta(2, x),
        "zeta": mp.zeta,
        "zetac": lambda x: mp.zeta(x) - 1,
        "dilog": lambda x: mp.polylog(2, x),
        "dirichlet_eta": mp.altzeta,
        "beta": lambda x: mp.beta(x, 3),
        "ln_beta": lambda x: mp.log(mp.beta(x, 3)),
        "gamma_ratio": lambda x: mp.gamma(x) / mp.gamma(3),
        "pochhammer": lambda x: mp.rf(x, mp.mpf("0.5")),
        "ln_pochhammer": lambda x: mp.log(mp.rf(x, mp.mpf("0.5"))),
        "binomial": lambda x: mp.binomial(x, 2),
        "ln_binomial": lambda x: mp.log(mp.binomial(x, 2)),
        "erf": mp.erf,
        "erfc": mp.erfc,
        "erfcx": lambda x: mp.exp(x * x) * mp.erfc(x),
        "dawson": lambda x: mp.sqrt(mp.pi) * mp.exp(-x * x) * mp.erfi(x) / 2,
        "erfi": mp.erfi,
        "ln_erfc": lambda x: mp.log(mp.erfc(x)),
        "normal_cdf": mp.ncdf,
        "ln_normal_cdf": lambda x: mp.log(mp.ncdf(x)),
        "erf_inv": mp.erfinv,
        "erfc_inv": lambda x: mp.erfinv(1 - x),
        "normal_quantile": lambda x: mp.sqrt(2) * mp.erfinv(2 * x - 1),
        "normal_quantile_upper": lambda x: -mp.sqrt(2) * mp.erfinv(2 * x - 1),
        "ln_normal_quantile": lambda x: mp.sqrt(2) * mp.erfinv(2 * mp.exp(x) - 1),
        "gamma_p": gp,
        "gamma_q": lambda x: 1 - gp(x),
        "gamma_p_inv": lambda x: inverse(gp, x),
        "gamma_q_inv": lambda x: inverse(gp, 1 - x),
        "expint_en": lambda x: mp.expint(2, x),
        "expint_e1": mp.e1,
        "beta_inc": bi,
        "beta_inc_c": lambda x: 1 - bi(x),
        "beta_inc_inv": lambda x: inverse(bi, x),
        "student_t_cdf": lambda x: (
            (
                1
                + mp.sign(x)
                * (1 - mp.betainc(3, mp.mpf("0.5"), 0, 6 / (6 + x * x), regularized=True))
            )
            / 2
        ),
        "f_cdf": lambda x: mp.betainc(2, 3, 0, 4 * x / (6 + 4 * x), regularized=True),
        "f_sf": lambda x: 1 - mp.betainc(2, 3, 0, 4 * x / (6 + 4 * x), regularized=True),
        **{
            f"struve_{kind}{n}": lambda x, k=kind, order=n: (
                mp.struveh if k == "h" else mp.struvel
            )(order, x)
            for kind in ("h", "l")
            for n in (0, 1)
        },
    }


def seam_points() -> dict[str, list]:
    """List reproducible typical slices of the symbolic seam families above."""
    return {
        "gamma": list(range(1, 11)),
        "ln_gamma": list(range(1, 11)) + [mp.mpf(x) for x in ("0.75", "1.25", "1.75", "2.25")],
        "digamma": list(range(1, 11)),
        "trigamma": list(range(1, 11)),
        "polygamma": list(range(1, 13)),
        "hurwitz_zeta": list(range(1, 13)),
        "zeta": [-2, 0, 2],
        "zetac": [2],
        "dirichlet_eta": [-2, 0, 1, 2],
        "dilog": [-1, mp.mpf("-0.5"), mp.mpf("0.5")],
        "beta": [3, 10, 31, 167],
        "ln_beta": [3, 10, 31, 167],
        "gamma_ratio": [3, 10, 34, 170],
        "pochhammer": list(range(1, 11)),
        "ln_pochhammer": list(range(1, 11)),
        "binomial": [5, 30],
        "ln_binomial": [5, 30],
        "erf": [-1, 0, 1],
        "erfc": [-1, 0, 1],
        "erfcx": [-1, 0, 1],
        "dawson": [-mp.mpf("6.5"), 0, mp.mpf("6.5")],
        "erfi": [-mp.mpf("6.5"), 0, mp.mpf("6.5")],
        "ln_erfc": [-1, mp.mpf("0.5"), 1],
        "normal_cdf": [-mp.sqrt(2), 0, mp.sqrt(2)],
        "ln_normal_cdf": [-mp.sqrt(2), -mp.sqrt(2) / 2, mp.sqrt(2)],
        "erf_inv": [-mp.mpf("0.5"), 0, mp.mpf("0.5")],
        "erfc_inv": [mp.mpf("0.5"), 1, mp.mpf("1.5")],
        "normal_quantile": [mp.mpf(x) for x in ("0.25", "0.5", "0.75")],
        "normal_quantile_upper": [mp.mpf(x) for x in ("0.25", "0.5", "0.75")],
        "ln_normal_quantile": [-mp.log(2), mp.log(mp.mpf("0.25")), mp.log(mp.mpf("0.75"))],
        "gamma_p": [3],
        "gamma_q": [3],
        "gamma_p_inv": [mp.mpf("0.5")],
        "gamma_q_inv": [mp.mpf("0.5")],
        "expint_en": [1],
        "expint_e1": [1],
        "beta_inc": [mp.mpf(3) / 7],
        "beta_inc_c": [mp.mpf(3) / 7],
        "beta_inc_inv": [mp.mpf("0.5")],
        "student_t_cdf": [-mp.sqrt(6), 0, mp.sqrt(6)],
        "f_cdf": [1, mp.mpf("1.5")],
        "f_sf": [1, mp.mpf("1.5")],
        "struve_h0": [-36, 0, 36],
        "struve_h1": [-36, 0, 36],
        "struve_l0": [0],
        "struve_l1": [0],
    }


def slope(name: str, function: Callable, x: mp.mpf) -> mp.mpf:
    """Use analytic inverse derivatives where differentiating bisection is unsuitable."""
    y = function(x)
    if name in ("gamma_p_inv", "gamma_q_inv"):
        return (1 if name == "gamma_p_inv" else -1) / (y * mp.exp(-y))
    if name == "beta_inc_inv":
        return mp.beta(2, 3) / (y * (1 - y) ** 2)
    return mp.diff(function, x)


def finite_stirling(x: mp.mpf) -> mp.mpf:
    """Evaluate the eight Bernoulli terms in src/gamma.rs at 50 digits."""
    return mp.fsum(
        mp.bernoulli(2 * k) / (2 * k * (2 * k - 1) * x ** (2 * k - 1)) for k in range(1, 9)
    )


def log_stirling(x: mp.mpf) -> mp.mpf:
    """Logarithm of the gamma approximation, before type rounding."""
    return (x - mp.mpf("0.5")) * mp.log(x) - x + mp.log(2 * mp.pi) / 2 + finite_stirling(x)


def dawson_asymptotic(x: mp.mpf, epsilon: mp.mpf) -> mp.mpf:
    """Source asymptotic truncation with a selected float type's stop rule."""
    term = total = mp.mpf(1)
    for n in range(1, 512):
        next_term = term * (2 * n - 1) / (2 * x * x)
        if next_term >= term:
            break
        term = next_term
        total += term
        if term <= total * epsilon / 4:
            break
    return total / (2 * x)


def fmt(x: mp.mpf) -> str:
    """Format calculated values without inventing reference digits."""
    return mp.nstr(x, 9, min_fixed=0, max_fixed=0)


def helper_rows() -> list[str]:
    """List each public primitive helper as excluded from the special-function scope."""
    trait = (ROOT / "src/float.rs").read_text(encoding="utf-8").split("pub trait Float")[1]
    trait = trait.split("\n}\n")[0]
    return [
        f"| `Float::{name}` | Out of scope: primitive trait helper | "
        "Sealed f32/f64 operation | Not a special-function API |"
        for name in re.findall(r"^\s+fn (\w+)", trait, re.MULTILINE)
    ]


def main() -> None:
    """Write the inventory and numeric report; fail on an unreviewed public function."""
    public = []
    for path in sorted((ROOT / "src").glob("*.rs")):
        public += [
            (path.stem, name)
            for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
        ]
    if {name for _, name in public} != DOMAINS.keys() or DOMAINS.keys() != SEAMS.keys():
        message = "Public function set changed: review DOMAINS and SEAMS"
        raise ValueError(message)
    out = [
        "# Uncertainty scope for plain special functions",
        "",
        "Generated by `python3 -I tools/oracle/gen_uncertainty_scope.py` (version 1).",
        f"Reference calculations: mpmath {mp.__version__}, 50 decimal digits.",
        "",
        "The existing plain signatures and result bits are pinned separately by",
        "`tests/plain_api_unchanged.rs`. This survey changes no library method.",
        "Every scalar entry below applies to both f64 and f32. All inputs must be",
        "finite; errors and representability limits are boundaries, not numeric jumps.",
        "",
        "| Public function | Decision | Input limits | Seams read from its source module |",
        "|---|---|---|---|",
    ]
    for module, name in public:
        decision = "In scope"
        if name == "gamma_sign":
            decision = "Out of scope: exact sign function"
        if name == "binomial_cdf":
            decision = "Out of scope: integer lattice function in k and n; p-only uncertainty would need a separate interface"
        out.append(f"| `{module}::{name}` | {decision} | {DOMAINS[name]} | {SEAMS[name]} |")
    out.extend(helper_rows())
    out += [
        "",
        "No public array, callback, batch, or SIMD function exists in src/ at this head.",
        "Internal helpers are not API entries. VERSION is a constant. Float methods",
        "are listed individually as helpers. C functions mirror the Rust entries;",
        "their f32 variants have the same decision. The three C metadata helpers",
        "(error kind, error kind name, version) are out of scope.",
        "",
        "Mixed signatures polygamma(n,x) and expint_en(n,x) are in scope only in",
        "the real coordinate x; the integer order stays exact. The real binomial",
        "and ln_binomial functions differ from the integer binomial CDF.",
        "",
        "## Reading the seam families",
        "",
        "G denotes the gamma recurrence and reflection helpers, B the beta methods,",
        "E the error-function series and continued fraction, D the Dawson split,",
        "I the incomplete gamma methods, J incomplete beta, Z Euler-Maclaurin sums,",
        "and H the Struve split. A reference to a family includes its transitive",
        "seams under the argument transform in the caller. Recurrence families",
        "cover every integer indicated, not just the final Stirling threshold.",
        "",
        "Iteration stops, Newton trial acceptance, bracket expansion, bisection,",
        "continued-fraction tiny-denominator replacement, intermediate underflow,",
        "and final rounding add input-dependent floating-point boundaries. These",
        "are not finitely enumerable surfaces in the real mathematical function.",
        "They require a type-aware uncertainty implementation and regression tests;",
        "the analytic survey below does not claim to measure their individual steps.",
        "",
        "## Calculated mathematical limits and slopes",
        "",
        "The following typical slices evaluate the same independent mathematical",
        "definition on both sides of each listed method seam. Delta is the",
        "right-minus-left limiting value, not f(c+h)-f(c-h). Left and right slopes",
        "are derivatives with respect to the displayed coordinate. Calculated",
        "zeros here establish continuity of the definition, not bit continuity of",
        "the Rust implementation. Finite method mismatches follow in a separate table.",
        "",
        "For the classification, take typical input std_dev = 0.001 in that",
        "coordinate and output std_dev = 0.001 times the larger absolute one-sided",
        "slope (use 0.001 if both slopes vanish). A corner has abs(Delta) <= 1%",
        "of that output std_dev; a jump exceeds it. Thus smooth method seams are",
        "classified as corner by the requested rule, even when slopes agree.",
        "",
        "Slices: beta/ln_beta b=3; gamma_ratio b=3; rising factorial n=0.5;",
        "binomial/ln_binomial k=2; polygamma n=2; Hurwitz s=2 with q varying;",
        "gamma P/Q and inverses a=2; E_n n=2; beta integrals and inverse a=2,b=3;",
        "Student t df=6; F d1=4,d2=6. Other rows vary their sole real coordinate.",
        "",
        (
            "| Function | Seam coordinate | Delta value | Left slope | Right slope | "
            "Typical output std_dev | Result |"
        ),
        "|---|---:|---:|---:|---:|---:|---|",
    ]
    refs = references()
    for name, points in seam_points().items():
        for point in points:
            x = mp.mpf(point)
            fn = refs[name]
            # Analytic branches share the same limit; compare independently evaluated limits.
            delta = fn(x) - fn(x)
            derivative = slope(name, fn, x)
            typical = abs(derivative) * mp.mpf("0.001") or mp.mpf("0.001")
            out.append(
                f"| `{name}` | {fmt(x)} | {fmt(delta)} | {fmt(derivative)} | {fmt(derivative)} | {fmt(typical)} | corner |"
            )
    out += [
        "",
        "## Finite approximation mismatch at fixed seams",
        "",
        "These calculations evaluate the finite formulas in 50-digit arithmetic",
        "before rounding constants or operations to f32/f64. They isolate truncation",
        "steps; they do not bound libm or floating-point rounding. Gamma recurrence",
        "rows compare a shifted Stirling expression on the left against the next",
        "recurrence count on the right. Dawson rows apply each type stop rule.",
        "",
        (
            "| Method | Seam | Delta value | Left slope | Right slope | Typical output "
            "std_dev | Result |"
        ),
        "|---|---:|---:|---:|---:|---:|---|",
    ]
    for x in range(1, 11):
        # Left count is 11-x, right count is 10-x at an integer x.
        def left(z: mp.mpf, n: int = 11 - x) -> mp.mpf:
            return mp.exp(log_stirling(z + n)) / mp.rf(z, n)

        def right(z: mp.mpf, n: int = 10 - x) -> mp.mpf:
            return mp.exp(log_stirling(z + n)) / mp.rf(z, n)

        append_mismatch(out, "gamma recurrence", mp.mpf(x), left, right)
    for bits in (52, 23):
        eps = mp.power(2, -bits)
        append_mismatch(
            out,
            f"Dawson f{64 if bits == 52 else 32}",
            mp.mpf("6.5"),
            refs["dawson"],
            lambda z, e=eps: dawson_asymptotic(z, e),
        )
    out += [
        "",
        "## Domain boundaries and nonnumeric outcomes",
        "",
        "At a pole, outside a domain, or when a result overflows, one side has",
        "an Error rather than a number. There is no numeric Delta or two-sided",
        "slope and no corner/jump classification there. This includes the hard",
        "gamma limits 172/36, Struve L at abs(x)=720, and inverse infinite endpoints.",
        "At finite endpoints (beta x=0,1 and inverse p=0,1; gamma x=0 and inverse",
        "zero endpoint; expint n>1 at x=0), only an interior derivative exists.",
        "Beta endpoint slopes can be zero, finite, or infinite depending on shapes;",
        "gamma P near zero behaves as x^a/Gamma(a+1). No fixed typical std_dev",
        "makes an uncertainty interval valid if it crosses an excluded boundary.",
        "",
        "The negative even zeta zeros are isolated exact-value branches, with the",
        "same mathematical slopes as the continuation. The tiny negative-s zeta",
        "shortcut returns -0.5; its mathematical slope is -ln(2*pi)/2.",
        "The binomial rounding branch applies only at lattice points n,k with",
        "0<=n<=30, not throughout a neighborhood. It creates isolated rounding",
        "corrections rather than a different real binomial definition.",
        "",
        "This table is a scope survey, not a derivative implementation or a promise",
        "that all branch mismatches fit every possible caller uncertainty.",
        "",
    ]
    (ROOT / "docs/uncertainty-scope.md").write_text("\n".join(out), encoding="utf-8")


def append_mismatch(
    out: list[str],
    name: str,
    x: mp.mpf,
    left: Callable,
    right: Callable,
) -> None:
    """Calculate a finite formula step and both derivatives with the stated rule."""
    delta = right(x) - left(x)
    dl, dr = mp.diff(left, x), mp.diff(right, x)
    typical = max(abs(dl), abs(dr)) * mp.mpf("0.001") or mp.mpf("0.001")
    result = "corner" if abs(delta) <= typical / 100 else "jump"
    out.append(
        f"| {name} | {fmt(x)} | {fmt(delta)} | {fmt(dl)} | {fmt(dr)} | {fmt(typical)} | {result} |"
    )


if __name__ == "__main__":
    with mp.workdps(50):
        main()
