//! Writes the validation report (JSON) of every public function to the path in the first argument.
//!
//! Each function is replayed over its fixture rows for `f64` and `f32`, using the same route
//! calculations as the test helper with checked fields and error returns. A written report
//! means every row passed. `worst` is the largest route O error in units of `eps * scale`.
//! The output is deterministic.

#![expect(
    clippy::indexing_slicing,
    reason = "stays: the table closures read arguments `a[0]`, `a[1]` of a row whose column \
              layout the macros fix"
)]

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

use ricemath_special::{
    Error, airy, bessel, bessel_zeros, expint_ei, faddeeva, fresnel, lambert_w, polylog, stable,
    trig_integrals,
};
use ricemath_special::{
    Float, beta, beta_inc, beta_inc_inv, dawson, digamma, erf, erf_inv, erfc, erfc_inv, erfcx,
    gamma, gamma_p, gamma_p_inv, gamma_q, gamma_q_inv, gamma_ratio, gamma_sign, ln_beta, ln_gamma,
    pochhammer, trigamma,
};

/// The order of a fixture row as an integer of the type `N`. An order that is not a whole
/// number in the range of `N` is an error: a whole `f64` prints without a fraction, so the
/// text form is exact and needs no cast.
fn order<N: core::str::FromStr>(v: f64) -> Result<N, Error> {
    format!("{v}").parse().map_err(|_| Error::InvalidInput {
        name: "n",
        reason: "the order is not a whole number in range",
    })
}

/// A fill function of the Bessel module, called for the order and the argument of a row.
fn fill<T: Float>(a: &[T], f: fn(T, &mut [T]) -> Result<(), Error>) -> Result<T, Error> {
    let n: usize = order(a[0].to_f64())?;
    let mut out = vec![T::ZERO; n + 1];
    f(a[1], &mut out)?;
    Ok(out[n])
}

/// The `k`-th zero of `J_n` from the fill form.
fn j_zeros(n: u32, k: u32) -> Result<f64, Error> {
    let mut out = vec![0.0; k as usize];
    bessel_zeros::bessel_j_zeros(n, &mut out)?;
    Ok(out[k as usize - 1])
}

// The report does not compare two values: this names the one helper that it does not call, so
// that the unchanged test module gives no dead-code warning here.
#[cfg(test)]
const _: fn(f64, f64, f64) -> bool = common::close::<f64>;

/// Argument `i` of a fixture row. A missing argument is NaN, which fails a value row.
fn arg<T: Float>(a: &[T], i: usize) -> T {
    a.get(i).copied().unwrap_or_else(|| T::from_f64(f64::NAN))
}

/// One line of the report.
fn line(function: &str, kind: &str, r: replay::Report) -> String {
    format!(
        "  {{\"function\": \"{function}\", \"type\": \"{kind}\", \"rows\": {}, \
         \"error_rows\": {}, \"worst\": {:.3e}}}",
        r.rows, r.error_rows, r.worst
    )
}

/// Replays one function of the given argument positions for `f64`, then for `f32`.
macro_rules! entry {
    ($lines:ident, $function:ident($($i:literal),+)) => {
        let name = stringify!($function);
        let r = replay::run::<f64, _>(name, |a| $function($(arg(a, $i)),+))?;
        #[cfg(test)]
        compare_reference(r, common::replay::<f64, _>(name, |a| $function($(arg(a, $i)),+)));
        $lines.push(line(name, "f64", r));
        let r = replay::run::<f32, _>(name, |a| $function($(arg(a, $i)),+))?;
        #[cfg(test)]
        compare_reference(r, common::replay::<f32, _>(name, |a| $function($(arg(a, $i)),+)));
        $lines.push(line(name, "f32", r));
    };
}

/// An entry of a table of the `more` module, for `f64` and `f32`: `$run` takes the file names
/// and the other arguments, then the closure.
macro_rules! both {
    ($l:ident, $name:literal, $run:ident, ($($arg:expr),*), |$a:ident| $body:expr) => {
        $l.push(line($name, "f64", more::$run::<f64, _>($($arg,)* |$a| $body)?));
        $l.push(line($name, "f32", more::$run::<f32, _>($($arg,)* |$a| $body)?));
    };
}

/// The same for the tables that exist for `f64` only.
macro_rules! only64 {
    ($l:ident, $name:literal, $run:ident, ($($arg:expr),*), |$a:ident| $body:expr) => {
        $l.push(line($name, "f64", more::$run::<f64, _>($($arg,)* |$a| $body)?));
    };
}

/// The Airy and Bessel tables: one function of the same file pair for both types.
macro_rules! airy {
    ($l:ident, $name:literal, |$a:ident| $body:expr) => {
        both!(
            $l,
            $name,
            oracle,
            (("airy/airy.tsv", "airy/airy_f32.tsv"), $name, &["x"], 1e-8),
            |$a| $body
        );
    };
}

macro_rules! bessel {
    ($l:ident, $name:literal, $columns:expr, |$a:ident| $body:expr) => {
        both!(
            $l,
            $name,
            oracle,
            (
                ("bessel/bessel.tsv", "bessel/bessel_f32.tsv"),
                $name,
                $columns,
                1e-9
            ),
            |$a| $body
        );
    };
}

#[cfg(test)]
fn compare_reference(got: replay::Report, reference: common::Report) {
    assert_eq!(
        (got.rows, got.error_rows, got.x_rows, got.mono_steps),
        (
            reference.rows,
            reference.error_rows,
            reference.x_rows,
            reference.mono_steps
        )
    );
    assert_eq!(got.worst.to_bits(), reference.worst.to_bits());
}

fn jy_bound(nu: f64, x: f64) -> f64 {
    let a = nu.abs();
    if (nu - nu.round()).abs() < 1e-12 {
        1e-14
    } else if a >= 1.0 && x >= 0.5 * a && x <= 2.0 * a {
        1e-13
    } else {
        2.2e-15
    }
}
fn jy_supported(nu: f64, x: f64) -> bool {
    let d = (nu - nu.round()).abs();
    d < 1e-12 || (d >= 0.25 && x <= 1.5 * (nu.abs() + 1.0).sqrt())
}
fn ik_bound(nu: f64, x: f64) -> f64 {
    let a = nu.abs();
    if a >= 1.0 && x >= 0.5 * a && x <= 2.0 * a {
        1e-13
    } else {
        5e-15
    }
}
fn ik_supported(_: f64, _: f64) -> bool {
    true
}

/// Entries of group 1, in the order of the modules in `src/lib.rs`.
fn entries_part_1(l: &mut Vec<String>) -> Result<(), Box<dyn core::error::Error>> {
    entry!(l, beta(0, 1));
    entry!(l, ln_beta(0, 1));
    entry!(l, beta_inc_inv(0, 1, 2));
    entry!(l, erf(0));
    entry!(l, erfc(0));
    entry!(l, erf_inv(0));
    entry!(l, erfc_inv(0));
    entry!(l, erfcx(0));
    entry!(l, dawson(0));
    entry!(l, gamma(0));
    entry!(l, ln_gamma(0));
    entry!(l, gamma_sign(0));
    entry!(l, gamma_p_inv(0, 1));
    entry!(l, gamma_q_inv(0, 1));
    entry!(l, gamma_ratio(0, 1));
    entry!(l, pochhammer(0, 1));
    entry!(l, beta_inc(0, 1, 2));
    entry!(l, gamma_p(0, 1));
    entry!(l, gamma_q(0, 1));
    entry!(l, digamma(0));
    entry!(l, trigamma(0));

    // Airy functions (src/airy.rs).
    airy!(l, "airy", |a| airy::airy(a[0]).map(|v| v.0));
    airy!(l, "airy_ai", |a| airy::airy_ai(a[0]));
    l.push(line(
        "airy_ai_zeros",
        "f64",
        more::airy_zeros("airy_ai_zeros", "ai", airy::airy_ai_zeros::<f64>)?,
    ));
    airy!(l, "airy_aie", |a| airy::airy_aie(a[0]));
    airy!(l, "airy_aip", |a| airy::airy_aip(a[0]));
    l.push(line(
        "airy_aip_zeros",
        "f64",
        more::airy_zeros("airy_aip_zeros", "aip", airy::airy_aip_zeros::<f64>)?,
    ));
    airy!(l, "airy_aipe", |a| airy::airy_aipe(a[0]));
    airy!(l, "airy_bi", |a| airy::airy_bi(a[0]));
    l.push(line(
        "airy_bi_zeros",
        "f64",
        more::airy_zeros("airy_bi_zeros", "bi", airy::airy_bi_zeros::<f64>)?,
    ));
    airy!(l, "airy_bie", |a| airy::airy_bie(a[0]));
    airy!(l, "airy_bip", |a| airy::airy_bip(a[0]));
    l.push(line(
        "airy_bip_zeros",
        "f64",
        more::airy_zeros("airy_bip_zeros", "bip", airy::airy_bip_zeros::<f64>)?,
    ));
    airy!(l, "airy_bipe", |a| airy::airy_bipe(a[0]));
    airy!(l, "airy_scaled", |a| airy::airy_scaled(a[0]).map(|v| v.0));
    Ok(())
}

