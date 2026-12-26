//! Statistics in a bulk call (`call_batch_stats`): each part equals a second pass over the
//! stored results; chunks, four threads with merge, all rows failed, zero rows, no result column
//! and no allocation, and the plain call unchanged.

use core::alloc::{GlobalAlloc, Layout};
use core::cell::Cell;
use num_core::bulk::{BulkStatistics, Groups, Histogram, LimitCount, RunningSummary};
use ricemath_special::bulk::{
    BatchError, call_batch, call_batch_stats, call_batch_stats_f32, function_id,
};
use std::alloc::System;

// Counts the allocations of the current thread, so a test can show that a call allocates nothing.
struct Counting;

thread_local! {
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
}

// SAFETY: every call forwards to the system allocator unchanged; the counter is a plain cell.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        // SAFETY: same layout as the caller gave.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: same pointer and layout as the caller gave.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static A: Counting = Counting;

/// Rows with a good value, and every 7th row bad (NaN input).
fn inputs(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| {
            if i % 7 == 3 {
                f64::NAN
            } else {
                fl(i) * 0.004 - 2.0
            }
        })
        .collect()
}

fn erf_id() -> usize {
    function_id("erf").unwrap()
}

/// The stored results of the plain bulk call, with the bad rows as `None`.
fn stored(x: &[f64]) -> Vec<Option<f64>> {
    let mut out = vec![0.0; x.len()];
    let mut st = vec![0; x.len()];
    call_batch(erf_id(), &[x], &mut [&mut out[..]], &mut st).unwrap();
    out.iter()
        .zip(&st)
        .map(|(v, s)| (*s == 0).then_some(*v))
        .collect()
}

/// A second pass: count, mean, standard deviation (two passes), smallest and largest with row.
struct Pass {
    count: u64,
    failed: u64,
    mean: f64,
    sd: f64,
    min: (u64, f64),
    max: (u64, f64),
}

