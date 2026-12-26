//! C calls for a whole array: one call for every row of a table function.

#[cfg(feature = "std")]
use crate::RM_SPECIAL_PANIC;
use crate::{RM_SPECIAL_INVALID_INPUT, RM_SPECIAL_NULL_POINTER, RM_SPECIAL_OK};
use core::ffi::{c_char, c_int};
use ricemath_special::bulk;

/// Finds the id of a table function from its name (a NUL-terminated string).
///
/// Returns 0 and writes `*id` when the name is in the table. An unknown name, or a name that is
/// not UTF-8, returns 1 (invalid input) and writes nothing. A null pointer returns 4.
///
/// # Safety
/// `name` is null or points to a NUL-terminated string. `id` is null or aligned and writable
/// for one `i32`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_special_function_id(name: *const c_char, id: *mut i32) -> i32 {
    if name.is_null() || id.is_null() {
        return RM_SPECIAL_NULL_POINTER;
    }
    // SAFETY: name is nonnull and the caller guarantees a NUL-terminated string.
    let bytes = unsafe { core::ffi::CStr::from_ptr(name) }.to_bytes();
    let found = core::str::from_utf8(bytes)
        .ok()
        .and_then(bulk::function_id)
        .and_then(|k| i32::try_from(k).ok());
    match found {
        Some(k) => {
            // SAFETY: id is nonnull and the caller guarantees alignment and writability.
            unsafe { id.write(k) };
            RM_SPECIAL_OK
        }
        None => RM_SPECIAL_INVALID_INPUT,
    }
}

/// The number of functions in the table.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_function_count() -> i32 {
    i32::try_from(bulk::FUNCTION_COUNT).unwrap_or(i32::MAX)
}

/// The number of inputs of a table function, or -1 for an unknown id.
#[unsafe(no_mangle)]
pub extern "C" fn rm_special_function_arity(function: i32) -> i32 {
    usize::try_from(function)
        .ok()
        .and_then(bulk::function_info)
        .and_then(|f| i32::try_from(f.inputs.len()).ok())
        .unwrap_or(-1)
}

/// Copies the NUL-terminated name of a table function into `buffer` (`capacity` bytes).
///
/// Returns 0 on success, 1 for an unknown id or a buffer that is too small (nothing is
/// written), 4 for a null buffer.
///
/// # Safety
/// `buffer` is null or writable for `capacity` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_special_function_name(
    function: i32,
    buffer: *mut c_char,
    capacity: usize,
) -> i32 {
    if buffer.is_null() {
        return RM_SPECIAL_NULL_POINTER;
    }
    let Some(info) = usize::try_from(function).ok().and_then(bulk::function_info) else {
        return RM_SPECIAL_INVALID_INPUT;
    };
    let name = info.name.as_bytes();
    if name.len() >= capacity {
        return RM_SPECIAL_INVALID_INPUT;
    }
    // SAFETY: buffer is nonnull and the caller guarantees `capacity` writable bytes.
    let out = unsafe { core::slice::from_raw_parts_mut(buffer.cast::<u8>(), capacity) };
    for (slot, byte) in out.iter_mut().zip(name.iter().chain(core::iter::once(&0))) {
        *slot = *byte;
    }
    RM_SPECIAL_OK
}

fn run(function: usize, inputs: &[&[f64]], out: &mut [f64], status: &mut [i32]) -> i32 {
    #[cfg(feature = "std")]
    let call = || bulk::call_batch(function, inputs, &mut [&mut *out], status);
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)) else {
        return RM_SPECIAL_PANIC;
    };
    #[cfg(not(feature = "std"))]
    let result = bulk::call_batch(function, inputs, &mut [&mut *out], status);
    match result {
        Ok(()) => RM_SPECIAL_OK,
        Err(_) => RM_SPECIAL_INVALID_INPUT,
    }
}

