//! Dependency-free plain-call timing. Run `cargo bench --bench plain_calls`.
use core::hint::black_box;
use std::io::{self, Write};
use std::time::Instant;

fn measure<T>(name: &str, mut call: impl FnMut(f64) -> T) -> io::Result<()> {
    const CALLS: u32 = 100_000;
    for i in 0..1000 {
        black_box(call(black_box(0.5 + f64::from(i % 32) / 16.0)));
    }
    for repeat in 1..=5 {
        let start = Instant::now();
        for i in 0..CALLS {
            black_box(call(black_box(0.5 + f64::from(i % 32) / 16.0)));
        }
        let ns = start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS);
        writeln!(io::stdout(), "{name} repeat {repeat}: {ns:.2} ns/call")?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    measure("gamma f64", ricemath_special::gamma::<f64>)?;
    measure("erf f64", ricemath_special::erf::<f64>)?;
    measure("beta f64", |x| ricemath_special::beta(x, black_box(2.5)))
}
