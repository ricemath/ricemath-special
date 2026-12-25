//! The stable helper functions of `ricemath_special::stable`, numbered from `STABLE_BASE`.
//! They are not in the fixture plan registry: the plan tests keep their 48 numbers.
use crate::CallError;
use ricemath_special::Float;
use ricemath_special::stable as s;

/// First number of the stable helpers; number `STABLE_BASE + i` is entry `i` of `STABLE_NAMES`.
pub(crate) const STABLE_BASE: u32 = 100;

/// Function names in number order.
pub(crate) const STABLE_NAMES: [&str; 21] = [
    "log1pexp",
    "log1mexp",
    "logaddexp",
    "logsubexp",
    "logsumexp",
    "logsumexp_weighted",
    "logit",
    "expit",
    "log_expit",
    "xlogy",
    "xlog1py",
    "entr",
    "rel_entr",
    "sinc",
    "sinc_pi",
    "cosm1",
    "exprel",
    "powm1",
    "sqrt1pm1",
    "log1pmx",
    "hypot3",
];

const X: &[&str] = &["x"];
const AB: &[&str] = &["a", "b"];
const XY: &[&str] = &["x", "y"];

/// Core argument names of a stable function, for the error detail.
#[must_use]
pub(crate) fn argument_names(function: u32) -> &'static [&'static str] {
    match function.checked_sub(STABLE_BASE) {
        Some(2 | 3) => AB,
        Some(4) => &["xs"],
        Some(5) => &["xs", "weights"],
        Some(6) => &["p"],
        Some(9 | 10 | 12 | 17) => XY,
        Some(20) => &["x", "y", "z"],
        Some(0 | 1 | 7 | 8 | 11 | 13..=16 | 18 | 19) => X,
        _ => &[],
    }
}

/// Calls a stable function. `args` holds the values; `logsumexp` takes any count and
/// `logsumexp_weighted` takes the values, then as many weights.
///
/// # Errors
/// `BadCall` for an unknown number or a wrong count, `Core` for a core error.
pub(crate) fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), CallError> {
    let id = function - STABLE_BASE.min(function);
    let v: Vec<T> = args.iter().map(|&a| T::from_f64(a)).collect();
    let want = match id {
        0 | 1 | 6..=8 | 11 | 13..=16 | 18 | 19 => 1,
        2 | 3 | 9 | 10 | 12 | 17 => 2,
        20 => 3,
        4 => args.len(),
        5 => 2 * (args.len() / 2),
        _ => return Err(CallError::BadCall("unknown function number")),
    };
    if args.len() != want {
        return Err(CallError::BadCall("wrong argument count"));
    }
    let core = CallError::Core;
    let r = match (id, v.as_slice()) {
        (0, [x]) => s::log1pexp(*x),
        (1, [x]) => s::log1mexp(*x).map_err(core)?,
        (2, [a, b]) => s::logaddexp(*a, *b),
        (3, [a, b]) => s::logsubexp(*a, *b).map_err(core)?,
        (4, xs) => s::logsumexp(xs),
        (5, all) => {
            let (xs, ws) = all.split_at(all.len() / 2);
            let (log, sign) = s::logsumexp_weighted(xs, ws).map_err(core)?;
            out.clear();
            out.push(log.to_f64());
            out.push(sign.to_f64());
            return Ok(());
        }
        (6, [p]) => s::logit(*p).map_err(core)?,
        (7, [x]) => s::expit(*x),
        (8, [x]) => s::log_expit(*x),
        (9, [x, y]) => s::xlogy(*x, *y),
        (10, [x, y]) => s::xlog1py(*x, *y),
        (11, [x]) => s::entr(*x),
        (12, [x, y]) => s::rel_entr(*x, *y),
        (13, [x]) => s::sinc(*x),
        (14, [x]) => s::sinc_pi(*x),
        (15, [x]) => s::cosm1(*x),
        (16, [x]) => s::exprel(*x),
        (17, [x, y]) => s::powm1(*x, *y).map_err(core)?,
        (18, [x]) => s::sqrt1pm1(*x).map_err(core)?,
        (19, [x]) => s::log1pmx(*x).map_err(core)?,
        (20, [x, y, z]) => s::hypot3(*x, *y, *z),
        _ => return Err(CallError::BadCall("wrong argument count")),
    };
    out.clear();
    out.push(r.to_f64());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_numbers_give_the_core_value() {
        let mut out = Vec::new();
        assert!(call::<f64>(STABLE_BASE, &[1.5], &mut out).is_ok());
        assert_eq!(out, [s::log1pexp(1.5_f64)]);
        assert!(call::<f64>(STABLE_BASE + 4, &[1000.0, 1000.0], &mut out).is_ok());
        assert_eq!(out, [s::logsumexp(&[1000.0_f64, 1000.0])]);
        assert!(call::<f64>(STABLE_BASE + 5, &[0.0, 0.0, 1.0, -3.0], &mut out).is_ok());
        assert_eq!(out.len(), 2);
        assert_eq!(out[1], -1.0);
    }

    #[test]
    fn invalid_input_and_bad_counts_are_errors() {
        let mut out = vec![1.0];
        assert!(matches!(
            call::<f64>(STABLE_BASE + 6, &[2.0], &mut out),
            Err(CallError::Core(_))
        ));
        assert!(matches!(
            call::<f64>(STABLE_BASE + 6, &[], &mut out),
            Err(CallError::BadCall(_))
        ));
        assert!(matches!(
            call::<f64>(STABLE_BASE + 21, &[1.0], &mut out),
            Err(CallError::BadCall(_))
        ));
        assert_eq!(argument_names(STABLE_BASE + 6), ["p"]);
    }
}