/// Calls table function `function` for `rows` rows, in `f64`.
///
/// `inputs` is an array of `n_inputs` pointers, each to `rows` values. `outputs` is an array of
/// `n_outputs` (1) pointers, each to `rows` writable values. `row_status` has `rows` entries.
/// A bad row gets NaN and a status that is not 0 (1, 2 or 3, as `rm_special_error_kind`). An
/// error in the call itself returns 1 (unknown id, wrong column count) or 4 (null pointer)
/// before any value or status is written. Each value has the bits of the plain call.
///
/// # Safety
/// Every pointer in `inputs` is null-checked, and points to `rows` readable values. Every
/// pointer in `outputs` points to `rows` writable values, and `row_status` to `rows` writable
/// `i32`. The output and status ranges do not overlap the inputs or each other.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_special_call_batch(
    function: c_int,
    rows: usize,
    n_inputs: usize,
    inputs: *const *const f64,
    n_outputs: usize,
    outputs: *const *mut f64,
    row_status: *mut i32,
) -> i32 {
    let Some(info) = usize::try_from(function).ok().and_then(bulk::function_info) else {
        return RM_SPECIAL_INVALID_INPUT;
    };
    if n_inputs != info.inputs.len() || n_outputs != info.outputs.len() || n_outputs != 1 {
        return RM_SPECIAL_INVALID_INPUT;
    }
    if rows == 0 {
        return RM_SPECIAL_OK;
    }
    if inputs.is_null() || outputs.is_null() || row_status.is_null() {
        return RM_SPECIAL_NULL_POINTER;
    }
    // SAFETY: the pointer array is nonnull and the caller guarantees n_inputs entries.
    let input_ptrs = unsafe { core::slice::from_raw_parts(inputs, n_inputs) };
    // SAFETY: the pointer array is nonnull and the caller guarantees n_outputs entries.
    let output_ptrs = unsafe { core::slice::from_raw_parts(outputs, n_outputs) };
    let (Some(&out_ptr), Some(&first)) = (output_ptrs.first(), input_ptrs.first()) else {
        return RM_SPECIAL_INVALID_INPUT;
    };
    let second = input_ptrs.get(1).copied().unwrap_or(first);
    if out_ptr.is_null() || first.is_null() || second.is_null() {
        return RM_SPECIAL_NULL_POINTER;
    }
    // SAFETY: nonnull, and the caller guarantees `rows` readable values.
    let a = unsafe { core::slice::from_raw_parts(first, rows) };
    // SAFETY: nonnull, and the caller guarantees `rows` readable values.
    let b = unsafe { core::slice::from_raw_parts(second, rows) };
    // SAFETY: nonnull, and the caller guarantees `rows` writable values with no overlap.
    let out = unsafe { core::slice::from_raw_parts_mut(out_ptr, rows) };
    // SAFETY: nonnull, and the caller guarantees `rows` writable entries with no overlap.
    let status = unsafe { core::slice::from_raw_parts_mut(row_status, rows) };
    if n_inputs == 1 {
        run(info.id, &[a], out, status)
    } else {
        run(info.id, &[a, b], out, status)
    }
}

// ---------------------------------------------------------------------------------------------
// Bulk statistics. The calculation is in `num_core::bulk` and in `ricemath_special::bulk`; this
// part only moves the data of a C structure to and from those types.
// ---------------------------------------------------------------------------------------------

use core::mem::MaybeUninit;
use num_core::bulk::{BulkStatistics, Groups, Histogram, LimitCount, RunningSummary};

/// The most limits that one call counts.
const MAX_LIMITS: usize = 16;
/// The most histogram bins that one call counts.
const MAX_BINS: usize = 256;

/// The state of one running summary. C sets it with `rm_special_summary_init` and reads it with
/// `rm_special_summary_values_get`.
#[repr(C)]
#[derive(Debug)]
pub struct RmSpecialSummary {
    state: [u64; 10],
}

// The state of the C structure is the memory of a `RunningSummary`: same size and alignment.
const _: () = assert!(
    size_of::<RunningSummary>() == size_of::<RmSpecialSummary>()
        && align_of::<RunningSummary>() <= align_of::<RmSpecialSummary>()
);

/// The numbers of one summary, for a C reader.
#[repr(C)]
#[derive(Debug)]
pub struct RmSpecialSummaryValues {
    count: u64,
    failed: u64,
    mean: f64,
    std_dev: f64,
    min_row: u64,
    min: f64,
    max_row: u64,
    max: f64,
}

/// The counts on each side of one limit.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RmSpecialLimit {
    limit: f64,
    below: u64,
    at_or_above: u64,
}

