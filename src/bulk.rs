//! Bulk calls: one function over a whole column of real numbers.
//!
//! The table [`function_info`] lists the public functions whose inputs and results are all real
//! numbers: each has an id (its place in the table), a name, its input names and its result
//! names. [`call_batch`] (for `f64`) and [`call_batch_f32`] (for `f32`) call one of them for
//! every row of the input columns. Nothing is allocated.
//!
//! Each row has the bits of the plain call: `call_batch` calls the plain function once per
//! row. An input column of length 1 is used for every row. A bad row does not stop the call:
//! its result is NaN and its status is not 0. An error in the call itself (an unknown function,
//! a wrong number of columns, columns of other lengths) is found before any value is written.
//!
//! # Row status codes
//!
//! | Code | Constant | Meaning (the plain [`Error`]) |
//! |---|---|---|
//! | 0 | [`STATUS_OK`] | the row has a value |
//! | 1 | [`STATUS_INVALID_INPUT`] | [`Error::InvalidInput`] |
//! | 2 | [`STATUS_NO_VALUE`] | [`Error::NoValue`] |
//! | 3 | [`STATUS_NO_CONVERGENCE`] | [`Error::NoConvergence`] |
//!
//! A caller can cut the rows into parts (the same split of every column and of the output and
//! status slices) and call each part on its own thread: the joined result equals one call bit
//! for bit, because each row depends on its own inputs only.
//!
//! # References
//!
//! A bulk call has no formula of its own. Each row uses the plain function, so the sources
//! and the method documents of a row are those of the plain function: see the spec file of its
//! module in `spec/` (for example `spec/gamma.yaml`) and the module doc of the plain function.
//! The sources of this module's own spec are in `spec/bulk.yaml`.
//!
//! Plain functions of the table, by module: [`gamma`](mod@crate::gamma),
//! [`gamma_ratio`](mod@crate::gamma_ratio), [`gamma_inv`](mod@crate::gamma_inv),
//! [`incomplete_gamma`](mod@crate::incomplete_gamma), [`incomplete_beta`](mod@crate::incomplete_beta),
//! [`beta`](mod@crate::beta), [`erf`](mod@crate::erf), [`erf_inv`](mod@crate::erf_inv),
//! [`erfcx`](mod@crate::erfcx), [`bessel`](mod@crate::bessel) and [`bessel_real`](mod@crate::bessel_real).
//! The `# References` part of each plain function lists its sources.

use core::fmt;

use crate::error::Error;
use num_core::bulk::{BulkError, BulkStatistics};

/// Status of a row that has a value.
pub const STATUS_OK: i32 = 0;
/// Status of a row whose plain call gave [`Error::InvalidInput`].
pub const STATUS_INVALID_INPUT: i32 = 1;
/// Status of a row whose plain call gave [`Error::NoValue`].
pub const STATUS_NO_VALUE: i32 = 2;
/// Status of a row whose plain call gave [`Error::NoConvergence`].
pub const STATUS_NO_CONVERGENCE: i32 = 3;

/// The row status code of a plain error (see the table in the module doc).
///
/// # Usage
///
/// Use it to read a row status as a kind of [`Error`]: 1 invalid input, 2 no value, 3 no
/// convergence. A row that has a value has [`STATUS_OK`], which is 0.
///
/// # Examples
///
/// ```
/// use ricemath_special::{bulk::status_code, Error};
/// assert_eq!(status_code(&Error::NoValue { reason: "pole" }), 2);
/// ```
///
/// # See also
///
/// - [`call_batch`]: the bulk call that writes the codes.
#[must_use]
pub fn status_code(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => STATUS_INVALID_INPUT,
        Error::NoValue { .. } => STATUS_NO_VALUE,
        Error::NoConvergence { .. } => STATUS_NO_CONVERGENCE,
    }
}

