//! Concurrent C calls preserve each fixture row's code, result bits, and caller-owned detail.

use ricemath_special_capi::{self as capi, RmSpecialErrorDetail};
use std::{collections::BTreeMap, io::Write, sync::Barrier, thread};

type TestResult = Result<(), Box<dyn core::error::Error>>;
type Outcome = (i32, u64, RmSpecialErrorDetail);

#[derive(Debug)]
struct Row<'a> {
    function: &'a str,
    args: Vec<f64>,
    error: &'a str,
}

fn detail(value: u8) -> RmSpecialErrorDetail {
    RmSpecialErrorDetail {
        code: i32::from(value),
        set: u32::from(value),
        expected: u64::from(value),
        found: u64::from(value),
        index: u64::from(value),
        expected_value: f64::from(value),
        found_value: f64::from(value),
        field: [core::ffi::c_char::from_ne_bytes([value]); 32],
        reason: [core::ffi::c_char::from_ne_bytes([value]); 128],
    }
}

fn rows() -> Result<Vec<Row<'static>>, Box<dyn core::error::Error>> {
    let mut lines = include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'));
    let columns: Vec<_> = lines.next().ok_or("missing header")?.split('\t').collect();
    let column = |name| {
        columns
            .iter()
            .position(|&c| c == name)
            .ok_or("missing column")
    };
    let function = column("function")?;
    let error = column("error")?;
    let arguments = [column("a1")?, column("a2")?, column("a3")?];
    let mut rows = Vec::new();
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), columns.len(), "malformed row");
        let function = *fields.get(function).ok_or("missing function")?;
        if !matches!(function, "gamma" | "gamma_p" | "beta_inc" | "beta_inc_inv") {
            continue;
        }
        let mut args = Vec::new();
        for index in arguments {
            let field = *fields.get(index).ok_or("missing argument")?;
            if field != "-" {
                args.push(field.parse()?);
            }
        }
        rows.push(Row {
            function,
            args,
            error: fields.get(error).ok_or("missing error")?,
        });
    }
    Ok(rows)
}

fn compute(row: &Row<'_>) -> Outcome {
    let mut out = 42.0;
    let mut got = detail(7);
    let code = match (row.function, row.args.as_slice()) {
        ("gamma", [x]) => {
            // SAFETY: both outputs are disjoint, aligned, writable local variables.
            unsafe { capi::rm_special_gamma(*x, &raw mut out, &raw mut got) }
        }
        ("gamma_p", [a, x]) => {
            // SAFETY: both outputs are disjoint, aligned, writable local variables.
            unsafe { capi::rm_special_gamma_p(*a, *x, &raw mut out, &raw mut got) }
        }
        ("beta_inc", [a, b, x]) => {
            // SAFETY: both outputs are disjoint, aligned, writable local variables.
            unsafe { capi::rm_special_beta_inc(*a, *b, *x, &raw mut out, &raw mut got) }
        }
        ("beta_inc_inv", [a, b, p]) => {
            // SAFETY: both outputs are disjoint, aligned, writable local variables.
            unsafe { capi::rm_special_beta_inc_inv(*a, *b, *p, &raw mut out, &raw mut got) }
        }
        _ => -1,
    };
    (code, out.to_bits(), got)
}

#[test]
fn four_threads_match_serial_codes_bits_and_details() -> TestResult {
    let rows = rows()?;
    let baseline: Vec<_> = rows.iter().map(compute).collect();
    let mut counts = BTreeMap::new();
    let (mut no_value, mut invalid) = (0, 0);
    for (row, &(code, bits, got)) in rows.iter().zip(&baseline) {
        *counts.entry(row.function).or_insert(0) += 1;
        match row.error {
            "-" => {
                assert_eq!(code, 0, "{row:?}");
                assert_eq!(got, detail(0), "{row:?}");
            }
            "NoValue" => {
                assert_eq!(code & 255, 2, "{row:?}");
                no_value += 1;
            }
            error => {
                assert!(error.starts_with("InvalidInput:"), "{row:?}");
                assert_eq!(code & 255, 1, "{row:?}");
                invalid += 1;
            }
        }
        assert_eq!(got.code, code, "{row:?}");
        if code != 0 {
            assert_eq!(bits, 42.0_f64.to_bits(), "{row:?}");
        }
    }
    assert_eq!(counts.len(), 4);
    assert!(no_value > 0 && invalid > 0);
    let barrier = Barrier::new(4);
    thread::scope(|scope| {
        for worker in 0..4 {
            let (rows, baseline, barrier) = (&rows, &baseline, &barrier);
            scope.spawn(move || {
                barrier.wait();
                for round in 0..3 {
                    let offset = worker * rows.len() / 4;
                    let pairs = rows.iter().zip(baseline);
                    for (row, expected) in pairs.clone().skip(offset).chain(pairs.take(offset)) {
                        let got = compute(row);
                        assert_eq!(&got, expected, "worker {worker}, round {round}, {row:?}");
                        assert_eq!(
                            got.2.expected_value.to_bits(),
                            expected.2.expected_value.to_bits()
                        );
                        assert_eq!(
                            got.2.found_value.to_bits(),
                            expected.2.found_value.to_bits()
                        );
                    }
                }
            });
        }
    });
    writeln!(
        std::io::stdout(),
        "Threads: {} rows ({no_value} NoValue, {invalid} InvalidInput), {} calls including serial; {counts:?}",
        rows.len(),
        rows.len() * 13
    )?;
    Ok(())
}