/// Entries of group 2, in the order of the modules in `src/lib.rs`.
fn entries_part_2(l: &mut Vec<String>) -> Result<(), Box<dyn core::error::Error>> {
    // Bessel functions of integer order (src/bessel.rs).
    bessel!(l, "bessel_i0", &["x"], |a| bessel::bessel_i0(a[0]));
    bessel!(l, "bessel_i0e", &["x"], |a| bessel::bessel_i0e(a[0]));
    bessel!(l, "bessel_i1", &["x"], |a| bessel::bessel_i1(a[0]));
    bessel!(l, "bessel_i1e", &["x"], |a| bessel::bessel_i1e(a[0]));
    bessel!(l, "bessel_j0", &["x"], |a| bessel::bessel_j0(a[0]));
    bessel!(l, "bessel_j1", &["x"], |a| bessel::bessel_j1(a[0]));
    bessel!(l, "bessel_k0", &["x"], |a| bessel::bessel_k0(a[0]));
    bessel!(l, "bessel_k0e", &["x"], |a| bessel::bessel_k0e(a[0]));
    bessel!(l, "bessel_k1", &["x"], |a| bessel::bessel_k1(a[0]));
    bessel!(l, "bessel_k1e", &["x"], |a| bessel::bessel_k1e(a[0]));
    bessel!(l, "bessel_y0", &["x"], |a| bessel::bessel_y0(a[0]));
    bessel!(l, "bessel_y1", &["x"], |a| bessel::bessel_y1(a[0]));
    bessel!(l, "bessel_in", &["n", "x"], |a| bessel::bessel_in(
        order(a[0].to_f64())?,
        a[1]
    ));
    bessel!(l, "bessel_ine", &["n", "x"], |a| bessel::bessel_ine(
        order(a[0].to_f64())?,
        a[1]
    ));
    bessel!(l, "bessel_jn", &["n", "x"], |a| bessel::bessel_jn(
        order(a[0].to_f64())?,
        a[1]
    ));
    bessel!(l, "bessel_kn", &["n", "x"], |a| bessel::bessel_kn(
        order(a[0].to_f64())?,
        a[1]
    ));
    bessel!(l, "bessel_kne", &["n", "x"], |a| bessel::bessel_kne(
        order(a[0].to_f64())?,
        a[1]
    ));
    bessel!(l, "bessel_yn", &["n", "x"], |a| bessel::bessel_yn(
        order(a[0].to_f64())?,
        a[1]
    ));
    bessel!(l, "bessel_i_fill", &["n", "x"], |a| fill(
        a,
        bessel::bessel_i_fill
    ));
    bessel!(l, "bessel_ie_fill", &["n", "x"], |a| fill(
        a,
        bessel::bessel_ie_fill
    ));
    bessel!(l, "bessel_j_fill", &["n", "x"], |a| fill(
        a,
        bessel::bessel_j_fill
    ));
    bessel!(l, "bessel_k_fill", &["n", "x"], |a| fill(
        a,
        bessel::bessel_k_fill
    ));
    bessel!(l, "bessel_ke_fill", &["n", "x"], |a| fill(
        a,
        bessel::bessel_ke_fill
    ));
    bessel!(l, "bessel_y_fill", &["n", "x"], |a| fill(
        a,
        bessel::bessel_y_fill
    ));
    Ok(())
}

/// Entries of group 3, in the order of the modules in `src/lib.rs`.
fn entries_part_3(l: &mut Vec<String>) -> Result<(), Box<dyn core::error::Error>> {
    // Zeros of Bessel functions (src/bessel_zeros.rs).
    l.push(line(
        "bessel_j_prime_zero",
        "f64",
        more::bessel_zeros(
            "bessel_j_prime_zero",
            bessel_zeros::bessel_j_prime_zero::<f64>,
        )?,
    ));
    l.push(line(
        "bessel_j_zero",
        "f64",
        more::bessel_zeros("bessel_j_zero", bessel_zeros::bessel_j_zero::<f64>)?,
    ));
    l.push(line(
        "bessel_j_zeros",
        "f64",
        more::bessel_zeros("bessel_j_zeros", j_zeros)?,
    ));
    l.push(line(
        "bessel_y_zero",
        "f64",
        more::bessel_zeros("bessel_y_zero", bessel_zeros::bessel_y_zero::<f64>)?,
    ));
    Ok(())
}

/// Entries of group 4, in the order of the modules in `src/lib.rs`.
fn entries_part_4(l: &mut Vec<String>) -> Result<(), Box<dyn core::error::Error>> {
    // Bessel functions of real order (src/bessel_real.rs): tables for f64 only; the bounds and
    // the listed region are those of tests/bessel_real_jy.rs and tests/bessel_real_ik.rs.
    use ricemath_special::bessel_real as br;
    let jy = "bessel_real/jy.tsv";
    let ik = "bessel_real/ik.tsv";
    let pair = |r: Result<(f64, f64), Error>| match r {
        Ok((a, b)) => vec![Ok(a), Ok(b)],
        Err(e) => vec![Err(e), Err(e)],
    };
    let v = |f: Result<f64, Error>| vec![f];
    l.push(line(
        "bessel_i_nu",
        "f64",
        more::real_order(ik, "bessel_i_nu", &["i"], ik_bound, ik_supported, |n, x| {
            v(br::bessel_i_nu(n, x))
        })?,
    ));
    l.push(line(
        "bessel_i_nu_scaled",
        "f64",
        more::real_order(
            ik,
            "bessel_i_nu_scaled",
            &["is"],
            ik_bound,
            ik_supported,
            |n, x| v(br::bessel_i_nu_scaled(n, x)),
        )?,
    ));
    l.push(line(
        "bessel_ik_nu",
        "f64",
        more::real_order(
            ik,
            "bessel_ik_nu",
            &["i", "k"],
            ik_bound,
            ik_supported,
            |n, x| pair(br::bessel_ik_nu(n, x)),
        )?,
    ));
    l.push(line(
        "bessel_j_nu",
        "f64",
        more::real_order(jy, "bessel_j_nu", &["j"], jy_bound, jy_supported, |n, x| {
            v(br::bessel_j_nu(n, x))
        })?,
    ));
    Ok(())
}