fn second_pass(v: &[Option<f64>]) -> Pass {
    let good: Vec<(u64, f64)> = v
        .iter()
        .enumerate()
        .filter_map(|(i, x)| x.map(|x| (i as u64, x)))
        .collect();
    let n = fl(good.len());
    let mean = good.iter().map(|g| g.1).sum::<f64>() / n;
    let var = good.iter().map(|g| (g.1 - mean).powi(2)).sum::<f64>() / (n - 1.0);
    let mut min = good[0];
    let mut max = good[0];
    for g in &good {
        if g.1 < min.1 {
            min = *g;
        }
        if g.1 > max.1 {
            max = *g;
        }
    }
    Pass {
        count: good.len() as u64,
        failed: (v.len() - good.len()) as u64,
        mean,
        sd: var.sqrt(),
        min,
        max,
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * (1.0 + b.abs())
}

fn check_summary(s: &RunningSummary, p: &Pass) {
    assert_eq!((s.count(), s.failed()), (p.count, p.failed));
    assert!(close(s.mean().unwrap(), p.mean), "mean");
    assert!(close(s.std_dev().unwrap(), p.sd), "sd");
    assert_eq!(s.min().unwrap(), p.min);
    assert_eq!(s.max().unwrap(), p.max);
}

#[test]
fn summary_equals_second_pass() {
    let x = inputs(1000);
    let p = second_pass(&stored(&x));
    let mut s = RunningSummary::new();
    let mut stats = BulkStatistics {
        summary: Some(&mut s),
        ..Default::default()
    };
    call_batch_stats(erf_id(), &[&x], x.len(), 0, None, None, &mut stats).unwrap();
    assert!(p.failed > 100);
    check_summary(&s, &p);
}

#[test]
fn limits_and_histogram_equal_second_pass() {
    let x = inputs(1000);
    let v = stored(&x);
    let mut limits = [LimitCount::new(-0.5), LimitCount::new(0.9)];
    let mut bins = [0_u64; 8];
    let mut h = Histogram::new(-0.9, 0.9, &mut bins).unwrap();
    let mut stats = BulkStatistics {
        limits: &mut limits,
        histogram: Some(&mut h),
        ..Default::default()
    };
    call_batch_stats(erf_id(), &[&x], x.len(), 0, None, None, &mut stats).unwrap();
    for l in &limits {
        let below = v.iter().flatten().filter(|y| **y < l.limit).count() as u64;
        let above = v.iter().flatten().filter(|y| **y >= l.limit).count() as u64;
        assert_eq!((l.below, l.at_or_above), (below, above));
    }
    let mut ref_bins = [0_u64; 8];
    let mut r = Histogram::new(-0.9, 0.9, &mut ref_bins).unwrap();
    for y in v.iter().flatten() {
        r.push(*y);
    }
    assert_eq!(h.counts(), r.counts());
    assert_eq!((h.below(), h.above()), (r.below(), r.above()));
    let total: u64 = h.counts().iter().sum::<u64>() + h.below() + h.above();
    assert_eq!(total, v.iter().flatten().count() as u64);
}

#[test]
fn chunks_agree_with_one_call() {
    let x = inputs(1000);
    let mut whole = RunningSummary::new();
    let mut stats = BulkStatistics {
        summary: Some(&mut whole),
        ..Default::default()
    };
    call_batch_stats(erf_id(), &[&x], x.len(), 0, None, None, &mut stats).unwrap();
    let mut chunked = RunningSummary::new();
    let mut start = 0;
    for len in [1, 63, 64, 65, 300, 507] {
        let part = x.get(start..start + len).unwrap();
        let mut stats = BulkStatistics {
            summary: Some(&mut chunked),
            ..Default::default()
        };
        call_batch_stats(erf_id(), &[part], len, start as u64, None, None, &mut stats).unwrap();
        start += len;
    }
    assert_eq!(start, x.len());
    assert_eq!(chunked, whole);
    assert_eq!(chunked.max().unwrap().0, second_pass(&stored(&x)).max.0);
}

#[test]
fn each_group_has_its_summary() {
    let x = inputs(500);
    let v = stored(&x);
    let ids: Vec<u32> = (0..x.len())
        .map(|i| u32::try_from(i % 3).unwrap())
        .collect();
    let mut sums = [RunningSummary::new(); 3];
    let mut stats = BulkStatistics {
        groups: Some(Groups {
            ids: &ids,
            summaries: &mut sums,
        }),
        ..Default::default()
    };
    call_batch_stats(erf_id(), &[&x], x.len(), 0, None, None, &mut stats).unwrap();
    for (g, s) in sums.iter().enumerate() {
        let part: Vec<Option<f64>> = v
            .iter()
            .enumerate()
            .filter(|(i, _)| i % 3 == g)
            .map(|(_, y)| *y)
            .collect();
        let p = second_pass(&part);
        assert_eq!((s.count(), s.failed()), (p.count, p.failed));
        assert!(close(s.mean().unwrap(), p.mean));
        assert!(close(s.std_dev().unwrap(), p.sd));
        // The row of the extremes is the row in the whole file.
        let rows: Vec<usize> = (0..x.len()).filter(|i| i % 3 == g).collect();
        assert_eq!(idx(s.max().unwrap().0), rows[idx(p.max.0)]);
        assert_eq!(idx(s.min().unwrap().0), rows[idx(p.min.0)]);
    }
}

#[test]
fn bad_group_number_is_an_error() {
    let x = inputs(4);
    let mut sums = [RunningSummary::new(); 2];
    let mut stats = BulkStatistics {
        groups: Some(Groups {
            ids: &[0, 1, 2, 0],
            summaries: &mut sums,
        }),
        ..Default::default()
    };
    let r = call_batch_stats(erf_id(), &[&x], 4, 0, None, None, &mut stats);
    assert!(matches!(r, Err(BatchError::Statistics(_))));
    assert_eq!(sums[0].count() + sums[1].count(), 0);
}

#[test]
fn four_threads_with_merge() {
    let x = inputs(1003);
    let mut whole = RunningSummary::new();
    let mut stats = BulkStatistics {
        summary: Some(&mut whole),
        ..Default::default()
    };
    call_batch_stats(erf_id(), &[&x], x.len(), 0, None, None, &mut stats).unwrap();
    let cuts = [0, 250, 500, 750, x.len()];
    let parts: Vec<RunningSummary> = std::thread::scope(|sc| {
        let hs: Vec<_> = cuts
            .windows(2)
            .map(|w| {
                let part = x.get(w[0]..w[1]).unwrap();
                sc.spawn(move || {
                    let mut s = RunningSummary::new();
                    let mut st = BulkStatistics {
                        summary: Some(&mut s),
                        ..Default::default()
                    };
                    call_batch_stats(
                        erf_id(),
                        &[part],
                        part.len(),
                        w[0] as u64,
                        None,
                        None,
                        &mut st,
                    )
                    .unwrap();
                    s
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut merged = RunningSummary::new();
    for p in &parts {
        merged.merge(p);
    }
    assert_eq!(
        (merged.count(), merged.failed()),
        (whole.count(), whole.failed())
    );
    assert_eq!(merged.min(), whole.min());
    assert_eq!(merged.max(), whole.max());
    assert!(close(merged.mean().unwrap(), whole.mean().unwrap()));
    assert!(close(merged.std_dev().unwrap(), whole.std_dev().unwrap()));
}

#[test]
fn statistics_without_a_result_column() {
    let x = inputs(1000);
    let mut with_col = RunningSummary::new();
    let mut out = vec![0.0; x.len()];
    let mut stats = BulkStatistics {
        summary: Some(&mut with_col),
        ..Default::default()
    };
    call_batch_stats(
        erf_id(),
        &[&x],
        x.len(),
        0,
        Some(&mut out),
        None,
        &mut stats,
    )
    .unwrap();
    let mut without = RunningSummary::new();
    let mut bins = [0_u64; 4];
    let mut h = Histogram::new(-1.0, 1.0, &mut bins).unwrap();
    let mut limits = [LimitCount::new(0.0)];
    let before = ALLOCS.with(Cell::get);
    {
        let mut stats = BulkStatistics {
            summary: Some(&mut without),
            limits: &mut limits,
            histogram: Some(&mut h),
            ..Default::default()
        };
        call_batch_stats(erf_id(), &[&x], x.len(), 0, None, None, &mut stats).unwrap();
    }
    assert_eq!(ALLOCS.with(Cell::get), before, "the call allocated");
    assert_eq!(without, with_col);
    // The stored column has the bits of the plain call.
    let mut plain = vec![0.0; x.len()];
    let mut st = vec![0; x.len()];
    call_batch(erf_id(), &[&x], &mut [&mut plain[..]], &mut st).unwrap();
    assert!(
        out.iter()
            .zip(&plain)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
}

#[test]
fn all_rows_failed_and_zero_rows() {
    let bad = vec![f64::NAN; 130];
    let mut s = RunningSummary::new();
    let mut stats = BulkStatistics {
        summary: Some(&mut s),
        ..Default::default()
    };
    call_batch_stats(erf_id(), &[&bad], 130, 0, None, None, &mut stats).unwrap();
    assert_eq!((s.count(), s.failed()), (0, 130));
    assert!(s.mean().is_none() && s.min().is_none() && s.max().is_none());

    let empty: [f64; 0] = [];
    let mut z = RunningSummary::new();
    let mut stats = BulkStatistics {
        summary: Some(&mut z),
        ..Default::default()
    };
    call_batch_stats(erf_id(), &[&empty], 0, 0, None, None, &mut stats).unwrap();
    assert_eq!((z.count(), z.failed()), (0, 0));
    assert!(z.mean().is_none());
}

#[test]
fn errors_in_the_call_and_f32() {
    let x = inputs(10);
    let mut stats = BulkStatistics::default();
    let e = call_batch_stats(9999, &[&x], 10, 0, None, None, &mut stats);
    assert_eq!(e, Err(BatchError::UnknownFunction));
    let e = call_batch_stats(erf_id(), &[&x], 11, 0, None, None, &mut stats);
    assert_eq!(e, Err(BatchError::Length));
    let e = call_batch_stats(erf_id(), &[&x, &x], 10, 0, None, None, &mut stats);
    assert_eq!(e, Err(BatchError::InputCount));
    let xf: Vec<f32> = (0..10_u8)
        .map(|i| {
            if i % 7 == 3 {
                f32::NAN
            } else {
                f32::from(i) * 0.004 - 2.0
            }
        })
        .collect();
    let mut s = RunningSummary::new();
    let mut stats = BulkStatistics {
        summary: Some(&mut s),
        ..Default::default()
    };
    call_batch_stats_f32(erf_id(), &[&xf], 10, 0, None, None, &mut stats).unwrap();
    assert_eq!((s.count(), s.failed()), (9, 1));
}

#[test]
fn plain_call_is_unchanged() {
    let x = inputs(200);
    let mut out = vec![0.0; 200];
    let mut st = vec![0; 200];
    call_batch(erf_id(), &[&x], &mut [&mut out[..]], &mut st).unwrap();
    for ((xi, o), s) in x.iter().zip(&out).zip(&st) {
        match ricemath_special::erf::erf(*xi) {
            Ok(v) => assert!(*s == 0 && v.to_bits() == o.to_bits()),
            Err(_) => assert!(*s != 0 && o.is_nan()),
        }
    }
}

fn fl(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

fn idx(r: u64) -> usize {
    usize::try_from(r).unwrap()
}