/// An error in the bulk call itself. No output value and no status is written when it occurs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// The function id is not in the table.
    UnknownFunction,
    /// The number of input columns is not the number of inputs of the function.
    InputCount,
    /// The number of output columns is not the number of results of the function.
    OutputCount,
    /// The status slice, or an input column, has a length that is neither the number of rows
    /// nor (for an input) 1.
    Length,
    /// A statistics part refused the call (a bad group number).
    Statistics(BulkError),
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnknownFunction => "unknown function id",
            Self::InputCount => "wrong number of input columns",
            Self::OutputCount => "wrong number of output columns",
            Self::Length => "column lengths differ",
            Self::Statistics(_) => "a statistics part refused the call",
        })
    }
}

impl core::error::Error for BatchError {}

/// One function of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionInfo {
    /// The id: the place of the function in [`function_info`].
    pub id: usize,
    /// The name of the plain function.
    pub name: &'static str,
    /// The names of the inputs, in the order of the plain signature.
    pub inputs: &'static [&'static str],
    /// The names of the results.
    pub outputs: &'static [&'static str],
}

#[derive(Clone, Copy)]
enum Kernel<T> {
    One(fn(T) -> Result<T, Error>),
    Two(fn(T, T) -> Result<T, Error>),
}

struct Entry {
    name: &'static str,
    inputs: &'static [&'static str],
    k64: Kernel<f64>,
    k32: Kernel<f32>,
}

macro_rules! one {
    ($m:ident :: $f:ident, $a:literal) => {
        Entry {
            name: stringify!($f),
            inputs: &[$a],
            k64: Kernel::One(crate::$m::$f::<f64>),
            k32: Kernel::One(crate::$m::$f::<f32>),
        }
    };
}

macro_rules! two {
    ($m:ident :: $f:ident, $a:literal, $b:literal) => {
        Entry {
            name: stringify!($f),
            inputs: &[$a, $b],
            k64: Kernel::Two(crate::$m::$f::<f64>),
            k32: Kernel::Two(crate::$m::$f::<f32>),
        }
    };
}

// One line per function. `tools/check_bulk.py` reads these lines.
static TABLE: [Entry; N_FUNCTIONS] = [
    one!(gamma::gamma, "x"),
    one!(gamma::ln_gamma, "x"),
    one!(gamma::gamma_sign, "x"),
    two!(gamma_ratio::gamma_ratio, "a", "b"),
    two!(gamma_ratio::pochhammer, "x", "n"),
    two!(gamma_ratio::binomial, "n", "k"),
    two!(gamma_ratio::ln_binomial, "n", "k"),
    two!(gamma_ratio::ln_pochhammer, "x", "n"),
    two!(gamma_inv::gamma_p_inv, "a", "p"),
    two!(gamma_inv::gamma_q_inv, "a", "q"),
    one!(incomplete_gamma::expint_e1, "x"),
    two!(incomplete_gamma::gamma_p, "a", "x"),
    two!(incomplete_gamma::gamma_q, "a", "x"),
    two!(incomplete_beta::student_t_cdf, "df", "t"),
    two!(beta::beta, "a", "b"),
    two!(beta::ln_beta, "a", "b"),
    one!(erf::erf, "x"),
    one!(erf::erfc, "x"),
    one!(erf_inv::erf_inv, "p"),
    one!(erf_inv::erfc_inv, "q"),
    one!(erf_inv::normal_quantile, "p"),
    one!(erf_inv::normal_quantile_upper, "q"),
    one!(erf_inv::ln_normal_quantile, "ln_p"),
    one!(erfcx::erfcx, "x"),
    one!(erfcx::dawson, "x"),
    one!(erfcx::erfi, "x"),
    one!(erfcx::ln_erfc, "x"),
    one!(erfcx::normal_cdf, "x"),
    one!(erfcx::ln_normal_cdf, "x"),
    one!(bessel::bessel_j0, "x"),
    one!(bessel::bessel_j1, "x"),
    one!(bessel::bessel_y0, "x"),
    one!(bessel::bessel_y1, "x"),
    one!(bessel::bessel_i0, "x"),
    one!(bessel::bessel_i1, "x"),
    one!(bessel::bessel_i0e, "x"),
    one!(bessel::bessel_i1e, "x"),
    one!(bessel::bessel_k0, "x"),
    one!(bessel::bessel_k1, "x"),
    one!(bessel::bessel_k0e, "x"),
    one!(bessel::bessel_k1e, "x"),
    two!(bessel_real::bessel_i_nu, "nu", "x"),
    two!(bessel_real::bessel_i_nu_scaled, "nu", "x"),
    two!(bessel_real::bessel_k_nu, "nu", "x"),
    two!(bessel_real::bessel_k_nu_scaled, "nu", "x"),
    two!(bessel_real::bessel_j_nu, "nu", "x"),
    two!(bessel_real::bessel_y_nu, "nu", "x"),
];

