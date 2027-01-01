"""Write missing uncertainty forms and fixed-seed Monte Carlo tests.

Usage: python3 -I tools/gen_uncertain_rest.py [--check].
The TSV contains function, example arguments and standard deviations. A dash
marks a discrete argument. Tuple forms are handwritten in their own modules.
"""

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEAD = "// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.\n"


def signature(module: str, name: str) -> dict:
    """Read a generic scalar or tuple signature from its source module."""
    path = ROOT / "src" / f"{module}.rs"
    if not path.exists():
        path = ROOT / "src" / module / "mod.rs"
    source = path.read_text()
    match = re.search(
        r"\npub fn " + name + r"<T: Float>\(([^)]*)\) -> (?:Result<(.+?), Error>|(T)) \{", source
    )
    if not match:
        message = f"{module}::{name}: signature not found"
        raise SystemExit(message)
    params = [tuple(p.strip().split(": ", 1)) for p in match[1].split(",")]
    result = match[2] or "T"
    count = result.count("T")
    if result != "T" and not re.fullmatch(r"\(T(?:, T)+\)", result):
        message = f"{module}::{name}: unsupported result {result}"
        raise SystemExit(message)
    return {
        "module": module, "name": name, "params": params, "count": count,
        "fallible": match[2] is not None,
    }


# Short derivatives derived from the definitions/recurrences already used in the
# modules. Other signatures use the supplied checked difference rule.
ANALYTIC = {
    "trig_integral_g": "crate::trig_integrals::trig_integral_f(x).map(|v| v - 1.0 / x)",
    "airy_ai": "crate::airy::airy_aip(x)",
    "airy_aip": "crate::airy::airy_ai(x).map(|v| x * v)",
    "airy_bi": "crate::airy::airy_bip(x)",
    "airy_bip": "crate::airy::airy_bi(x).map(|v| x * v)",
    "airy_aie": "crate::airy::airy_aipe(x).map(|v| v + libm::sqrt(x) * y)",
    "airy_aipe": "crate::airy::airy_aie(x).map(|v| x * v + libm::sqrt(x) * y)",
    "airy_bie": "crate::airy::airy_bipe(x).map(|v| v - libm::sqrt(x) * y)",
    "airy_bipe": "crate::airy::airy_bie(x).map(|v| x * v - libm::sqrt(x) * y)",
    "bessel_j0": "crate::bessel::bessel_j1(x).map(|v| -v)",
    "bessel_j1": "crate::bessel::bessel_j0(x).map(|v| if x == 0.0 { 0.5 } else { v - y / x })",
    "bessel_y0": "crate::bessel::bessel_y1(x).map(|v| -v)",
    "bessel_y1": "crate::bessel::bessel_y0(x).map(|v| v - y / x)",
    "bessel_i0": "crate::bessel::bessel_i1(x)",
    "bessel_i1": "crate::bessel::bessel_i0(x).map(|v| if x == 0.0 { 0.5 } else { v - y / x })",
    "bessel_k0": "crate::bessel::bessel_k1(x).map(|v| -v)",
    "bessel_k1": "crate::bessel::bessel_k0(x).map(|v| -v - y / x)",
}


