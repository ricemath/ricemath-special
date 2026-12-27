//! Statistics for the bulk call of the wasm module. The calculation is in the Rust core
//! (`num_core::bulk`); this file only moves numbers. The state of one statistics result stays in
//! the module and JavaScript holds a handle, so that the merge is also done by the library.
use super::{STATE, State, bad_detail, empty_detail};
use core::cell::RefCell;
use num_core::bulk::{BulkStatistics, Groups, Histogram, LimitCount, RunningSummary};
use ricemath_special::bulk;

/// The most limits, bins and groups of one call.
const MAX_LIMITS: usize = 16;
const MAX_BINS: usize = 256;

/// The state of one statistics result.
#[derive(Debug, Clone)]
struct Bundle {
    summary: RunningSummary,
    limits: Vec<LimitCount>,
    bins: Vec<u64>,
    edges: [f64; 2],
    outside: [u64; 2],
    groups: Vec<RunningSummary>,
}

impl Bundle {
    fn empty(limits: &[f64], bins: usize, edges: [f64; 2], groups: usize) -> Self {
        Self {
            summary: RunningSummary::new(),
            limits: limits.iter().map(|l| LimitCount::new(*l)).collect(),
            bins: vec![0; bins],
            edges,
            outside: [0, 0],
            groups: vec![RunningSummary::new(); groups],
        }
    }
}

std::thread_local! {
    static BUNDLES: RefCell<Vec<Option<Bundle>>> = const { RefCell::new(Vec::new()) };
}

fn store(b: Bundle) -> u32 {
    BUNDLES.with(|all| {
        let mut all = all.borrow_mut();
        let slot = all.iter().position(Option::is_none).unwrap_or(all.len());
        if slot == all.len() {
            all.push(Some(b));
        } else if let Some(place) = all.get_mut(slot) {
            *place = Some(b);
        }
        u32::try_from(slot).unwrap_or(u32::MAX)
    })
}

/// A count as f64. The memory of the module holds under 2^32 rows, so a count fits u32.
fn num(c: u64) -> f64 {
    f64::from(u32::try_from(c).unwrap_or(u32::MAX))
}

fn put_summary(out: &mut Vec<f64>, s: &RunningSummary) {
    let (min_row, min) = s.min().unwrap_or((0, f64::NAN));
    let (max_row, max) = s.max().unwrap_or((0, f64::NAN));
    out.extend([
        num(s.count()),
        num(s.failed()),
        s.mean().unwrap_or(f64::NAN),
        s.std_dev().unwrap_or(f64::NAN),
        num(min_row),
        min,
        num(max_row),
        max,
    ]);
}

/// The group numbers: each is the low 32 bits of one slot (JavaScript writes it as a u32).
fn group_ids(slots: &[f64], n: usize) -> Vec<u32> {
    slots
        .iter()
        .take(n)
        .map(|v| u32::try_from(v.to_bits() & 0xFFFF_FFFF).unwrap_or(u32::MAX))
        .collect()
}

/// The histogram of a call: none when no bins are asked for, an error for bad edges.
fn make_histogram(
    nb: usize,
    edges: [f64; 2],
    bins: &mut [u64],
) -> Result<Option<Histogram<'_>>, ()> {
    if nb == 0 {
        return Ok(None);
    }
    Histogram::new(edges[0], edges[1], bins)
        .map(Some)
        .map_err(|_| ())
}

/// Runs one bulk call with statistics. Arguments: the first column, the second column, the
/// limits, then the group numbers of the whole file. Results: the values, the status codes
/// (as f64) and the handle of the statistics. Returns 0 or `RM_SPECIAL_WASM_BAD_CALL`.
fn run(
    function: u32,
    rows: u32,
    lens: [u32; 2],
    parts: [u32; 4],
    edges: [f64; 2],
    first_row: u32,
) -> i32 {
    let [len_a, len_b] = lens;
    let [n_limits, n_bins, n_groups, n_ids] = parts;
    let Some(id) = super::FUNCTION_NAMES
        .get(function as usize)
        .and_then(|n| n.to_str().ok())
        .and_then(bulk::function_id)
    else {
        return STATE.with(|s| bad_detail(&mut s.borrow_mut().detail, "function has no bulk call"));
    };
    let arity = bulk::function_info(id).map_or(0, |i| i.inputs.len());
    let [la, lb, nl] = [len_a, len_b, n_limits].map(|v| v as usize);
    let [nb, ng, ni, n] = [n_bins, n_groups, n_ids, rows].map(|v| v as usize);
    STATE.with(|s| {
        let State {
            args,
            results,
            detail,
        } = &mut *s.borrow_mut();
        if nl > MAX_LIMITS || nb > MAX_BINS || (ng > 0) != (ni > 0) {
            return bad_detail(detail, "too many limits or bins, or groups without numbers");
        }
        let (a, rest) = args.split_at(la.min(args.len()));
        let (b, rest) = rest.split_at(lb.min(rest.len()));
        let (limit_values, rest) = rest.split_at(nl.min(rest.len()));
        let ids = group_ids(rest, ni);
        if a.len() != la
            || (arity == 2 && b.len() != lb)
            || limit_values.len() != nl
            || ids.len() != ni
        {
            return bad_detail(detail, "argument list is too short");
        }
        let columns = [a, b];
        let Some(inputs) = columns.get(..arity) else {
            return bad_detail(detail, "wrong argument count");
        };
        let mut bundle = Bundle::empty(limit_values, nb, edges, ng);
        results.clear();
        results.resize(2 * n, 0.0);
        let mut status = vec![0_i32; n];
        let Ok(mut hist) = make_histogram(nb, edges, &mut bundle.bins) else {
            return bad_detail(detail, "bad histogram edges");
        };
        let (out, codes) = results.split_at_mut(n);
        let mut opts = BulkStatistics {
            summary: Some(&mut bundle.summary),
            limits: &mut bundle.limits,
            histogram: hist.as_mut(),
            groups: (ng > 0).then_some(Groups {
                ids: &ids,
                summaries: &mut bundle.groups,
            }),
        };
        let done = bulk::call_batch_stats(
            id,
            inputs,
            n,
            u64::from(first_row),
            Some(out),
            Some(&mut status),
            &mut opts,
        );
        if done.is_err() {
            results.clear();
            return bad_detail(
                detail,
                "column lengths differ or a group number is too large",
            );
        }
        if let Some(h) = hist.as_ref() {
            bundle.outside = [h.below(), h.above()];
        }
        codes
            .iter_mut()
            .zip(&status)
            .for_each(|(s, c)| *s = f64::from(*c));
        results.push(f64::from(store(bundle)));
        *detail = empty_detail();
        0
    })
}