const N_FUNCTIONS: usize = 47;

/// The number of functions in the table.
pub const FUNCTION_COUNT: usize = N_FUNCTIONS;

const RESULT_NAMES: &[&str] = &["value"];

/// The description of the function with this id, or `None`.
///
/// # Usage
///
/// Use it to list the table: ids go from 0 to [`FUNCTION_COUNT`] minus 1. It gives the name,
/// the input names and the result names.
///
/// # Examples
///
/// ```
/// use ricemath_special::bulk::{function_id, function_info};
/// let id = function_id("gamma_p").unwrap();
/// assert_eq!(function_info(id).unwrap().inputs, ["a", "x"]);
/// ```
///
/// # See also
///
/// - [`function_id`]: the id of a name.
#[must_use]
pub fn function_info(id: usize) -> Option<FunctionInfo> {
    TABLE.get(id).map(|e| FunctionInfo {
        id,
        name: e.name,
        inputs: e.inputs,
        outputs: RESULT_NAMES,
    })
}

/// The id of the function with this name, or `None`.
///
/// # Usage
///
/// Use it to find the id that [`call_batch`] needs. The name is that of the plain function.
///
/// # Examples
///
/// ```
/// use ricemath_special::bulk::function_id;
/// assert!(function_id("erf").is_some());
/// assert!(function_id("no_such_function").is_none());
/// ```
///
/// # See also
///
/// - [`function_info`]: the description of an id.
#[must_use]
pub fn function_id(name: &str) -> Option<usize> {
    TABLE.iter().position(|e| e.name == name)
}

fn run<T: Copy>(
    kernel: Kernel<T>,
    nan: T,
    inputs: &[&[T]],
    outputs: &mut [&mut [T]],
    row_status: &mut [i32],
) -> Result<(), BatchError> {
    let n = row_status.len();
    // Every check is done before the first write.
    let [out] = outputs else {
        return Err(BatchError::OutputCount);
    };
    let out = &mut **out;
    let arity = match kernel {
        Kernel::One(_) => 1,
        Kernel::Two(_) => 2,
    };
    if inputs.len() != arity {
        return Err(BatchError::InputCount);
    }
    if out.len() != n || inputs.iter().any(|c| c.len() != n && c.len() != 1) {
        return Err(BatchError::Length);
    }
    let first = inputs.first().copied().unwrap_or(&[]);
    let second = inputs.get(1).copied().unwrap_or(&[]);
    // A column of length 1 is used for every row.
    let pick = |c: &[T], i: usize| c.get(i).or_else(|| c.first()).copied().unwrap_or(nan);
    for (i, (slot, status)) in out.iter_mut().zip(row_status.iter_mut()).enumerate() {
        let r = match kernel {
            Kernel::One(f) => f(pick(first, i)),
            Kernel::Two(f) => f(pick(first, i), pick(second, i)),
        };
        match r {
            Ok(v) => {
                *slot = v;
                *status = STATUS_OK;
            }
            Err(e) => {
                *slot = nan;
                *status = status_code(&e);
            }
        }
    }
    Ok(())
}