/// The statistics options of a bulk call. The first field is the size of the structure.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RmSpecialBulkStats {
    size: usize,
    summary: *mut RmSpecialSummary,
    n_limits: usize,
    limits: *mut RmSpecialLimit,
    n_bins: usize,
    hist_low: f64,
    hist_high: f64,
    bin_counts: *mut u64,
    hist_below: u64,
    hist_above: u64,
    n_groups: usize,
    groups: *mut RmSpecialSummary,
    n_group_ids: usize,
    group_ids: *const u32,
}

/// Reads only the size field of a statistics structure, so that a smaller structure than this
/// library knows is not read past its end.
///
/// # Safety
/// `stats` is nonnull and points to at least one readable `usize`.
unsafe fn stats_size_ok(stats: *const RmSpecialBulkStats) -> bool {
    // SAFETY: the caller guarantees that the first field is readable.
    let size = unsafe { (&raw const (*stats).size).read() };
    size == size_of::<RmSpecialBulkStats>()
}

/// The summaries of `n` places at `p`, as the library type.
///
/// # Safety
/// `p` is nonnull, aligned, and points to `n` summaries set by `rm_special_summary_init`, with
/// no other access during the borrow.
unsafe fn summaries<'a>(p: *mut RmSpecialSummary, n: usize) -> &'a mut [RunningSummary] {
    // SAFETY: same size and alignment (checked at compile time); the caller guarantees the rest.
    unsafe { core::slice::from_raw_parts_mut(p.cast::<RunningSummary>(), n) }
}

/// Sets `n` summaries to the empty state.
///
/// Returns 0, or 4 for a null pointer.
///
/// # Safety
/// `summaries` is null or points to `n` writable summaries.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_special_summary_init(
    summaries: *mut RmSpecialSummary,
    n: usize,
) -> i32 {
    if summaries.is_null() {
        return RM_SPECIAL_NULL_POINTER;
    }
    // SAFETY: nonnull, and the caller guarantees `n` writable places (the type has no padding
    // rule that init needs).
    let places = unsafe {
        core::slice::from_raw_parts_mut(summaries.cast::<MaybeUninit<RunningSummary>>(), n)
    };
    for place in places {
        place.write(RunningSummary::new());
    }
    RM_SPECIAL_OK
}

/// Writes the numbers of a summary. Returns 0, or 4 for a null pointer.
///
/// # Safety
/// `summary` is null or points to a set summary; `values` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_special_summary_values_get(
    summary: *const RmSpecialSummary,
    values: *mut RmSpecialSummaryValues,
) -> i32 {
    if summary.is_null() || values.is_null() {
        return RM_SPECIAL_NULL_POINTER;
    }
    // SAFETY: nonnull, and the caller guarantees a set summary.
    let s = unsafe { &*summary.cast::<RunningSummary>() };
    let (min_row, min) = s.min().unwrap_or((0, f64::NAN));
    let (max_row, max) = s.max().unwrap_or((0, f64::NAN));
    let v = RmSpecialSummaryValues {
        count: s.count(),
        failed: s.failed(),
        mean: s.mean().unwrap_or(f64::NAN),
        std_dev: s.std_dev().unwrap_or(f64::NAN),
        min_row,
        min,
        max_row,
        max,
    };
    // SAFETY: nonnull, and the caller guarantees a writable value.
    unsafe { values.write(v) };
    RM_SPECIAL_OK
}

/// Merges the summary `other` into `into`. Returns 0, 4 for a null pointer, or 1 when both
/// are the same summary.
///
/// # Safety
/// Both point to set summaries.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_special_summary_merge(
    into: *mut RmSpecialSummary,
    other: *const RmSpecialSummary,
) -> i32 {
    if into.is_null() || other.is_null() {
        return RM_SPECIAL_NULL_POINTER;
    }
    if core::ptr::eq(into.cast_const(), other) {
        return RM_SPECIAL_INVALID_INPUT;
    }
    // SAFETY: nonnull, set, and different from `other`.
    let a = unsafe { &mut *into.cast::<RunningSummary>() };
    // SAFETY: nonnull and set.
    let b = unsafe { &*other.cast::<RunningSummary>() };
    a.merge(b);
    RM_SPECIAL_OK
}

/// The parts of a structure as checked slices.
struct Parts<'a> {
    summary: Option<&'a mut RunningSummary>,
    limits: Option<&'a mut [RmSpecialLimit]>,
    counts: Option<&'a mut [u64]>,
    groups: Option<&'a mut [RunningSummary]>,
    ids: &'a [u32],
}

