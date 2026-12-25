//! Dependency-free timing of a Rust loop and one bulk call.
//! Run `cargo bench --offline --locked --bench bulk_calls`. It prints one JSON line per case.
use core::hint::black_box;
use ricemath_special::bulk::{call_batch, function_id};
use std::io::{self, Write};
use std::time::Instant;

fn column(rows: usize) -> Vec<f64> {
    (0..rows).map(|i| 0.5 + (i % 32) as f64 / 16.0).collect()
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn main() -> io::Result<()> {
    let name = "erf";
    let id = function_id(name).expect("erf is in the bulk table");
    for rows in [1000_usize, 100_000] {
        let x = column(rows);
        let mut out = vec![0.0; rows];
        let mut status = vec![0_i32; rows];
        let repeats = 2_000_000 / rows;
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
            loop_ns.push(start.elapsed().as_secs_f64() * 1e9 / (repeats * rows) as f64);
            let start = Instant::now();
            for _ in 0..repeats {
                call_batch(id, &[black_box(&x[..])], &mut [&mut out[..]], &mut status).unwrap();
                black_box(&out);
            }
            bulk_ns.push(start.elapsed().as_secs_f64() * 1e9 / (repeats * rows) as f64);
        }
        writeln!(
            io::stdout(),
            "{{\"function\":\"{name}\",\"rows\":{rows},\"rust_loop_ns_per_row\":{:.2},\"rust_bulk_ns_per_row\":{:.2}}}",
            median(loop_ns),
            median(bulk_ns)
        )?;
    }
    Ok(())
}