def wrapper(s: dict, values: list[str], sds: list[str]) -> str:
    """Render a scalar wrapper; tuple wrappers live in the plain modules."""
    if s["count"] > 1:
        return ""
    name, module, params = s["name"], s["module"], s["params"]
    real = [p for p, ty in params if ty == "T"]
    args = ", ".join(f"{p}: Measured<T>" if ty == "T" else f"{p}: {ty}" for p, ty in params)
    plain = ", ".join(f"{p}.value()" if ty == "T" else p for p, ty in params)
    q = "?" if s["fallible"] else ""
    run = (lambda c: f"{c}.ok().map(|r| [r])") if s["fallible"] else (lambda c: f"Some([{c}])")
    call64 = ", ".join(f"*{p}" if ty == "T" else p for p, ty in params)
    example = ", ".join(
        f"m({v}, {d})" if ty == "T" else v
        for (_, ty), v, d in zip(params, values, sds, strict=True)
    )
    names = ", ".join(f'"{p}"' for p in real)
    xv = ", ".join(f"{p}.value().to_f64()" for p in real)
    sd = ", ".join(f"{p}.std_dev().to_f64()" for p in real)
    if name in ANALYTIC:
        expression = ANALYTIC[name]
        derivative = (
            expression.replace(".map(", ".map_or(f64::NAN, ")
            if ".map(" in expression
            else expression + ".unwrap_or(f64::NAN)"
        )
        dx = "x" if re.search(r"\bx\b", expression) else "_x"
        dy = "y" if re.search(r"\by\b", expression) else "_y"
        range_rule = (
            'Some(("x", 0.0, f64::INFINITY))'
            if name == "trig_integral_g"
            or name.endswith(("aie", "aipe", "bie", "bipe"))
            or name.startswith(("bessel_y", "bessel_k"))
            else "None"
        )
        body = f"""    crate::uncertain::unary(
        x, crate::{module}::{name}, &crate::uncertain::Rule {{
        deriv: |{dx}, {dy}| {derivative},
        plain64: crate::{module}::{name}, range: {range_rule}, poles: false,
    }})"""
    else:
        body = f"""    let plain_result = crate::{module}::{name}({plain}){q};
    let (spread, warning) = std_devs(
        |[{", ".join(real)}]: &[f64; {len(real)}]| {{
            {run(f"crate::{module}::{name}::<f64>({call64})")}
        }},
        &[{names}], &[{xv}], &[{sd}],
    )?;
    let [d] = spread;
    let std_dev = T::from_f64(d);
    if !std_dev.is_finite() {{
        return Err(UncertainError::Unavailable(crate::uncertain::Unavailable {{
            reason: "standard deviation is not finite in the result type"
        }}));
    }}
    Ok(Uncertain {{ value: plain_result, std_dev, warning }})"""
    return f"""
/// [`{name}`](crate::{module}::{name}) for independent measured inputs.
///
/// # Usage
/// First-order propagation; value and units are those of the plain function, bit for bit.
/// Discrete counts must have zero standard deviation. Numerical slopes must agree on both sides.
///
/// # Errors
/// Plain errors, or no finite single slope for an input with positive uncertainty.
///
/// # Examples
/// ```
/// use ricemath_special::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_special::uncertain_rest::{name}_u({example}).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`{name}`](crate::{module}::{name}).
pub fn {name}_u<T: Float>({args}) -> Result<Uncertain<T>, UncertainError> {{
{body}
}}
"""


TEST_HEAD = """//! Fixed-seed Monte Carlo checks for all requested uncertainty forms.
use ricemath_special::uncertain::Measured;
struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}
fn check<const N: usize, const M: usize>(
    name: &str, x: [f64; N], u: [f64; N],
    f: impl Fn(&[f64; N]) -> [f64; M], got: [(f64, f64); M],
) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = ([0.0; M], [0.0; M]);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) { *a += s * random.normal(); }
        for (j, v) in f(&y).iter().enumerate() {
            let d = v - centre[j]; sum[j] += d; square[j] += d * d;
        }
    }
    for j in 0..M {
        let spread = libm::sqrt((square[j] - sum[j] * sum[j] / n) / (n - 1.0));
        assert_eq!(got[j].0.to_bits(), centre[j].to_bits(), "{name}: value {j}");
        assert!((got[j].1 - spread).abs() <= 0.05 * spread + 1e-300,
            "{name}: result {j}: {} and {spread}", got[j].1);
    }
}
fn m(v: f64, s: f64) -> Measured<f64> { Measured::new(v, s).unwrap() }
"""