/// Entries of the real-order tables, second part.
fn entries_part_4b(l: &mut Vec<String>) -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_special::bessel_real as br;
    let jy = "bessel_real/jy.tsv";
    let ik = "bessel_real/ik.tsv";
    let pair = |r: Result<(f64, f64), Error>| match r {
        Ok((a, b)) => vec![Ok(a), Ok(b)],
        Err(e) => vec![Err(e), Err(e)],
    };
    let v = |f: Result<f64, Error>| vec![f];
    l.push(line(
        "bessel_jy_nu",
        "f64",
        more::real_order(
            jy,
            "bessel_jy_nu",
            &["j", "y"],
            jy_bound,
            jy_supported,
            |n, x| pair(br::bessel_jy_nu(n, x)),
        )?,
    ));
    l.push(line(
        "bessel_k_nu",
        "f64",
        more::real_order(ik, "bessel_k_nu", &["k"], ik_bound, ik_supported, |n, x| {
            v(br::bessel_k_nu(n, x))
        })?,
    ));
    l.push(line(
        "bessel_k_nu_scaled",
        "f64",
        more::real_order(
            ik,
            "bessel_k_nu_scaled",
            &["ks"],
            ik_bound,
            ik_supported,
            |n, x| v(br::bessel_k_nu_scaled(n, x)),
        )?,
    ));
    l.push(line(
        "bessel_y_nu",
        "f64",
        more::real_order(jy, "bessel_y_nu", &["y"], jy_bound, jy_supported, |n, x| {
            v(br::bessel_y_nu(n, x))
        })?,
    ));
    Ok(())
}

/// Entries of group 5, in the order of the modules in `src/lib.rs`.
fn entries_part_5(l: &mut Vec<String>) -> Result<(), Box<dyn core::error::Error>> {
    // The exponential integral Ei (src/expint_ei.rs): a table for f64 only.
    only64!(
        l,
        "expint_ei",
        oracle,
        (("ei/ei.tsv", "ei/ei.tsv"), "expint_ei", &["x"], f64::NAN),
        |a| expint_ei::expint_ei(a[0])
    );
    // Complex error functions (src/faddeeva.rs).
    both!(l, "erf_complex", complex, ("erf_complex"), |a| {
        faddeeva::erf_complex(a[0], a[1])
    });
    both!(l, "erfc_complex", complex, ("erfc_complex"), |a| {
        faddeeva::erfc_complex(a[0], a[1])
    });
    both!(l, "erfi_complex", complex, ("erfi_complex"), |a| {
        faddeeva::erfi_complex(a[0], a[1])
    });
    // Bose-Einstein integral (src/polylog.rs): a table for f64 only.
    l.push(line(
        "bose_einstein",
        "f64",
        more::polylog("bose_einstein", polylog::bose_einstein::<f64>)?,
    ));
    // Stable forms (src/stable.rs).
    both!(l, "cosm1", stable, ("cosm1"), |a| stable::cosm1(a[0]));
    both!(l, "entr", stable, ("entr"), |a| stable::entr(a[0]));
    // Part 2: spherical Bessel functions (src/bessel.rs).
    bessel!(l, "spherical_bessel_j", &["n", "x"], |a| {
        bessel::spherical_bessel_j(order(a[0].to_f64())?, a[1])
    });
    bessel!(l, "spherical_bessel_y", &["n", "x"], |a| {
        bessel::spherical_bessel_y(order(a[0].to_f64())?, a[1])
    });
    // The other exponential integrals (src/expint_ei.rs): a table for f64 only.
    macro_rules! ei {
        ($name:literal, $f:path) => {
            only64!(
                l,
                $name,
                oracle,
                (("ei/ei.tsv", "ei/ei.tsv"), $name, &["x"], f64::NAN),
                |a| $f(a[0])
            );
        };
    }
    ei!("expint_ei_scaled", expint_ei::expint_ei_scaled);
    ei!("expint_ein", expint_ei::expint_ein);
    ei!("log_integral", expint_ei::log_integral);
    ei!("log_integral_offset", expint_ei::log_integral_offset);
    // The Faddeeva function and the Voigt profile (src/faddeeva.rs).
    both!(l, "faddeeva_w", complex, ("faddeeva_w"), |a| {
        faddeeva::faddeeva_w(a[0], a[1])
    });
    // The Voigt profile and its derivatives are real: the pair helper gets a zero imaginary part
    // that the table does not hold (its column `o2` is "-").
    macro_rules! voigt {
        ($name:literal, $f:path) => {
            both!(l, $name, complex, ($name), |a| $f(a[0], a[1], a[2])
                .map(|v| (v, v - v)));
        };
    }
    voigt!("voigt_profile", faddeeva::voigt_profile);
    voigt!("voigt_profile_dx", faddeeva::voigt_profile_dx);
    voigt!("voigt_profile_dsigma", faddeeva::voigt_profile_dsigma);
    voigt!("voigt_profile_dgamma", faddeeva::voigt_profile_dgamma);
    Ok(())
}

/// Entries of group 6, in the order of the modules in `src/lib.rs`.
fn entries_part_6(l: &mut Vec<String>) -> Result<(), Box<dyn core::error::Error>> {
    // Fresnel integrals and the trigonometric integrals (src/fresnel.rs, src/trig_integrals.rs).
    macro_rules! trig {
        ($name:literal, $f:path) => {
            l.push(line($name, "f64", more::trig($name, |x| $f(x))?));
        };
    }
    trig!("fresnel_c", fresnel::fresnel_c);
    trig!("fresnel_s", fresnel::fresnel_s);
    trig!("fresnel_f", fresnel::fresnel_f);
    trig!("fresnel_g", fresnel::fresnel_g);
    trig!("sin_integral", trig_integrals::sin_integral);
    trig!("sin_integral_si", trig_integrals::sin_integral_si);
    trig!("sinh_integral", trig_integrals::sinh_integral);
    trig!("trig_integral_f", trig_integrals::trig_integral_f);
    trig!("trig_integral_g", trig_integrals::trig_integral_g);
    l.push(line(
        "fresnel",
        "f64",
        more::trig_pair("fresnel", fresnel::fresnel::<f64>)?,
    ));
    l.push(line(
        "sin_cos_integral",
        "f64",
        more::trig_pair("sin_cos_integral", trig_integrals::sin_cos_integral::<f64>)?,
    ));
    // Lambert W and Wright omega (src/lambert_w.rs).
    macro_rules! lambert {
        ($name:literal, $f:path) => {
            both!(
                l,
                $name,
                oracle,
                (
                    ("lambert_w/lambert_w.tsv", "lambert_w/lambert_w_f32.tsv"),
                    $name,
                    &["x"],
                    1e-8
                ),
                |a| $f(a[0])
            );
        };
    }
    lambert!("lambert_w0", lambert_w::lambert_w0);
    lambert!("lambert_wm1", lambert_w::lambert_wm1);
    lambert!("wright_omega", lambert_w::wright_omega);
    lambert!("lambert_w0_prime", lambert_w::lambert_w0_prime);
    lambert!("lambert_wm1_prime", lambert_w::lambert_wm1_prime);
    lambert!("wright_omega_prime", lambert_w::wright_omega_prime);
    lambert!("lambert_w0_branch", lambert_w::lambert_w0_branch);
    lambert!("lambert_wm1_branch", lambert_w::lambert_wm1_branch);
    lambert!(
        "lambert_w0_prime_branch",
        lambert_w::lambert_w0_prime_branch
    );
    lambert!(
        "lambert_wm1_prime_branch",
        lambert_w::lambert_wm1_prime_branch
    );
    Ok(())
}