/// Checks a structure (already of the supported size) and cuts it into parts.
///
/// # Safety
/// Every pointer of `s` is null or valid for its count, and the places do not overlap.
unsafe fn parts<'a>(s: &RmSpecialBulkStats) -> Option<Parts<'a>> {
    if s.n_limits > MAX_LIMITS || s.n_bins > MAX_BINS {
        return None;
    }
    if (s.n_limits > 0 && s.limits.is_null()) || (s.n_bins > 0 && s.bin_counts.is_null()) {
        return None;
    }
    if (s.n_groups > 0) != !s.groups.is_null() || (s.n_group_ids > 0 && s.group_ids.is_null()) {
        return None;
    }
    // SAFETY: the caller guarantees the pointers; each is nonnull when its count is above 0.
    unsafe {
        Some(Parts {
            summary: s.summary.cast::<RunningSummary>().as_mut(),
            limits: (s.n_limits > 0).then(|| core::slice::from_raw_parts_mut(s.limits, s.n_limits)),
            counts: (s.n_bins > 0).then(|| core::slice::from_raw_parts_mut(s.bin_counts, s.n_bins)),
            groups: (s.n_groups > 0).then(|| summaries(s.groups, s.n_groups)),
            ids: if s.n_group_ids > 0 {
                core::slice::from_raw_parts(s.group_ids, s.n_group_ids)
            } else {
                &[]
            },
        })
    }
}

