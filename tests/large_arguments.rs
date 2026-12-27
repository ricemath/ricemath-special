//! Large arguments end in a short time: the Fermi-Dirac f32 integral and the `I` fills.
//!
//! Each call runs on a worker thread; the test waits at most a few seconds for it, so that a loop
//! which does not end fails the test instead of hanging the run.

use core::time::Duration;
use std::sync::mpsc;
use std::thread;
use std::time::Instant;

use ricemath_special::bessel::{bessel_i_fill, bessel_ie_fill};
use ricemath_special::polylog::{
    bose_einstein, fermi_dirac, fermi_dirac_half, fermi_dirac_minus_half, fermi_dirac_three_halves,
};

const WAIT: Duration = Duration::from_secs(20);

// The limit finds a loop that does not end or takes far too many steps; it is not a speed
// measurement, so a busy machine must not fail it.
const LARGE_ARGUMENT_LIMIT: Duration = Duration::from_secs(5);

/// Runs `f` on a thread and returns its result, or panics when it does not return within `WAIT`.
fn within<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> (R, Duration) {
    let (tx, rx) = mpsc::channel();
    let start = Instant::now();
    thread::spawn(move || {
        let r = f();
        let _ = tx.send(r);
    });
    match rx.recv_timeout(WAIT) {
        Ok(r) => (r, start.elapsed()),
        Err(e @ mpsc::RecvTimeoutError::Timeout) => {
            panic!("the call did not return within {WAIT:?}: {e:?}")
        }
        Err(e @ mpsc::RecvTimeoutError::Disconnected) => panic!("the call panicked: {e:?}"),
    }
}

#[test]
fn fermi_dirac_minus_half_f32_returns_quickly_and_agrees_with_f64() {
    // Parsed from text so that the literal is the nearest f32 without a lossy float literal.
    let x32: f32 = "92751079.8".parse().expect("f32 literal");
    let (v32, took) = within(move || fermi_dirac_minus_half::<f32>(x32));
    assert!(took < LARGE_ARGUMENT_LIMIT, "f32 took {took:?}");
    let v32 = f64::from(v32.expect("f32 value"));
    let v64 = fermi_dirac_minus_half::<f64>(f64::from(x32)).expect("f64 value");
    assert!((v32 - v64).abs() <= 1e-6 * v64.abs(), "f32 {v32} f64 {v64}");
}

#[test]
fn bessel_i_fills_with_five_orders_return_quickly_for_large_x() {
    for x in [1.0e10_f64, 1.0e50, 1.0e200, 1.79e308] {
        let ((), took_ie) = within(move || {
            let mut out = [0.0_f64; 5];
            let r = bessel_ie_fill(x, &mut out);
            assert!(r.is_ok(), "ie at {x}: {r:?}");
            // I_0(x) e^-x ~ (1 + 1/(8x)) / sqrt(2 pi x)
            // (the product of the roots: `2 pi x` overflows at the largest finite x)
            let want = (1.0 + 1.0 / (8.0 * x)) / (2.0 * core::f64::consts::PI).sqrt() / x.sqrt();
            assert!(
                (out[0] / want - 1.0).abs() < 1e-12,
                "ie0 at {x}: {} want {want}",
                out[0]
            );
        });
        assert!(took_ie < LARGE_ARGUMENT_LIMIT, "ie at {x} took {took_ie:?}");

        let (r, took_i) = within(move || {
            let mut out = [0.0_f64; 5];
            bessel_i_fill(x, &mut out)
        });
        assert!(r.is_err(), "i at {x} must overflow, got {r:?}");
        assert!(took_i < LARGE_ARGUMENT_LIMIT, "i at {x} took {took_i:?}");
    }
}

#[test]
fn fermi_and_bose_functions_return_for_large_x_in_f32_and_f64() {
    let xs: [f64; 4] = [1.0e4, 9.275_107_9e7, 1.0e12, f64::MAX];
    for &x in &xs {
        // Shortest decimal text of x, rounded once to f32: no `as` cast that truncates.
        let x32: f32 = x.to_string().parse().expect("f32 from text");
        let x32_back = f64::from(x32);
        if x32.is_finite() {
            let (r32, took) = within(move || {
                (
                    fermi_dirac_minus_half::<f32>(x32),
                    fermi_dirac_half::<f32>(x32),
                    fermi_dirac_three_halves::<f32>(x32),
                    fermi_dirac::<f32>(0.5, x32),
                    bose_einstein::<f32>(2.0, x32),
                )
            });
            assert!(took < Duration::from_secs(5), "f32 at {x32} took {took:?}");
            let (a, b, c, d, e) = r32;
            if let (Ok(a), Ok(_)) = (a, fermi_dirac_minus_half::<f64>(x32_back)) {
                let w = fermi_dirac_minus_half::<f64>(x32_back).unwrap();
                assert!(
                    (f64::from(a) - w).abs() <= 1e-5 * w.abs(),
                    "F-1/2 f32 at {x32}"
                );
            }
            if let (Ok(b), Ok(w)) = (b, fermi_dirac_half::<f64>(x32_back)) {
                assert!(
                    (f64::from(b) - w).abs() <= 1e-5 * w.abs(),
                    "F1/2 f32 at {x32}"
                );
            }
            if let (Ok(c), Ok(w)) = (c, fermi_dirac_three_halves::<f64>(x32_back)) {
                assert!(
                    (f64::from(c) - w).abs() <= 1e-5 * w.abs(),
                    "F3/2 f32 at {x32}"
                );
            }
            if let (Ok(d), Ok(w)) = (d, fermi_dirac::<f64>(0.5, x32_back)) {
                assert!(
                    (f64::from(d) - w).abs() <= 1e-5 * w.abs(),
                    "F1/2 general at {x32}"
                );
            }
            let _ = e;
        }

        let (r64, took) = within(move || {
            (
                fermi_dirac_minus_half::<f64>(x),
                fermi_dirac_half::<f64>(x),
                fermi_dirac_three_halves::<f64>(x),
                fermi_dirac::<f64>(-0.5, x),
                bose_einstein::<f64>(2.0, x),
            )
        });
        assert!(took < Duration::from_secs(5), "f64 at {x} took {took:?}");
        let _ = r64;
    }
}
