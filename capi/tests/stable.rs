//! The C exports of the stable helpers replay the reference files of tests/data with the tolerance of tests/stable.rs.

use ricemath_special_capi as c;
use std::ptr::null_mut;

macro_rules! table {
    ($mod:ident, $t:ty, $eps:expr, $min:expr, $sfx:literal) => {
        mod $mod {
            use super::*;
            pub const EPS: f64 = $eps;
            pub const MIN_POSITIVE: f64 = $min;
            macro_rules! f {
                ($n:ident, $a:expr, 1) => {{
                    let mut out: $t = 0.0;
                    let code = unsafe { paste($n)(($a[0]) as $t, &mut out, null_mut()) };
                    (code, out as f64)
                }};
            }
            pub fn call(name: &str, a: &[f64]) -> (i32, f64) {
                macro_rules! e1 { ($f:ident) => {{
                    let mut out: $t = 0.0;
                    let code = unsafe { c::$f(a[0] as $t, &mut out, null_mut()) };
                    (code, out as f64) }}; }
                macro_rules! e2 { ($f:ident) => {{
                    let mut out: $t = 0.0;
                    let code = unsafe { c::$f(a[0] as $t, a[1] as $t, &mut out, null_mut()) };
                    (code, out as f64) }}; }
                let _ = $sfx;
                match (name, $sfx) {
                    ("log1pexp", false) => e1!(rm_special_log1pexp), ("log1pexp", true) => e1!(rm_special_log1pexp_f32),
                    ("log1mexp", false) => e1!(rm_special_log1mexp), ("log1mexp", true) => e1!(rm_special_log1mexp_f32),
                    ("logaddexp", false) => e2!(rm_special_logaddexp), ("logaddexp", true) => e2!(rm_special_logaddexp_f32),
                    ("logsubexp", false) => e2!(rm_special_logsubexp), ("logsubexp", true) => e2!(rm_special_logsubexp_f32),
                    ("logit", false) => e1!(rm_special_logit), ("logit", true) => e1!(rm_special_logit_f32),
                    ("expit", false) => e1!(rm_special_expit), ("expit", true) => e1!(rm_special_expit_f32),
                    ("log_expit", false) => e1!(rm_special_log_expit), ("log_expit", true) => e1!(rm_special_log_expit_f32),
                    ("xlogy", false) => e2!(rm_special_xlogy), ("xlogy", true) => e2!(rm_special_xlogy_f32),
                    ("xlog1py", false) => e2!(rm_special_xlog1py), ("xlog1py", true) => e2!(rm_special_xlog1py_f32),
                    ("entr", false) => e1!(rm_special_entr), ("entr", true) => e1!(rm_special_entr_f32),
                    ("rel_entr", false) => e2!(rm_special_rel_entr), ("rel_entr", true) => e2!(rm_special_rel_entr_f32),
                    ("sinc", false) => e1!(rm_special_sinc), ("sinc", true) => e1!(rm_special_sinc_f32),
                    ("sinc_pi", false) => e1!(rm_special_sinc_pi), ("sinc_pi", true) => e1!(rm_special_sinc_pi_f32),
                    ("cosm1", false) => e1!(rm_special_cosm1), ("cosm1", true) => e1!(rm_special_cosm1_f32),
                    ("exprel", false) => e1!(rm_special_exprel), ("exprel", true) => e1!(rm_special_exprel_f32),
                    ("powm1", false) => e2!(rm_special_powm1), ("powm1", true) => e2!(rm_special_powm1_f32),
                    ("sqrt1pm1", false) => e1!(rm_special_sqrt1pm1), ("sqrt1pm1", true) => e1!(rm_special_sqrt1pm1_f32),
                    ("log1pmx", false) => e1!(rm_special_log1pmx), ("log1pmx", true) => e1!(rm_special_log1pmx_f32),
                    ("hypot3", false) => {
                        let mut out: $t = 0.0;
                        let code = unsafe { c::rm_special_hypot3(a[0], a[1], a[2], &mut 0.0, null_mut()) };
                        let _ = code;
                        let code = unsafe { hypot3(a, &mut out) };
                        (code, out as f64)
                    }
                    ("hypot3", true) => {
                        let mut out: $t = 0.0;
                        let code = unsafe { hypot3(a, &mut out) };
                        (code, out as f64)
                    }
                    ("logsumexp", _) => {
                        let xs: Vec<$t> = a.iter().map(|&v| v as $t).collect();
                        let mut out: $t = 0.0;
                        let code = unsafe { lse(xs.as_ptr(), xs.len() as u64, &mut out) };
                        (code, out as f64)
                    }
                    _ => panic!("unknown function {name}"),
                }
            }
        }
    };
}