/// The work of one statistics call, with the parts cut out. Returns a status code.
fn stats_work(
    function: usize,
    inputs: &[&[f64]],
    rows: usize,
    first_row: u64,
    output: Option<&mut [f64]>,
    row_status: Option<&mut [i32]>,
    s: Option<(Parts<'_>, [f64; 2])>,
    outside: &mut [u64; 2],
) -> i32 {
    let Some((mut p, edges)) = s else {
        let mut none = BulkStatistics::default();
        return finish(bulk::call_batch_stats(
            function, inputs, rows, first_row, output, row_status, &mut none,
        ));
    };
    let mut limits = [LimitCount::new(0.0); MAX_LIMITS];
    let n_limits = p.limits.as_deref().map_or(0, <[RmSpecialLimit]>::len);
    for (dst, src) in limits.iter_mut().zip(p.limits.as_deref().unwrap_or(&[])) {
        *dst = LimitCount {
            limit: src.limit,
            below: src.below,
            at_or_above: src.at_or_above,
        };
    }
    let mut bins = [0_u64; MAX_BINS];
    let n_bins = p.counts.as_deref().map_or(0, <[u64]>::len);
    let mut hist = match bins.get_mut(..n_bins) {
        Some(b) if n_bins > 0 => match Histogram::new(edges[0], edges[1], b) {
            Ok(h) => Some(h),
            Err(_) => return RM_SPECIAL_INVALID_INPUT,
        },
        _ => None,
    };
    let result = {
        let mut stats = BulkStatistics {
            summary: p.summary.as_deref_mut(),
            limits: limits.get_mut(..n_limits).unwrap_or(&mut []),
            histogram: hist.as_mut(),
            groups: p.groups.as_deref_mut().map(|summaries| Groups {
                ids: p.ids,
                summaries,
            }),
        };
        bulk::call_batch_stats(
            function, inputs, rows, first_row, output, row_status, &mut stats,
        )
    };
    let code = finish(result);
    if code != RM_SPECIAL_OK {
        return code;
    }
    for (dst, src) in p.limits.iter_mut().flat_map(|l| l.iter_mut()).zip(&limits) {
        dst.below = src.below;
        dst.at_or_above = src.at_or_above;
    }
    if let (Some(h), Some(counts)) = (hist.as_ref(), p.counts.as_deref_mut()) {
        for (dst, src) in counts.iter_mut().zip(h.counts()) {
            *dst = dst.saturating_add(*src);
        }
    }
    if let Some(h) = hist.as_ref() {
        *outside = [h.below(), h.above()];
    }
    RM_SPECIAL_OK
}

fn finish(r: Result<(), bulk::BatchError>) -> i32 {
    match r {
        Ok(()) => RM_SPECIAL_OK,
        Err(_) => RM_SPECIAL_INVALID_INPUT,
    }
}

/// Calls table function `function` for `rows` rows, in `f64`, and gives statistics of the results.
///
/// `first_row` is the number of the first row in the whole file; the rows of the largest and
/// smallest values and the group numbers use it. `output` is the result column, or null when only
/// the statistics are wanted. `row_status` is null or has `rows` entries. `stats` is null (no
/// statistics) or points to a structure whose first field is its size: a size that this library
/// does not support returns 1 and nothing is written. Other errors: 1 for an unknown id, a wrong
/// column count, a bad part of the structure or a bad group number; 4 for a null pointer.
///
/// # Safety
/// As `rm_special_call_batch`. `stats` is null or points to a readable and writable structure
/// of the size in its first field, and every pointer in it is null or valid for its count, with
/// summaries set by `rm_special_summary_init`. No place overlaps another.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_special_call_batch_stats(
    function: c_int,
    rows: usize,
    first_row: u64,
    n_inputs: usize,
    inputs: *const *const f64,
    output: *mut f64,
    row_status: *mut i32,
    stats: *mut RmSpecialBulkStats,
) -> i32 {
    // SAFETY: nonnull is checked in the condition; the first field is readable.
    if !stats.is_null() && !unsafe { stats_size_ok(stats) } {
        return RM_SPECIAL_INVALID_INPUT;
    }
    let Some(info) = usize::try_from(function).ok().and_then(bulk::function_info) else {
        return RM_SPECIAL_INVALID_INPUT;
    };
    if n_inputs != info.inputs.len() || n_inputs == 0 || n_inputs > 2 {
        return RM_SPECIAL_INVALID_INPUT;
    }
    if rows == 0 {
        return RM_SPECIAL_OK;
    }
    if inputs.is_null() || (output.is_null() && stats.is_null()) {
        return RM_SPECIAL_NULL_POINTER;
    }
    // SAFETY: nonnull, and the caller guarantees n_inputs entries.
    let input_ptrs = unsafe { core::slice::from_raw_parts(inputs, n_inputs) };
    let (Some(&first), second) = (input_ptrs.first(), input_ptrs.get(1)) else {
        return RM_SPECIAL_INVALID_INPUT;
    };
    let second = second.copied().unwrap_or(first);
    if first.is_null() || second.is_null() {
        return RM_SPECIAL_NULL_POINTER;
    }
    // SAFETY: nonnull, and the caller guarantees `rows` readable values.
    let a = unsafe { core::slice::from_raw_parts(first, rows) };
    // SAFETY: nonnull, and the caller guarantees `rows` readable values.
    let b = unsafe { core::slice::from_raw_parts(second, rows) };
    // SAFETY: when nonnull, the caller guarantees `rows` writable values with no overlap.
    let out = unsafe {
        output
            .as_mut()
            .map(|p| core::slice::from_raw_parts_mut(p, rows))
    };
    // SAFETY: when nonnull, the caller guarantees `rows` writable entries with no overlap.
    let status = unsafe {
        row_status
            .as_mut()
            .map(|p| core::slice::from_raw_parts_mut(p, rows))
    };
    let cols: [&[f64]; 2] = [a, b];
    let Some(cols) = cols.get(..n_inputs) else {
        return RM_SPECIAL_INVALID_INPUT;
    };
    let mut outside = [0_u64; 2];
    let mut hist_start = [0_u64; 2];
    // SAFETY: nonnull is checked; the size was checked to be the size of the structure.
    let copy = unsafe { stats.as_ref().copied() };
    let parts_of = match copy {
        None => None,
        Some(c) => {
            let ids_end = u64::try_from(c.n_group_ids).ok();
            let needed = u64::try_from(rows)
                .ok()
                .and_then(|r| r.checked_add(first_row));
            // A group number for each row of the call: ids[row] for row in the whole file.
            if c.n_groups > 0 && needed.zip(ids_end).is_none_or(|(n, e)| n > e) {
                return RM_SPECIAL_INVALID_INPUT;
            }
            hist_start = [c.hist_below, c.hist_above];
            // SAFETY: the caller guarantees the pointers of the structure.
            let Some(p) = (unsafe { parts(&c) }) else {
                return RM_SPECIAL_INVALID_INPUT;
            };
            Some((p, [c.hist_low, c.hist_high]))
        }
    };
    #[cfg(feature = "std")]
    let call = || {
        stats_work(
            info.id,
            cols,
            rows,
            first_row,
            out,
            status,
            parts_of,
            &mut outside,
        )
    };
    #[cfg(feature = "std")]
    let code = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)) {
        Ok(code) => code,
        Err(_) => return RM_SPECIAL_PANIC,
    };
    #[cfg(not(feature = "std"))]
    let code = stats_work(
        info.id,
        cols,
        rows,
        first_row,
        out,
        status,
        parts_of,
        &mut outside,
    );
    if code == RM_SPECIAL_OK && !stats.is_null() {
        // SAFETY: nonnull; the structure is writable and has the supported size.
        unsafe {
            (&raw mut (*stats).hist_below).write(hist_start[0].saturating_add(outside[0]));
            (&raw mut (*stats).hist_above).write(hist_start[1].saturating_add(outside[1]));
        }
    }
    code
}