def test(s: dict, values: list[str], sds: list[str]) -> str:
    """Render a Monte Carlo check and exact-input bit checks for both types."""
    name, module, params, count = s["name"], s["module"], s["params"], s["count"]
    # Paired Bessel forms reuse the established exact-order analytic forms.
    real = [i for i, (_, ty) in enumerate(params) if ty == "T" and sds[i] != "-"]
    names = {i: f"a{i}" for i in real}
    plain = ", ".join(f"*{names[i]}" if i in names else values[i] for i in range(len(params)))
    args = ", ".join(
        f"m({v}, {d})" if i in real else v for i, (v, d) in enumerate(zip(values, sds, strict=True))
    )
    path = "uncertain_rest" if count == 1 else module
    unwrap = ".unwrap()" if s["fallible"] else ""
    call = f"ricemath_special::{module}::{name}({plain}){unwrap}"
    output = (
        f"[{call}]"
        if count == 1
        else f"{{ let r = {call}; [{', '.join(f'r.{i}' for i in range(count))}] }}"
    )
    got = (
        "[(r.value, r.std_dev)]"
        if count == 1
        else "[" + ", ".join(f"(r.{i}.value, r.{i}.std_dev)" for i in range(count)) + "]"
    )
    exact = []
    for ty in ("f64", "f32"):
        plain_args = ", ".join(
            f"{v}_{ty}" if pty == "T" else v for (_, pty), v in zip(params, values, strict=True)
        )
        exact_args = ", ".join(
            f"Measured::exact({v}_{ty})" if i in real else (f"{v}_{ty}" if pty == "T" else v)
            for i, ((_, pty), v) in enumerate(zip(params, values, strict=True))
        )
        exact.append(
            f"let p = ricemath_special::{module}::{name}({plain_args}){unwrap};\n"
            f"let r = ricemath_special::{path}::{name}_u({exact_args}).unwrap();"
        )
        for i in range(count):
            r, p = ("r", "p") if count == 1 else (f"r.{i}", f"p.{i}")
            exact.append(
                f"assert_eq!({r}.value.to_bits(), {p}.to_bits()); assert_eq!({r}.std_dev, 0.0);"
            )
    return f"""
#[test]
fn {name}_u_agrees_with_monte_carlo() {{
    let r = ricemath_special::{path}::{name}_u({args}).unwrap();
    let f = |[{", ".join(names.values())}]: &[f64; {len(real)}]| {output};
    check("{name}", [{", ".join(values[i] for i in real)}],
        [{", ".join(sds[i] for i in real)}], f, {got});
    {" ".join(exact)}
}}
"""


def main() -> int:
    """Write or compare the generated source and tests."""
    src, tests = [], []
    for line in (ROOT / "tools/uncertain_rest.tsv").read_text().splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        name, vs, ds = line.split("\t")
        values, sds = (part.split("; ") for part in (vs, ds))
        s = signature(*name.split("::"))
        if not len(values) == len(sds) == len(s["params"]):
            message = f"{name}: argument count differs"
            raise SystemExit(message)
        src.append(wrapper(s, values, sds))
        tests.append(test(s, values, sds))
    bodies = {
        "src/generated/uncertain_rest.rs": HEAD
        + "//! Generated uncertainty forms for independent inputs.\n"
        "use crate::Float;\nuse crate::numeric_slope::std_devs;\n"
        "use crate::uncertain::UncertainError;\n"
        "use num_core::measured::{Measured, Uncertain};\n" + "".join(src),
        "tests/uncertain_rest.rs": HEAD + TEST_HEAD + "".join(tests),
    }
    stale = []
    for filename, body in bodies.items():
        final = subprocess.run(
            [
                "/usr/bin/env",
                "rustfmt",
                "--edition",
                "2024",
                "--emit",
                "stdout",
            ],
            input=body,
            capture_output=True,
            text=True,
            check=True,
        ).stdout
        path = ROOT / filename
        if not path.exists() or path.read_text() != final:
            stale.append(filename)
            if "--check" not in sys.argv:
                path.write_text(final)
    print(
        f"{len(tests)} forms tested; {len(stale)} files "
        + ("stale" if "--check" in sys.argv else "written")
    )
    return int(bool(stale) and "--check" in sys.argv)


if __name__ == "__main__":
    raise SystemExit(main())