/// Entries of group 7, in the order of the modules in `src/lib.rs`.
fn entries_part_7(l: &mut Vec<String>) -> Result<(), Box<dyn core::error::Error>> {
    // Polylogarithm and Fermi-Dirac integrals (src/polylog.rs): tables for f64 only.
    l.push(line(
        "polylog",
        "f64",
        more::polylog("polylog", polylog::polylog::<f64>)?,
    ));
    l.push(line(
        "fermi_dirac",
        "f64",
        more::polylog("fermi_dirac", polylog::fermi_dirac::<f64>)?,
    ));
    l.push(line(
        "fermi_dirac_minus_half",
        "f64",
        more::polylog("fermi_dirac_minus_half", |_, x| {
            polylog::fermi_dirac_minus_half(x)
        })?,
    ));
    l.push(line(
        "fermi_dirac_half",
        "f64",
        more::polylog("fermi_dirac_half", |_, x| polylog::fermi_dirac_half(x))?,
    ));
    l.push(line(
        "fermi_dirac_three_halves",
        "f64",
        more::polylog("fermi_dirac_three_halves", |_, x| {
            polylog::fermi_dirac_three_halves(x)
        })?,
    ));
    // Stable forms (src/stable.rs). A function with an error return answers NaN here, as the
    // table marks an invalid input `ERR`.
    macro_rules! stable1 {
        ($name:literal, $f:path) => {
            both!(l, $name, stable, ($name), |a| $f(a[0]));
        };
    }
    macro_rules! stable2 {
        ($name:literal, $f:path) => {
            both!(l, $name, stable, ($name), |a| $f(a[0], a[1]));
        };
    }
    macro_rules! stable1r {
        ($name:literal, $f:path) => {
            both!(l, $name, stable, ($name), |a| $f(a[0])
                .unwrap_or_else(|_| Float::from_f64(f64::NAN)));
        };
    }
    macro_rules! stable2r {
        ($name:literal, $f:path) => {
            both!(l, $name, stable, ($name), |a| $f(a[0], a[1])
                .unwrap_or_else(|_| Float::from_f64(f64::NAN)));
        };
    }
    stable1!("expit", stable::expit);
    stable1!("exprel", stable::exprel);
    both!(l, "hypot3", stable, ("hypot3"), |a| stable::hypot3(
        a[0], a[1], a[2]
    ));
    stable1r!("log1mexp", stable::log1mexp);
    stable1!("log1pexp", stable::log1pexp);
    stable1r!("log1pmx", stable::log1pmx);
    stable1!("log_expit", stable::log_expit);
    stable2!("logaddexp", stable::logaddexp);
    stable1r!("logit", stable::logit);
    stable2r!("logsubexp", stable::logsubexp);
    both!(
        l,
        "logsumexp",
        stable,
        ("logsumexp"),
        |a| stable::logsumexp(a)
    );
    stable2r!("powm1", stable::powm1);
    stable2!("rel_entr", stable::rel_entr);
    stable1!("sinc", stable::sinc);
    stable1!("sinc_pi", stable::sinc_pi);
    stable1r!("sqrt1pm1", stable::sqrt1pm1);
    stable2!("xlog1py", stable::xlog1py);
    stable2!("xlogy", stable::xlogy);
    Ok(())
}

/// Entries of group 8, in the order of the modules in `src/lib.rs`.
fn entries_part_8(l: &mut Vec<String>) -> Result<(), Box<dyn core::error::Error>> {
    // Kummer functions (src/hyp1f1.rs): tables for f64 only; the bounds and the documented
    // refusals are those of tests/hyp1f1.rs and tests/hyperu.rs.
    {
        use more::Rule;
        use ricemath_special::hyp1f1 as k;
        fn whole(v: f64) -> bool {
            (v - v.round()).abs() == 0.0
        }
        fn m_refused(a: f64, _b: f64, x: f64) -> bool {
            (a <= -25.0 && (5.0..=400.0).contains(&x))
                || (a >= 20.0 && (-400.0..=-5.0).contains(&x))
        }
        fn u_refused(a: f64, b: f64, x: f64) -> bool {
            let c = a - b + 1.0;
            if (a <= 0.0 && whole(a)) || (c <= 0.0 && whole(c)) {
                return (-a.min(c) >= 25.0 && x >= 20.0) || x >= 100.0;
            }
            (b - b.round()).abs() < 0.05 || x >= 1.0 || a > 1.0 && x > 0.01
        }
        let table = "hyp1f1/hyp1f1.tsv";
        l.push(line(
            "hyp1f1",
            "f64",
            more::kummer(
                (table, "hyp1f1"),
                "hyp1f1",
                Rule::Relative,
                m_refused,
                |a, b, x| k::hyp1f1(a, b, x).map(|v| (v, 0.0)),
            )?,
        ));
        l.push(line(
            "hyp1f1_regularized",
            "f64",
            more::kummer(
                (table, "hyp1f1_regularized"),
                "hyp1f1_regularized",
                Rule::Regularized,
                m_refused,
                |a, b, x| k::hyp1f1_regularized(a, b, x).map(|v| (v, 0.0)),
            )?,
        ));
        l.push(line(
            "ln_hyp1f1",
            "f64",
            more::kummer(
                (table, "ln_hyp1f1"),
                "ln_hyp1f1",
                Rule::Logarithm,
                m_refused,
                k::ln_hyp1f1,
            )?,
        ));
        l.push(line(
            "hyperu",
            "f64",
            more::kummer(
                ("hyperu/hyperu.tsv", "hyperu"),
                "hyperu",
                Rule::Relative,
                u_refused,
                |a, b, x| k::hyperu(a, b, x).map(|v| (v, 0.0)),
            )?,
        ));
    }
    // The Gauss hypergeometric function (src/hyp2f1.rs): tables for f64 only.
    l.push(line(
        "hyp2f1",
        "f64",
        more::hyp2f1("hyp2f1", ricemath_special::hyp2f1::hyp2f1::<f64>)?,
    ));
    l.push(line(
        "hyp2f1_regularized",
        "f64",
        more::hyp2f1(
            "hyp2f1_regularized",
            ricemath_special::hyp2f1::hyp2f1_regularized::<f64>,
        )?,
    ));
    Ok(())
}

/// Entries of group 9, in the order of the modules in `src/lib.rs`.
fn entries_part_9(l: &mut Vec<String>) -> Result<(), Box<dyn core::error::Error>> {
    // Trigonometric and hyperbolic integrals (src/trig_integrals.rs): a table for f64 only.
    l.push(line(
        "cos_integral",
        "f64",
        more::trig("cos_integral", trig_integrals::cos_integral::<f64>)?,
    ));
    l.push(line(
        "cos_integral_cin",
        "f64",
        more::trig("cos_integral_cin", trig_integrals::cos_integral_cin::<f64>)?,
    ));
    l.push(line(
        "cosh_integral",
        "f64",
        more::trig("cosh_integral", trig_integrals::cosh_integral::<f64>)?,
    ));
    Ok(())
}

/// All entries, in the order of the modules in `src/lib.rs`.
fn entries() -> Result<Vec<String>, Box<dyn core::error::Error>> {
    let mut l = Vec::new();
    entries_part_1(&mut l)?;
    entries_part_2(&mut l)?;
    entries_part_3(&mut l)?;
    entries_part_4(&mut l)?;
    entries_part_4b(&mut l)?;
    entries_part_5(&mut l)?;
    entries_part_6(&mut l)?;
    entries_part_7(&mut l)?;
    entries_part_8(&mut l)?;
    entries_part_9(&mut l)?;
    Ok(l)
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: validation_report <output.json>")?;
    let report = format!("[\n{}\n]\n", entries()?.join(",\n"));
    std::fs::write(path, report)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn checked_replay_rejects_wrong_values_and_missing_functions() {
        // Given broken results, when checked replay runs, then it returns the failed rows.
        let wrong =
            super::replay::run::<f64, _>("gamma", |a| super::gamma(a[0]).map(|v| v * (1.0 + 1e-9)));
        assert!(wrong.unwrap_err().to_string().contains("failed rows"));
        let nan = super::replay::run::<f64, _>("gamma", |_| Ok(f64::NAN));
        assert!(nan.unwrap_err().to_string().contains("failed rows"));
        let missing = super::replay::run::<f64, _>("missing", |_| Ok(0.0));
        assert!(
            missing
                .unwrap_err()
                .to_string()
                .contains("no rows of missing")
        );
    }

    #[test]
    fn report_covers_every_function_and_matches_committed_bytes() {
        // Given all public functions, replay both types and check the committed report.
        let functions = [
            "beta",
            "ln_beta",
            "beta_inc_inv",
            "erf",
            "erfc",
            "erf_inv",
            "erfc_inv",
            "erfcx",
            "dawson",
            "gamma",
            "ln_gamma",
            "gamma_sign",
            "gamma_p_inv",
            "gamma_q_inv",
            "gamma_ratio",
            "pochhammer",
            "beta_inc",
            "gamma_p",
            "gamma_q",
            "digamma",
            "trigamma",
        ];
        let lines = super::entries().unwrap();
        assert!(lines.len() > 42);
        for (line, (function, kind)) in lines.iter().zip(
            functions
                .iter()
                .flat_map(|name| [(name, "f64"), (name, "f32")]),
        ) {
            assert!(line.starts_with(&format!(
                "  {{\"function\": \"{function}\", \"type\": \"{kind}\","
            )));
        }
        assert_eq!(
            format!("[\n{}\n]\n", lines.join(",\n")),
            include_str!("../docs/validation-report.json")
        );
    }
}