/// Adds the counts of the structure `other` to the structure `into`.
///
/// Both need the supported size and the same parts: a summary in both or in neither, the same
/// limits, the same bins and edges, the same number of groups. The group numbers are not
/// compared. Nothing changes when a check fails (returns 1). A null pointer returns 4.
///
/// # Safety
/// Both point to readable structures with pointers as for `rm_special_call_batch_stats`; `into`
/// is writable. They do not share a summary, a count array or a limit array.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_special_bulk_stats_merge(
    into: *mut RmSpecialBulkStats,
    other: *const RmSpecialBulkStats,
) -> i32 {
    if into.is_null() || other.is_null() {
        return RM_SPECIAL_NULL_POINTER;
    }
    // SAFETY: nonnull, and the first field is readable.
    if !unsafe { stats_size_ok(into) && stats_size_ok(other) }
        || core::ptr::eq(into.cast_const(), other)
    {
        return RM_SPECIAL_INVALID_INPUT;
    }
    // SAFETY: the size is the supported size, so the whole structure is readable.
    let (a, b) = unsafe { (into.read(), other.read()) };
    let same = a.summary.is_null() == b.summary.is_null()
        && a.n_limits == b.n_limits
        && a.n_bins == b.n_bins
        && a.n_groups == b.n_groups
        && (a.n_bins == 0 || (a.hist_low == b.hist_low && a.hist_high == b.hist_high));
    if !same {
        return RM_SPECIAL_INVALID_INPUT;
    }
    // SAFETY: the caller guarantees the pointers of both structures.
    let (Some(mut pa), Some(pb)) = (unsafe { parts(&a) }, unsafe { parts(&b) }) else {
        return RM_SPECIAL_INVALID_INPUT;
    };
    let limits_ok = pa
        .limits
        .iter()
        .flat_map(|l| l.iter())
        .zip(pb.limits.iter().flat_map(|l| l.iter()))
        .all(|(x, y)| x.limit == y.limit);
    if !limits_ok {
        return RM_SPECIAL_INVALID_INPUT;
    }
    if let (Some(x), Some(y)) = (pa.summary.as_deref_mut(), pb.summary.as_deref()) {
        x.merge(y);
    }
    for (x, y) in pa
        .limits
        .iter_mut()
        .flat_map(|l| l.iter_mut())
        .zip(pb.limits.iter().flat_map(|l| l.iter()))
    {
        x.below = x.below.saturating_add(y.below);
        x.at_or_above = x.at_or_above.saturating_add(y.at_or_above);
    }
    for (x, y) in pa
        .counts
        .iter_mut()
        .flat_map(|l| l.iter_mut())
        .zip(pb.counts.iter().flat_map(|l| l.iter()))
    {
        *x = x.saturating_add(*y);
    }
    if let (Some(x), Some(y)) = (pa.groups.as_deref_mut(), pb.groups.as_deref()) {
        for (u, v) in x.iter_mut().zip(y) {
            u.merge(v);
        }
    }
    // SAFETY: nonnull, writable, supported size.
    unsafe {
        (&raw mut (*into).hist_below).write(a.hist_below.saturating_add(b.hist_below));
        (&raw mut (*into).hist_above).write(a.hist_above.saturating_add(b.hist_above));
    }
    RM_SPECIAL_OK
}