/// Writes the numbers of a statistics result into the results list: the summary, two numbers for
/// each limit, then below, above and the bin counts, then the summary of each group.
fn read(handle: u32) -> i32 {
    BUNDLES.with(|all| {
        let all = all.borrow();
        let Some(Some(b)) = all.get(handle as usize) else {
            return STATE
                .with(|s| bad_detail(&mut s.borrow_mut().detail, "unknown statistics handle"));
        };
        STATE.with(|s| {
            let State {
                results, detail, ..
            } = &mut *s.borrow_mut();
            results.clear();
            put_summary(results, &b.summary);
            for l in &b.limits {
                results.extend([num(l.below), num(l.at_or_above)]);
            }
            results.extend([num(b.outside[0]), num(b.outside[1])]);
            results.extend(b.bins.iter().map(|c| num(*c)));
            for g in &b.groups {
                put_summary(results, g);
            }
            *detail = empty_detail();
            0
        })
    })
}

/// Joins two statistics results of the same shape into a new one; returns its handle in the
/// results list. The state of both is kept.
fn merge(a: u32, b: u32) -> i32 {
    let joined = BUNDLES.with(|all| {
        let all = all.borrow();
        let (Some(Some(x)), Some(Some(y))) = (all.get(a as usize), all.get(b as usize)) else {
            return Err("unknown statistics handle");
        };
        let same = x.limits.len() == y.limits.len()
            && x.bins.len() == y.bins.len()
            && x.groups.len() == y.groups.len()
            && x.edges[0].to_bits() == y.edges[0].to_bits()
            && x.edges[1].to_bits() == y.edges[1].to_bits()
            && x.limits
                .iter()
                .zip(&y.limits)
                .all(|(p, q)| p.limit.to_bits() == q.limit.to_bits());
        if !same {
            return Err("the two results have different options");
        }
        let mut m = x.clone();
        m.summary.merge(&y.summary);
        for (p, q) in m.limits.iter_mut().zip(&y.limits) {
            p.merge(q).map_err(|_| "limits differ")?;
        }
        for (p, q) in m.bins.iter_mut().zip(&y.bins) {
            *p = p.saturating_add(*q);
        }
        m.outside = [
            m.outside[0].saturating_add(y.outside[0]),
            m.outside[1].saturating_add(y.outside[1]),
        ];
        for (p, q) in m.groups.iter_mut().zip(&y.groups) {
            p.merge(q);
        }
        Ok(m)
    });
    STATE.with(|s| {
        let State {
            results, detail, ..
        } = &mut *s.borrow_mut();
        match joined {
            Ok(m) => {
                results.clear();
                results.push(f64::from(store(m)));
                *detail = empty_detail();
                0
            }
            Err(reason) => bad_detail(detail, reason),
        }
    })
}

/// Frees one statistics result.
fn free(handle: u32) -> i32 {
    BUNDLES.with(|all| {
        if let Some(place) = all.borrow_mut().get_mut(handle as usize) {
            *place = None;
        }
    });
    0
}

macro_rules! exports {
    ($($doc:literal, $name:ident($($arg:ident: $ty:ty),*) -> i32, $value:expr);+ $(;)?) => {
        $(#[doc = $doc]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> i32 { $value })+
    };
}
exports! {
    "Runs one bulk call with statistics; results are the values, the status codes, then the handle.",
    rm_special_wasm_call_bulk_stats(function: u32, rows: u32, len_a: u32, len_b: u32, n_limits: u32, n_bins: u32, n_groups: u32, n_ids: u32, hist_low: f64, hist_high: f64, first_row: u32) -> i32,
        run(function, rows, [len_a, len_b], [n_limits, n_bins, n_groups, n_ids], [hist_low, hist_high], first_row);
    "Writes the numbers of a statistics result into the results list.",
    rm_special_wasm_stats_read(handle: u32) -> i32, read(handle);
    "Joins two statistics results; the result list holds the new handle.",
    rm_special_wasm_stats_merge(a: u32, b: u32) -> i32, merge(a, b);
    "Frees a statistics result.",
    rm_special_wasm_stats_free(handle: u32) -> i32, free(handle);
}