/// Calls the table function `function` (an id) for every row, in `f64`.
///
/// `inputs` has one column per input of the function; a column of length 1 is used for every
/// row. `outputs` has one column per result, and `outputs` and `row_status` have one entry per
/// row. A bad row gets NaN and a status that is not 0 (see the module doc); the other rows go on.
///
/// # Usage
///
/// Get the id with [`function_id`]. Give one input column for each input name, one output
/// column and one status entry for each row. A column of length 1 is used for every row.
///
/// # Examples
///
/// ```
/// use ricemath_special::bulk::{call_batch, function_id};
/// let id = function_id("erf").unwrap();
/// let x = [0.0, 0.5, f64::NAN];
/// let mut out = [0.0; 3];
/// let mut status = [0; 3];
/// call_batch(id, &[&x], &mut [&mut out[..]], &mut status).unwrap();
/// assert_eq!(status[0], 0);
/// assert!(out[2].is_nan() && status[2] != 0);
/// ```
///
/// # See also
///
/// - [`function_info`]: the inputs of a function.
/// - [`status_code`]: the meaning of a status.
///
/// # Errors
///
/// A [`BatchError`] for an unknown id, a wrong number of columns, or columns of other lengths.
/// It is found before any value or status is written.
///
/// # References
///
/// This call has no formula of its own. Each row uses the plain function with the same name
/// ([`function_info`] gives it), so its sources are those of the plain function: see the
/// `# References` part of that function, its module, and the spec file of the module in `spec/`.
pub fn call_batch(
    function: usize,
    inputs: &[&[f64]],
    outputs: &mut [&mut [f64]],
    row_status: &mut [i32],
) -> Result<(), BatchError> {
    let e = TABLE.get(function).ok_or(BatchError::UnknownFunction)?;
    run(e.k64, f64::NAN, inputs, outputs, row_status)
}

/// Calls the table function `function` (an id) for every row, in `f32`.
///
/// Same as [`call_batch`], with the `f32` plain function.
///
/// # Usage
///
/// Get the id with [`function_id`]. Give one input column for each input name, one output
/// column and one status entry for each row. A column of length 1 is used for every row.
///
/// # Examples
///
/// ```
/// use ricemath_special::bulk::{call_batch_f32, function_id};
/// let id = function_id("erf").unwrap();
/// let x = [0.0_f32, 0.5, f32::NAN];
/// let mut out = [0.0_f32; 3];
/// let mut status = [0; 3];
/// call_batch_f32(id, &[&x], &mut [&mut out[..]], &mut status).unwrap();
/// assert_eq!(status[0], 0);
/// assert!(out[2].is_nan() && status[2] != 0);
/// ```
///
/// # See also
///
/// - [`function_info`]: the inputs of a function.
/// - [`status_code`]: the meaning of a status.
///
/// # Errors
///
/// As [`call_batch`].
///
/// # References
///
/// This call has no formula of its own. Each row uses the plain function with the same name,
/// so its sources are those of the plain function: see its `# References` part and the spec
/// file of its module in `spec/`.
pub fn call_batch_f32(
    function: usize,
    inputs: &[&[f32]],
    outputs: &mut [&mut [f32]],
    row_status: &mut [i32],
) -> Result<(), BatchError> {
    let e = TABLE.get(function).ok_or(BatchError::UnknownFunction)?;
    run(e.k32, f32::NAN, inputs, outputs, row_status)
}

/// The number of rows that a statistics call handles at one time when it has no result column.
const BLOCK: usize = 64;

/// Records the rows of one block, which `run` has just filled, in the statistics.
fn record_block<T: Copy + Into<f64>>(
    values: &[T],
    codes: &[i32],
    first_row: u64,
    stats: &mut BulkStatistics<'_, '_>,
) -> Result<(), BatchError> {
    for (k, (v, s)) in values.iter().zip(codes).enumerate() {
        let row = first_row.saturating_add(u64::try_from(k).unwrap_or(u64::MAX));
        let value = (*s == STATUS_OK).then(|| (*v).into());
        stats.record(row, value).map_err(BatchError::Statistics)?;
    }
    Ok(())
}