/// Checked fixture replay for the command-line report. The test helper remains the
/// reference for identical route calculations, but deliberately panics on malformed data.
mod replay {
    use std::collections::HashMap;
    use std::io::Write;

    use ricemath_special::{Error, Float};

    type Failure = Box<dyn core::error::Error>;

    #[derive(Clone, Copy, Debug, Default)]
    pub(super) struct Report {
        pub rows: usize,
        pub error_rows: usize,
        pub x_rows: usize,
        pub mono_steps: usize,
        pub worst: f64,
    }

    struct Table {
        name: &'static str,
        columns: Vec<String>,
        rows: Vec<Vec<String>>,
    }

    impl Table {
        fn read<T: Float>() -> Result<Self, Failure> {
            let name = if T::MANTISSA_DIGITS == 53 {
                "values.tsv"
            } else {
                "values_f32.tsv"
            };
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(name);
            let text = std::fs::read_to_string(path)?;
            let mut lines = text.lines().filter(|l| !l.starts_with('#'));
            let columns: Vec<String> = lines
                .next()
                .ok_or("no column line")?
                .split('\t')
                .map(str::to_string)
                .collect();
            let rows: Vec<Vec<String>> = lines
                .map(|l| l.split('\t').map(str::to_string).collect())
                .collect();
            if rows.iter().any(|r| r.len() != columns.len()) {
                return Err(format!("{name}: bad row length").into());
            }
            Ok(Self {
                name,
                columns,
                rows,
            })
        }

        fn field<'a>(&self, row: &'a [String], column: &str) -> Result<&'a str, Failure> {
            let index = self
                .columns
                .iter()
                .position(|c| c == column)
                .ok_or_else(|| format!("{}: no column {column}", self.name))?;
            row.get(index)
                .map(String::as_str)
                .ok_or_else(|| format!("{}: missing field {column}", self.name).into())
        }
    }

    fn within(error: f64, bound: f64) -> bool {
        error <= bound
    }

    fn number(field: &str) -> Result<f64, Failure> {
        Ok(field.parse()?)
    }

    fn optional(field: &str) -> Result<Option<f64>, Failure> {
        if field == "-" {
            Ok(None)
        } else {
            number(field).map(Some)
        }
    }

    fn arguments<T: Float>(t: &Table, row: &[String]) -> Result<Vec<T>, Failure> {
        let mut args = Vec::new();
        for column in ["a1", "a2", "a3"] {
            if let Some(value) = optional(t.field(row, column)?)? {
                args.push(T::from_f64(value));
            }
        }
        Ok(args)
    }

    struct Values {
        value: f64,
        bound: f64,
    }

    fn check_value<T: Float>(
        t: &Table,
        row: &[String],
        value: f64,
        at: &str,
        report: &mut Report,
        failures: &mut Vec<String>,
    ) -> Result<Values, Failure> {
        let o = number(t.field(row, "o")?)?;
        let y = value;
        let unit = T::EPSILON.to_f64() * number(t.field(row, "scale")?)?;
        let bound = number(t.field(row, "k")?)? * unit;
        if unit > 0.0 {
            report.worst = report.worst.max((y - o).abs() / unit);
        }
        if !within((y - o).abs(), bound) {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {o:e}, error {:e}, bound {bound:e}",
                (y - o).abs()
            ));
        }
        if let Some(x) = optional(t.field(row, "x")?)? {
            report.x_rows += 1;
            if !within((y - x).abs(), bound + (x - o).abs()) {
                failures.push(format!("{at}: route X: got {y:e}, scipy {x:e}"));
            }
        }
        Ok(Values { value: y, bound })
    }

    fn check_monotonic(
        t: &Table,
        row: &[String],
        values: &Values,
        at: &str,
        report: &mut Report,
        last: &mut HashMap<String, (f64, f64)>,
        failures: &mut Vec<String>,
    ) -> Result<(), Failure> {
        let direction = t.field(row, "mono")?;
        let group = t.field(row, "group")?;
        let (y, bound) = (values.value, values.bound);
        if direction != "-" {
            if let Some(&(py, pb)) = last.get(group) {
                report.mono_steps += 1;
                let step = if direction == "up" { y - py } else { py - y };
                if !within(-step, 2.0 * bound.max(pb)) {
                    failures.push(format!("{at}: route P: not {direction}: {py:e} then {y:e}"));
                }
            }
            last.insert(group.to_string(), (y, bound));
        }
        Ok(())
    }

    pub(super) fn run<T: Float, F: Fn(&[T]) -> Result<T, Error>>(
        function: &str,
        f: F,
    ) -> Result<Report, Failure> {
        let t = Table::read::<T>()?;
        let mut report = Report::default();
        let mut failures = Vec::new();
        let mut last = HashMap::new();
        for row in &t.rows {
            if t.field(row, "function")? != function {
                continue;
            }
            report.rows += 1;
            let at = format!(
                "{} {function}({}, {}, {})",
                t.name,
                t.field(row, "a1")?,
                t.field(row, "a2")?,
                t.field(row, "a3")?
            );
            let got = f(&arguments::<T>(&t, row)?);
            let error = t.field(row, "error")?;
            if error != "-" {
                report.error_rows += 1;
                let ok = match error.strip_prefix("InvalidInput:") {
                    Some(want) => {
                        matches!(got, Err(Error::InvalidInput { name, .. }) if name == want)
                    }
                    None => matches!(got, Err(Error::NoValue { .. })),
                };
                if !ok {
                    failures.push(format!("{at}: expected {error}, got {got:?}"));
                }
                continue;
            }
            let y = match got {
                Ok(y) => y.to_f64(),
                Err(err) => {
                    let o = number(t.field(row, "o")?)?;
                    failures.push(format!("{at}: expected {o:e}, got the error {err:?}"));
                    continue;
                }
            };
            let values = check_value::<T>(&t, row, y, &at, &mut report, &mut failures)?;
            check_monotonic(&t, row, &values, &at, &mut report, &mut last, &mut failures)?;
        }
        if report.rows == 0 {
            return Err(format!("{}: no rows of {function}", t.name).into());
        }
        if !failures.is_empty() {
            return Err(format!(
                "{}: {} failed rows:\n{}",
                t.name,
                failures.len(),
                failures.join("\n")
            )
            .into());
        }
        writeln!(std::io::stderr(), "{} {function}: {report:?}", t.name)?;
        Ok(report)
    }

    #[cfg(test)]
    mod tests {
        use super::{Table, number, optional, within};

        #[test]
        fn malformed_fields_return_errors_and_nan_fails_bounds() {
            // Given malformed fields, when they are read, then checked access returns errors.
            let table = Table {
                name: "malformed",
                columns: vec!["a1".to_string()],
                rows: Vec::new(),
            };
            assert!(table.field(&[], "a1").is_err());
            assert!(table.field(&[], "missing").is_err());
            assert!(number("invalid").is_err());
            assert!(optional("invalid").is_err());
            assert_eq!(optional("-").unwrap(), None);
            assert!(!within(f64::NAN, 1.0));
            assert!(!within(1.0, f64::NAN));
            assert!(within(1.0, 1.0));
        }
    }
}

/// Checked replay of the other reference tables (`tests/data/`). Each function uses the same
/// columns and the same bound as its own test in `tests/`. `worst` is the largest error in
/// units of `eps * scale`, with the scale of the row (the magnitude of the expected value
/// where the table has no scale column).
mod more {
    use ricemath_special::{Error, Float};

    use super::replay::Report;

    type Failure = Box<dyn core::error::Error>;

    /// The rows of a data file: the column names and the rows without comment lines.
    struct Data {
        name: String,
        columns: Vec<String>,
        rows: Vec<Vec<String>>,
    }

