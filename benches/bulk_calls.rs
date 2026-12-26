//! Dependency-free timing of a Rust loop and one bulk call.
//! Run `cargo bench --offline --locked --bench bulk_calls`. It prints one JSON line per case.
use core::hint::black_box;
use num_core::bulk::{BulkStatistics, RunningSummary};
use ricemath_special::bulk::{call_batch, call_batch_stats, function_id};
use std::io::{self, Write};
use std::time::Instant;

fn fail(text: &str) -> io::Error {
    io::Error::other(text.to_owned())
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

fn main() -> io::Result<()> {
    let name = "erf";
    let id = function_id(name).ok_or_else(|| fail("erf is not in the bulk table"))?;
    for rows in [1000_u32, 100_000] {
        let x: Vec<f64> = (0..rows).map(|i| 0.5 + f64::from(i % 32) / 16.0).collect();
        let len = x.len();
        let mut out = vec![0.0; len];
        let mut status = vec![0_i32; len];
        let repeats = 2_000_000 / rows;
        let per_row = f64::from(repeats) * f64::from(rows);
        let mut loop_ns = Vec::new();
        let mut bulk_ns = Vec::new();
        for _ in 0..7 {
            let start = Instant::now();
            for _ in 0..repeats {
                for (o, v) in out.iter_mut().zip(black_box(&x)) {
                    *o = ricemath_special::erf(*v).unwrap_or(f64::NAN);
                }
                black_box(&out);
            }
            loop_ns.push(start.elapsed().as_secs_f64() * 1e9 / per_row);
            let start = Instant::now();
            for _ in 0..repeats {
                call_batch(id, &[black_box(&x[..])], &mut [&mut out[..]], &mut status)
                    .map_err(|e| fail(&e.to_string()))?;
                black_box(&out);
            }
            bulk_ns.push(start.elapsed().as_secs_f64() * 1e9 / per_row);
        }
        writeln!(
            io::stdout(),
            "{{\"function\":\"{name}\",\"rows\":{rows},\"rust_loop_ns_per_row\":{:.2},\"rust_bulk_ns_per_row\":{:.2}}}",
            median(loop_ns),
            median(bulk_ns)
        )?;
    }
    stats_case(id)
}

/// One plain bulk call against one call with a summary and no stored result column.
fn stats_case(id: usize) -> io::Result<()> {
    let rows = 100_000_u32;
    let x: Vec<f64> = (0..rows).map(|i| 0.5 + f64::from(i % 32) / 16.0).collect();
    let len = x.len();
    let mut out = vec![0.0; len];
    let mut status = vec![0_i32; len];
    let repeats = 20_u32;
    let per_row = f64::from(repeats) * f64::from(rows);
    let mut plain_ns = Vec::new();
    let mut stats_ns = Vec::new();
    for _ in 0..7 {
        let start = Instant::now();
        for _ in 0..repeats {
            call_batch(id, &[black_box(&x[..])], &mut [&mut out[..]], &mut status)
                .map_err(|e| fail(&e.to_string()))?;
            black_box(&out);
        }
        plain_ns.push(start.elapsed().as_secs_f64() * 1e9 / per_row);
        let start = Instant::now();
        for _ in 0..repeats {
            let mut sum = RunningSummary::new();
            let mut request = BulkStatistics {
                summary: Some(&mut sum),
                ..Default::default()
            };
            call_batch_stats(id, &[black_box(&x[..])], len, 0, None, None, &mut request)
                .map_err(|e| fail(&e.to_string()))?;
            black_box(&sum);
        }
        stats_ns.push(start.elapsed().as_secs_f64() * 1e9 / per_row);
    }
    writeln!(
        io::stdout(),
        "{{\"function\":\"erf\",\"rows\":{rows},\"rust_plain_bulk_ns_per_row\":{:.2},\"rust_stats_summary_ns_per_row\":{:.2}}}",
        median(plain_ns),
        median(stats_ns)
    )
}