fn run_stats<T: Copy + Into<f64>>(
    (kernel, nan): (Kernel<T>, T),
    inputs: &[&[T]],
    rows: usize,
    first_row: u64,
    mut output: Option<&mut [T]>,
    mut row_status: Option<&mut [i32]>,
    stats: &mut BulkStatistics<'_, '_>,
) -> Result<(), BatchError> {
    let arity = match kernel {
        Kernel::One(_) => 1,
        Kernel::Two(_) => 2,
    };
    if inputs.len() != arity {
        return Err(BatchError::InputCount);
    }
    let bad_out = output.as_ref().is_some_and(|o| o.len() != rows);
    let bad_status = row_status.as_ref().is_some_and(|s| s.len() != rows);
    if bad_out || bad_status || inputs.iter().any(|c| c.len() != rows && c.len() != 1) {
        return Err(BatchError::Length);
    }
    stats.check().map_err(BatchError::Statistics)?;
    // The buffers of the blocks that have no stored column: on the stack, no allocation.
    let mut buf = [nan; BLOCK];
    let mut status_buf = [STATUS_OK; BLOCK];
    let mut start = 0_usize;
    while start < rows {
        let len = (rows - start).min(BLOCK);
        let end = start + len;
        let mut cols: [&[T]; 2] = [&[], &[]];
        for (slot, c) in cols.iter_mut().zip(inputs) {
            *slot = if c.len() == 1 {
                c
            } else {
                c.get(start..end).ok_or(BatchError::Length)?
            };
        }
        let out_blk = match output.as_deref_mut() {
            Some(o) => o.get_mut(start..end),
            None => buf.get_mut(..len),
        }
        .ok_or(BatchError::Length)?;
        let st_blk = match row_status.as_deref_mut() {
            Some(s) => s.get_mut(start..end),
            None => status_buf.get_mut(..len),
        }
        .ok_or(BatchError::Length)?;
        let block_cols = cols.get(..arity).ok_or(BatchError::InputCount)?;
        run(kernel, nan, block_cols, &mut [&mut *out_blk], st_blk)?;
        let block_row = first_row.saturating_add(u64::try_from(start).unwrap_or(u64::MAX));
        record_block(out_blk, st_blk, block_row, stats)?;
        start = end;
    }
    Ok(())
}