    impl Data {
        fn read<T: Float>(file64: &str, file32: &str) -> Result<Self, Failure> {
            let name = if T::MANTISSA_DIGITS == 53 {
                file64
            } else {
                file32
            };
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/data")
                .join(name);
            let text = std::fs::read_to_string(path)?;
            // The column names are the first line, or the comment line "# function ..." of a
            // table that has no line of names.
            let named = text
                .lines()
                .find_map(|l| l.strip_prefix("# function\t"))
                .map(|l| format!("function\t{l}"));
            let mut lines = text.lines().filter(|l| !l.starts_with('#'));
            let header = match named {
                Some(h) => h,
                None => lines.next().ok_or("no column line")?.to_string(),
            };
            let columns: Vec<String> = header.split('\t').map(str::to_string).collect();
            let rows: Vec<Vec<String>> = lines
                .map(|l| l.split('\t').map(str::to_string).collect())
                .collect();
            if rows.iter().any(|r| r.len() != columns.len()) {
                return Err(format!("{name}: bad row length").into());
            }
            Ok(Self {
                name: name.to_string(),
                columns,
                rows,
            })
        }

        fn field<'a>(&self, row: &'a [String], column: &str) -> Result<&'a str, Failure> {
            let index = self
                .columns
                .iter()
                .position(|c| c == column)
                .ok_or_else(|| format!("{}: no column {column}", self.name))?;
            row.get(index)
                .map(String::as_str)
                .ok_or_else(|| format!("{}: missing field {column}", self.name).into())
        }

        fn number(&self, row: &[String], column: &str) -> Result<f64, Failure> {
            Ok(self.field(row, column)?.parse()?)
        }

        /// The rows of one function.
        fn of<'a>(&'a self, function: &'a str) -> impl Iterator<Item = &'a Vec<String>> {
            let column = self.columns.iter().position(|c| c == "function");
            self.rows.iter().filter(move |r| {
                column.and_then(|c| r.get(c)).map(String::as_str) == Some(function)
            })
        }
    }

    /// True when `error` is above `bound` or either is NaN (the negation of `error <= bound`).
    fn exceeds(error: f64, bound: f64) -> bool {
        !matches!(
            error.partial_cmp(&bound),
            Some(core::cmp::Ordering::Less | core::cmp::Ordering::Equal)
        )
    }

    /// True when the two values are not equal, or either is NaN (the same as `a != b`).
    fn differs(a: f64, b: f64) -> bool {
        a.partial_cmp(&b) != Some(core::cmp::Ordering::Equal)
    }

    /// The expected error of a row: `InvalidInput:<name>` or `NoValue`.
    fn error_matches<V>(error: &str, got: &Result<V, Error>) -> bool {
        match error.strip_prefix("InvalidInput:") {
            Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if *name == want),
            None => matches!(got, Err(Error::NoValue { .. })),
        }
    }

    /// Collects the rows of one function; fails with the list of failed rows.
    struct Tally {
        function: String,
        file: String,
        report: Report,
        failures: Vec<String>,
    }

    impl Tally {
        fn new(function: &str, file: &str) -> Self {
            Self {
                function: function.to_string(),
                file: file.to_string(),
                report: Report::default(),
                failures: Vec::new(),
            }
        }

        /// Records the error of one value row against its bound; `unit` is `eps * scale`.
        fn value(&mut self, at: &str, got: f64, want: f64, unit: f64, bound: f64) {
            self.report.rows += 1;
            let error = (got - want).abs();
            if unit > 0.0 && error.is_finite() {
                self.report.worst = self.report.worst.max(error / unit);
            }
            if exceeds(error, bound) {
                self.failures.push(format!(
                    "{at}: got {got:e}, expected {want:e}, bound {bound:e}"
                ));
            }
        }

        fn error_row(&mut self, at: &str, ok: bool, note: &str) {
            self.report.rows += 1;
            self.report.error_rows += 1;
            if !ok {
                self.failures.push(format!("{at}: expected {note}"));
            }
        }

        fn fail(&mut self, message: String) {
            self.report.rows += 1;
            self.failures.push(message);
        }

        fn finish(self) -> Result<Report, Failure> {
            if self.report.rows == 0 {
                return Err(format!("{}: no rows of {}", self.file, self.function).into());
            }
            if !self.failures.is_empty() {
                return Err(format!(
                    "{}: {} failed rows of {}:\n{}",
                    self.file,
                    self.failures.len(),
                    self.function,
                    self.failures.join("\n")
                )
                .into());
            }
            Ok(self.report)
        }
    }

    /// Argument columns of a row as values of the type.
    fn args<T: Float>(d: &Data, row: &[String], columns: &[&str]) -> Result<Vec<T>, Failure> {
        columns
            .iter()
            .map(|c| d.number(row, c).map(T::from_f64))
            .collect()
    }

    /// Tables with the columns `error o peer scale k` (airy, bessel, Ei). A value row is within
    /// `k * eps * scale` of `o`, and within the larger of that and `peer_floor * scale` of the
    /// route X value `peer` when `peer_floor` is a number.
    pub(super) fn oracle<T: Float, F: Fn(&[T]) -> Result<T, Error>>(
        files: (&str, &str),
        function: &str,
        columns: &[&str],
        peer_floor: f64,
        f: F,
    ) -> Result<Report, Failure> {
        let d = Data::read::<T>(files.0, files.1)?;
        let mut t = Tally::new(function, &d.name);
        for row in d.of(function) {
            let at = format!("{} {function}({})", d.name, row.join(" "));
            let got = f(&args::<T>(&d, row, columns)?);
            let error = d.field(row, "error")?;
            if error == "-inf" {
                // The row expects the value minus infinity: counted with the special rows.
                let ok = matches!(&got, Ok(y) if y.to_f64() == f64::NEG_INFINITY);
                t.error_row(&at, ok, error);
                continue;
            }
            if error != "-" {
                t.error_row(&at, error_matches(error, &got), error);
                continue;
            }
            let (o, scale, k) = (
                d.number(row, "o")?,
                d.number(row, "scale")?,
                d.number(row, "k")?,
            );
            let unit = T::EPSILON.to_f64() * scale;
            let bound = k * unit;
            match got {
                Ok(y) => {
                    let y = y.to_f64();
                    t.value(&at, y, o, unit, bound);
                    let peer = d.number(row, "peer")?;
                    if !peer_floor.is_nan()
                        && !peer.is_nan()
                        && exceeds((y - peer).abs(), bound.max(peer_floor * scale))
                    {
                        t.fail(format!("{at}: route X: got {y:e}, scipy {peer:e}"));
                    }
                }
                Err(e) => t.fail(format!("{at}: expected {o:e}, got the error {e:?}")),
            }
        }
        t.finish()
    }

    /// Zeros of Bessel functions: each zero within 4 ulp of the table; the error is in units
    /// of `eps * |zero|`.
    pub(super) fn bessel_zeros(
        function: &str,
        f: fn(u32, u32) -> Result<f64, Error>,
    ) -> Result<Report, Failure> {
        let file = "bessel_zeros/zeros.tsv";
        let d = Data::read::<f64>(file, file)?;
        let mut t = Tally::new(function, &d.name);
        for row in d.of(function) {
            let at = format!("{} {function}({})", d.name, row.join(" "));
            let n: u32 = d.field(row, "n")?.parse()?;
            let k: u32 = d.field(row, "k")?.parse()?;
            let want = d.number(row, "zero")?;
            match f(n, k) {
                Ok(got) => t.value(&at, got, want, f64::EPSILON * want.abs(), 4.0 * ulp(want)),
                Err(e) => t.fail(format!("{at}: expected {want:e}, got the error {e:?}")),
            }
        }
        t.finish()
    }

    /// The gap to the next representable value above `x`, as the test of the zeros uses.
    pub(super) fn ulp(x: f64) -> f64 {
        let b = x.abs().to_bits();
        f64::from_bits(b + 1) - f64::from_bits(b)
    }

    /// Real-order tables (`bessel_real/*.tsv`, `f64` only). `f` returns the values of the columns
    /// `cols` for the row `(nu, x)`. A value is within `bound(nu, x)` of the reference relative
    /// to it (J and Y: or within `1e-15` absolute). A refusal "not supported" outside `supported(nu, x)`
    /// counts as an error row; every other error fails the row. `worst` is in `eps * |o|`.
    pub(super) fn real_order<F>(
        file: &str,
        function: &str,
        cols: &[&str],
        bound: fn(f64, f64) -> f64,
        supported: fn(f64, f64) -> bool,
        f: F,
    ) -> Result<Report, Failure>
    where
        F: Fn(f64, f64) -> Vec<Result<f64, Error>>,
    {
        let d = Data::read::<f64>(file, file)?;
        let mut t = Tally::new(function, &d.name);
        // Only the J and Y test accepts an absolute error of 1e-15.
        let floor = if file.contains("jy") { 1e-15 } else { 0.0 };
        for row in d.of(function) {
            let (nu, x) = (d.number(row, "nu")?, d.number(row, "x")?);
            let got = f(nu, x);
            for (c, g) in cols.iter().zip(got.iter()) {
                let Ok(o) = d.field(row, c)?.parse::<f64>() else {
                    continue;
                };
                let at = format!("{} {function} {c} nu {nu} x {x}", d.name);
                match g {
                    Ok(y) => t.value(
                        &at,
                        *y,
                        o,
                        f64::EPSILON * o.abs(),
                        (bound(nu, x) * o.abs()).max(floor),
                    ),
                    Err(Error::NoValue { reason })
                        if reason.starts_with("not supported") && !supported(nu, x) =>
                    {
                        t.error_row(&at, true, "NoValue");
                    }
                    Err(e) => t.fail(format!("{at}: {e}")),
                }
            }
        }
        t.finish()
    }

    /// Airy zeros: the first `n` zeros of one kind against the table, within `8 eps |zero|`.
    pub(super) fn airy_zeros(
        function: &str,
        kind: &str,
        f: fn(&mut [f64]) -> Result<(), Error>,
    ) -> Result<Report, Failure> {
        let d = Data::read::<f64>("airy/zeros.tsv", "airy/zeros.tsv")?;
        let want: Vec<f64> = d
            .rows
            .iter()
            .filter(|r| r[0] == kind)
            .map(|r| d.number(r, "zero"))
            .collect::<Result<_, _>>()?;
        let mut out = vec![0.0; want.len()];
        f(&mut out)?;
        let mut t = Tally::new(function, &d.name);
        for (i, (got, want)) in out.iter().zip(&want).enumerate() {
            let at = format!("{} {function}({})", d.name, i + 1);
            t.value(
                &at,
                *got,
                *want,
                f64::EPSILON * want.abs(),
                8.0 * f64::EPSILON * want.abs(),
            );
        }
        t.finish()
    }

    /// Complex tables (`a1 a2 a3 error o1 o2 scale k`): the error of a pair is its Euclid norm.
    pub(super) fn complex<T: Float, F: Fn(&[T]) -> Result<(T, T), Error>>(
        function: &str,
        f: F,
    ) -> Result<Report, Failure> {
        let d = Data::read::<T>("faddeeva/faddeeva.tsv", "faddeeva/faddeeva_f32.tsv")?;
        let mut t = Tally::new(function, &d.name);
        let lenient = |s: &str| s.parse::<f64>().unwrap_or(0.0);
        for row in d.of(function) {
            let at = format!("{} {function}({})", d.name, row.join(" "));
            let a: Vec<T> = ["a1", "a2", "a3"]
                .iter()
                .map(|c| Ok(T::from_f64(lenient(d.field(row, c)?))))
                .collect::<Result<_, Failure>>()?;
            let got = f(&a);
            let error = d.field(row, "error")?;
            if error != "-" {
                t.error_row(&at, error_matches(error, &got), error);
                continue;
            }
            let scale = lenient(d.field(row, "scale")?);
            let unit = T::EPSILON.to_f64() * scale;
            let bound = lenient(d.field(row, "k")?) * unit;
            match got {
                Ok((re, im)) => {
                    let dr = re.to_f64() - lenient(d.field(row, "o1")?);
                    let di = if d.field(row, "o2")? == "-" {
                        0.0
                    } else {
                        im.to_f64() - lenient(d.field(row, "o2")?)
                    };
                    t.value(&at, dr.hypot(di), 0.0, unit, bound);
                }
                Err(e) => t.fail(format!("{at}: got the error {e:?}")),
            }
        }
        t.finish()
    }

    /// Polylog table (`error o tol`): relative error within `tol`, in units of `eps * |o|`.
    pub(super) fn polylog<F: Fn(f64, f64) -> Result<f64, Error>>(
        function: &str,
        f: F,
    ) -> Result<Report, Failure> {
        let d = Data::read::<f64>("polylog/polylog.tsv", "polylog/polylog.tsv")?;
        let mut t = Tally::new(function, &d.name);
        for row in d.of(function) {
            let at = format!("{} {function}({})", d.name, row.join(" "));
            let got = f(d.number(row, "s")?, d.number(row, "x")?);
            let error = d.field(row, "error")?;
            if error != "-" {
                let ok = match (error, &got) {
                    ("NS-OK", Err(Error::NoValue { reason })) => reason.contains("not supported"),
                    ("NS-OK", Ok(_)) => true,
                    _ => error_matches(error, &got),
                };
                if error == "NS-OK" && got.is_ok() {
                    // A value where the table allows "not supported": also checked below.
                    let (y, o) = (got.as_ref().map_or(0.0, |v| *v), d.number(row, "o")?);
                    let scale = if o == 0.0 { 1.0 } else { o.abs() };
                    t.value(
                        &at,
                        y,
                        o,
                        f64::EPSILON * scale,
                        d.number(row, "tol")? * scale,
                    );
                    t.report.error_rows += 1;
                    continue;
                }
                t.error_row(&at, ok, error);
                continue;
            }
            let o = d.number(row, "o")?;
            let scale = if o == 0.0 { 1.0 } else { o.abs() };
            match got {
                Ok(y) => t.value(
                    &at,
                    y,
                    o,
                    f64::EPSILON * scale,
                    d.number(row, "tol")? * scale,
                ),
                Err(e) => t.fail(format!("{at}: expected {o:e}, got the error {e:?}")),
            }
        }
        t.finish()
    }

    /// Trigonometric integral table (`value zero`): within `1e-15 |o|`, plus an absolute
    /// `2e-16` near a zero of the function and `1e-300` below the smallest normal value.
    pub(super) fn trig<F: Fn(f64) -> Result<f64, Error>>(
        function: &str,
        f: F,
    ) -> Result<Report, Failure> {
        let d = Data::read::<f64>(
            "fresnel_trig/fresnel_trig.tsv",
            "fresnel_trig/fresnel_trig.tsv",
        )?;
        let mut t = Tally::new(function, &d.name);
        for row in d.of(function) {
            let at = format!("{} {function}({})", d.name, row.join(" "));
            let want = d.number(row, "value")?;
            let near_zero = d.field(row, "zero")? == "z";
            let floor = if want.abs() < f64::MIN_POSITIVE {
                1e-300
            } else {
                0.0
            };
            let bound = 1e-15 * want.abs() + if near_zero { 2e-16 } else { 0.0 } + floor;
            let scale = if near_zero { 1.0 } else { want.abs() };
            match f(d.number(row, "x")?) {
                Ok(y) => t.value(&at, y, want, f64::EPSILON * scale, bound),
                Err(e) => t.fail(format!("{at}: expected {want:e}, got the error {e:?}")),
            }
        }
        t.finish()
    }

    /// The pair rows of the trigonometric table (`fresnel`, `sin_cos_integral`): each of the two
    /// values is within `1e-15 |o|`, plus an absolute `2e-16` near a zero. The error is the larger
    /// of the two, in units of `eps * |o|` (`eps` when near a zero).
    pub(super) fn trig_pair<F: Fn(f64) -> Result<(f64, f64), Error>>(
        function: &str,
        f: F,
    ) -> Result<Report, Failure> {
        let d = Data::read::<f64>(
            "fresnel_trig/fresnel_trig.tsv",
            "fresnel_trig/fresnel_trig.tsv",
        )?;
        let mut t = Tally::new(function, &d.name);
        for row in d.of(function) {
            let at = format!("{} {function}({})", d.name, row.join(" "));
            let (o1, o2) = d
                .field(row, "value")?
                .split_once(',')
                .ok_or("a pair row has no comma")?;
            let want = [o1.parse::<f64>()?, o2.parse::<f64>()?];
            let slack = if d.field(row, "zero")? == "z" {
                2e-16
            } else {
                0.0
            };
            match f(d.number(row, "x")?) {
                Ok((a, b)) => {
                    for (y, w) in [a, b].into_iter().zip(want) {
                        let scale = if slack > 0.0 { 1.0 } else { w.abs() };
                        t.value(&at, y, w, f64::EPSILON * scale, 1e-15 * w.abs() + slack);
                    }
                    // One row counts once: the second value was added as a row too.
                    t.report.rows -= 1;
                }
                Err(e) => t.fail(format!("{at}: got the error {e:?}")),
            }
        }
        t.finish()
    }

    /// Which check a Kummer table row gets (the rule of its own test in `tests/`).
    #[derive(Clone, Copy, PartialEq)]
    pub(super) enum Rule {
        /// `hyp1f1`, `hyperu`: relative error within `1e-13`; a row near a zero is not checked.
        Relative,
        /// `hyp1f1_regularized`: relative error within `1e-13`; an exact zero must be an exact zero.
        Regularized,
        /// `ln_hyp1f1`: error within `1e-13 max(|ln M|, 1)`, and the sign is the sign of `M`.
        Logarithm,
    }

    /// The points of one kind in a Kummer table (`kind<TAB>a,b,x,value[,flag];...`).
    fn kummer_points(file: &str, kind: &str) -> Result<Vec<Vec<f64>>, Failure> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data")
            .join(file);
        let text = std::fs::read_to_string(path)?;
        let mut out = Vec::new();
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let (k, rest) = line.split_once('\t').ok_or("no tab")?;
            if k == kind {
                for p in rest.split(';') {
                    out.push(
                        p.split(',')
                            .map(str::parse)
                            .collect::<Result<Vec<f64>, _>>()?,
                    );
                }
            }
        }
        Ok(out)
    }

    /// Kummer tables (`hyp1f1`, `hyperu`): `f` gives the value (and the sign for the logarithm).
    /// A refusal "not supported" counts as an error row when `documented(a, b, x)` holds, or when
    /// the reference value is below `1e-12` for the regularized form. An overflow counts as an
    /// error row when the reference value is above `1e300`.
    pub(super) fn kummer<F>(
        (file, kind): (&str, &str),
        function: &str,
        rule: Rule,
        documented: fn(f64, f64, f64) -> bool,
        f: F,
    ) -> Result<Report, Failure>
    where
        F: Fn(f64, f64, f64) -> Result<(f64, f64), Error>,
    {
        let mut t = Tally::new(function, file);
        for p in kummer_points(file, kind)? {
            let (a, b, x, want) = (p[0], p[1], p[2], p[3]);
            let at = format!("{file} {function}({a}, {b}, {x})");
            let near_zero = rule == Rule::Relative && p.get(4).is_some_and(|v| *v > 0.5);
            match f(a, b, x) {
                Ok((got, sign)) => match rule {
                    Rule::Relative if near_zero => {}
                    Rule::Relative | Rule::Regularized => {
                        let unit = f64::EPSILON * want.abs();
                        if rule == Rule::Regularized && !got.is_finite() {
                            t.fail(format!("{at}: not finite"));
                        } else if want == 0.0 && got == 0.0 {
                            t.value(&at, got, want, 0.0, 0.0);
                        } else {
                            t.value(&at, got, want, unit, 1e-13 * want.abs());
                        }
                    }
                    Rule::Logarithm => {
                        let unit = f64::EPSILON * want.abs().max(1.0);
                        if differs(sign, p[4]) {
                            t.fail(format!("{at}: sign {sign}, expected {}", p[4]));
                        }
                        t.value(&at, got, want, unit, 1e-13 * want.abs().max(1.0));
                    }
                },
                Err(Error::NoValue { reason })
                    if reason.starts_with("not supported")
                        && (documented(a, b, x)
                            || (rule == Rule::Regularized && want.abs() < 1e-12)) =>
                {
                    t.error_row(&at, true, "NoValue");
                }
                Err(Error::NoValue { reason })
                    if reason.starts_with("overflow") && want.abs() > 1e300 =>
                {
                    t.error_row(&at, true, "NoValue");
                }
                Err(e) => t.fail(format!("{at}: got the error {e:?}")),
            }
        }
        t.finish()
    }

    /// The Gauss function tables of the two files: relative error within `1e-13`; a refusal
    /// "not supported" counts as an error row.
    pub(super) fn hyp2f1<F: Fn(f64, f64, f64, f64) -> Result<f64, Error>>(
        function: &str,
        f: F,
    ) -> Result<Report, Failure> {
        let mut t = Tally::new(function, "hyp2f1/hyp2f1_core.tsv and hyp2f1_transform.tsv");
        for file in ["hyp2f1/hyp2f1_core.tsv", "hyp2f1/hyp2f1_transform.tsv"] {
            let d = Data::read::<f64>(file, file)?;
            for row in d.of(function) {
                let at = format!("{file} {function}({})", row.join(" "));
                let want = d.number(row, "value")?;
                let got = f(
                    d.number(row, "a")?,
                    d.number(row, "b")?,
                    d.number(row, "c")?,
                    d.number(row, "x")?,
                );
                match got {
                    Ok(y) => t.value(&at, y, want, f64::EPSILON * want.abs(), 1e-13 * want.abs()),
                    Err(Error::NoValue {
                        reason: "not supported",
                    }) => t.error_row(&at, true, "NoValue"),
                    Err(e) => t.fail(format!("{at}: got the error {e:?}")),
                }
            }
        }
        t.finish()
    }

    /// Stable-function tables (`function args expected`): within `2 eps |o|` plus the
    /// smallest-value floor; `ERR` is an `InvalidInput`.
    pub(super) fn stable<T: Float, F: Fn(&[T]) -> T>(
        function: &str,
        f: F,
    ) -> Result<Report, Failure> {
        let d = Data::read::<T>("stable.dat", "stable_f32.dat")?;
        let mut t = Tally::new(function, &d.name);
        let eps = T::EPSILON.to_f64();
        let floor = T::MIN_POSITIVE.to_f64() * eps;
        for row in d.of(function) {
            let at = format!("{} {function}({})", d.name, row[1]);
            let a: Vec<T> = row[1]
                .split(',')
                .map(|s| Ok(T::from_f64(s.parse()?)))
                .collect::<Result<_, Failure>>()?;
            let y = f(&a).to_f64();
            if row[2] == "ERR" {
                // The scalar form has no error return: it answers NaN for an invalid input.
                t.error_row(&at, y.is_nan(), "a NaN for an invalid input");
                continue;
            }
            let want: f64 = row[2].parse()?;
            if want.is_nan() {
                t.report.rows += 1;
                if !y.is_nan() {
                    t.failures.push(format!("{at}: want NaN, got {y:e}"));
                }
            } else if !want.is_finite() || y.is_infinite() {
                t.report.rows += 1;
                if differs(y, want) {
                    t.failures.push(format!("{at}: want {want:e}, got {y:e}"));
                }
            } else {
                let unit = eps * want.abs();
                // The sums of logarithms carry the rounding of their largest argument.
                let extra = match function {
                    "logsumexp" | "logaddexp" | "logsubexp" => {
                        eps * a.iter().map(|v| v.to_f64().abs()).fold(0.0_f64, f64::max)
                    }
                    _ => 0.0,
                };
                t.value(
                    &at,
                    y,
                    want,
                    if want == 0.0 { 0.0 } else { unit },
                    2.0 * unit + floor + extra,
                );
            }
        }
        t.finish()
    }
}