/// Calls the table function `function` (an id) for `rows` rows, in `f64`, and gives statistics
/// of its result.
///
/// The statistics are the parts of `stats` that are present: a summary, counts below and
/// above limits, a histogram and a summary for each group (see
/// [`BulkStatistics`](num_core::bulk::BulkStatistics)). Each row has the bits of
/// [`call_batch`]. A row that failed (status not 0, or a result that is not finite) is
/// counted as failed and left out of the other statistics. `first_row` is the number of the
/// first row of this call in the whole file: the largest and smallest values are reported with
/// their row in the whole file, and the group numbers `ids[row]` are read with that number.
/// Call it again for the next chunk with the next `first_row`, and the same `stats` goes on.
///
/// The statistics describe the results of the formula for the given inputs. They are not the
/// uncertainty of the inputs. A percentile from a histogram is a range between two bin edges,
/// not one number.
///
/// # Usage
///
/// `output` is the result column, or `None` when only the statistics are wanted: the call then
/// uses a small buffer on the stack and allocates nothing. `row_status` is the status of each
/// row, or `None`. A column of length 1 in `inputs` is used for every row. Threads can each
/// call a part of the rows with their own `stats` and join them with
/// [`RunningSummary::merge`](num_core::bulk::RunningSummary::merge).
///
/// # Examples
///
/// ```
/// use num_core::bulk::{BulkStatistics, RunningSummary};
/// use ricemath_special::bulk::{call_batch_stats, function_id};
/// let id = function_id("erf").unwrap();
/// let x = [0.0, 0.5, f64::NAN, 2.0];
/// let mut s = RunningSummary::new();
/// let mut stats = BulkStatistics { summary: Some(&mut s), ..Default::default() };
/// call_batch_stats(id, &[&x], 4, 0, None, None, &mut stats).unwrap();
/// assert_eq!((s.count(), s.failed()), (3, 1));
/// assert_eq!(s.max().unwrap().0, 3);
/// ```
///
/// # See also
///
/// - [`call_batch`]: the same rows, with the result column only.
/// - [`call_batch_stats_f32`]: the `f32` form.
///
/// # Errors
///
/// A [`BatchError`] for an unknown id, a wrong number of input columns, a column of another
/// length than `rows` (or 1), or a statistics part that refuses the call (a bad group number).
/// A bad group number in `ids` is found before the first row is called.
///
/// # References
///
/// The running mean and variance of the summary are updated one value at a time with the
/// method of Welford (1962), and two summaries are merged with the pairwise formulas that
/// Chan, Golub and `LeVeque` (1983) analyse; both are in `num_core::bulk`. Each row uses the
/// plain function: see the `# References` part of that function. The full references are in
/// `spec/bulk.yaml`:
///
/// - Welford, B. P. (1962). Note on a Method for Calculating Corrected Sums of Squares and
///   Products. Technometrics 4(3), 419-420. doi:10.1080/00401706.1962.10490022
/// - Chan, T. F., Golub, G. H. and `LeVeque`, R. J. (1983). Algorithms for Computing the Sample
///   Variance: Analysis and Recommendations. The American Statistician 37(3), 242-247.
///   doi:10.1080/00031305.1983.10483115
pub fn call_batch_stats(
    function: usize,
    inputs: &[&[f64]],
    rows: usize,
    first_row: u64,
    output: Option<&mut [f64]>,
    row_status: Option<&mut [i32]>,
    stats: &mut BulkStatistics<'_, '_>,
) -> Result<(), BatchError> {
    let e = TABLE.get(function).ok_or(BatchError::UnknownFunction)?;
    run_stats(
        (e.k64, f64::NAN),
        inputs,
        rows,
        first_row,
        output,
        row_status,
        stats,
    )
}

/// Calls the table function `function` (an id) for `rows` rows, in `f32`, and gives statistics
/// of its result.
///
/// Same as [`call_batch_stats`], with the `f32` plain function. The statistics are made from
/// the `f32` results converted to `f64`.
///
/// # Usage
///
/// As [`call_batch_stats`].
///
/// # Examples
///
/// ```
/// use num_core::bulk::{BulkStatistics, RunningSummary};
/// use ricemath_special::bulk::{call_batch_stats_f32, function_id};
/// let id = function_id("erf").unwrap();
/// let x = [0.0_f32, 0.5, f32::NAN];
/// let mut s = RunningSummary::new();
/// let mut stats = BulkStatistics { summary: Some(&mut s), ..Default::default() };
/// call_batch_stats_f32(id, &[&x], 3, 0, None, None, &mut stats).unwrap();
/// assert_eq!((s.count(), s.failed()), (2, 1));
/// ```
///
/// # See also
///
/// - [`call_batch_stats`]: the `f64` form.
///
/// # Errors
///
/// As [`call_batch_stats`].
///
/// # References
///
/// As [`call_batch_stats`]: Welford (1962) and Chan, Golub and `LeVeque` (1983); see
/// `spec/bulk.yaml`.
pub fn call_batch_stats_f32(
    function: usize,
    inputs: &[&[f32]],
    rows: usize,
    first_row: u64,
    output: Option<&mut [f32]>,
    row_status: Option<&mut [i32]>,
    stats: &mut BulkStatistics<'_, '_>,
) -> Result<(), BatchError> {
    let e = TABLE.get(function).ok_or(BatchError::UnknownFunction)?;
    run_stats(
        (e.k32, f32::NAN),
        inputs,
        rows,
        first_row,
        output,
        row_status,
        stats,
    )
}
