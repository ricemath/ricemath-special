using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Special;

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeStats
{
    public nuint Size;
    public ulong* Summary;
    public nuint LimitCount;
    public NativeLimit* Limits;
    public nuint BinCount;
    public double Low;
    public double High;
    public ulong* BinCounts;
    public ulong Below;
    public ulong Above;
    public nuint GroupCount;
    public ulong* Groups;
    public nuint GroupIdCount;
    public uint* GroupIds;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeLimit
{
    public double Limit;
    public ulong Below;
    public ulong AtOrAbove;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeSummaryValues
{
    public ulong Count;
    public ulong Failed;
    public double Mean;
    public double StdDev;
    public ulong MinRow;
    public double Min;
    public ulong MaxRow;
    public double Max;
}

internal static unsafe partial class Native
{
    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_call_batch_stats")]
    internal static partial int CallBatchStats(int function, nuint rows, ulong firstRow, nuint inputCount, double** inputs, double* output, int* rowStatus, NativeStats* stats);

    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_summary_init")]
    internal static partial int SummaryInit(ulong* summaries, nuint count);

    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_summary_values_get")]
    internal static partial int SummaryValuesGet(ulong* summary, NativeSummaryValues* values);

    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_bulk_stats_merge")]
    internal static partial int BulkStatsMerge(NativeStats* into, NativeStats* other);
}

/// <summary>The summary of some results. With <see cref="Count"/> 0 the mean, deviation, smallest and largest are NaN.</summary>
public readonly record struct SummaryValues(ulong Count, ulong Failed, double Mean, double StdDev, ulong MinRow, double Min, ulong MaxRow, double Max);

/// <summary>The rows below a limit and the rows at or above it.</summary>
public readonly record struct LimitCounts(double Limit, ulong Below, ulong AtOrAbove);

/// <summary>Bin counts between <see cref="Low"/> and <see cref="High"/>; <see cref="Below"/> and <see cref="Above"/> count the rows outside.</summary>
public sealed record HistogramValues(double Low, double High, ulong[] Counts, ulong Below, ulong Above);

/// <summary>
/// The statistics of a bulk call, with named properties and <see cref="Merge"/>. The numbers are calculated in the
/// C library. Pass the object back to a later call to continue over chunks of a file; join the objects of several
/// threads with <see cref="Merge"/>. The statistics describe the results of the formula, not the uncertainty of the inputs.
/// </summary>
public sealed unsafe class BulkStatistics
{
    private const int MaxLimits = 16;
    private const int MaxBins = 256;
    private const int SummaryWords = 10;

    private readonly bool hasSummary;
    private readonly ulong[] summary = GC.AllocateArray<ulong>(SummaryWords, pinned: true);
    private readonly NativeLimit[] limits;
    private readonly ulong[] counts;
    private readonly ulong[] groupState;
    private readonly uint[] groupIds;
    private readonly int groupTotal;
    private readonly int binTotal;
    private readonly NativeStats[] native = GC.AllocateArray<NativeStats>(1, pinned: true);

    /// <summary>Makes empty statistics with the parts that are asked for.</summary>
    /// <param name="summary">Whether the summary of all rows is wanted.</param>
    /// <param name="limits">Up to 16 limits; each is counted as below and at or above.</param>
    /// <param name="histogram">Low and high edge and the number of bins (1 to 256), or null.</param>
    /// <param name="groups">One group number for each row of the whole file, or null.</param>
    public BulkStatistics(bool summary = true, double[]? limits = null, (double Low, double High, int Bins)? histogram = null, uint[]? groups = null)
    {
        limits ??= [];
        if (limits.Length > MaxLimits)
        {
            throw SpecialException.Invalid("limits", "at most 16 limits");
        }

        this.hasSummary = summary;
        this.limits = GC.AllocateArray<NativeLimit>(Math.Max(limits.Length, 1), pinned: true);
        for (int i = 0; i < limits.Length; i++)
        {
            this.limits[i].Limit = limits[i];
        }

        if (histogram is { } h)
        {
            if (h.Bins is < 1 or > MaxBins || !(h.Low < h.High))
            {
                throw SpecialException.Invalid("histogram", "needs low < high and 1 to 256 bins");
            }

            this.binTotal = h.Bins;
        }

        this.counts = GC.AllocateArray<ulong>(Math.Max(this.binTotal, 1), pinned: true);
        this.groupIds = GC.AllocateArray<uint>(Math.Max(groups?.Length ?? 0, 1), pinned: true);
        groups?.CopyTo(this.groupIds, 0);
        if (groups is { Length: > 0 })
        {
            this.groupTotal = (int)groups.Max() + 1;
        }

        this.groupState = GC.AllocateArray<ulong>(Math.Max(this.groupTotal, 1) * SummaryWords, pinned: true);
        fixed (ulong* s = this.summary)
        fixed (ulong* g = this.groupState)
        {
            _ = Native.SummaryInit(s, 1);
            _ = Native.SummaryInit(g, (nuint)this.groupTotal);
        }

        this.native[0] = new NativeStats
        {
            Size = (nuint)sizeof(NativeStats),
            Summary = this.hasSummary ? Address(this.summary) : null,
            LimitCount = (nuint)limits.Length,
            Limits = limits.Length > 0 ? Address(this.limits) : null,
            BinCount = (nuint)this.binTotal,
            Low = histogram?.Low ?? 0.0,
            High = histogram?.High ?? 0.0,
            BinCounts = this.binTotal > 0 ? Address(this.counts) : null,
            GroupCount = (nuint)this.groupTotal,
            Groups = this.groupTotal > 0 ? Address(this.groupState) : null,
            GroupIdCount = (nuint)(groups?.Length ?? 0),
            GroupIds = groups is { Length: > 0 } ? Address(this.groupIds) : null,
        };
    }

    /// <summary>The summary of all rows, or null when it was not asked for.</summary>
    public SummaryValues? Summary => this.hasSummary ? ReadSummary(Address(this.summary)) : null;

    /// <summary>The counts on each side of each limit.</summary>
    public IReadOnlyList<LimitCounts> Limits =>
        [.. this.limits.Take((int)this.native[0].LimitCount).Select(l => new LimitCounts(l.Limit, l.Below, l.AtOrAbove))];

    /// <summary>The histogram, or null when it was not asked for.</summary>
    public HistogramValues? Histogram =>
        this.binTotal == 0
            ? null
            : new HistogramValues(this.native[0].Low, this.native[0].High, this.counts.Take(this.binTotal).ToArray(), this.native[0].Below, this.native[0].Above);

    /// <summary>The summary of each group, in the order of the group numbers.</summary>
    public IReadOnlyList<SummaryValues> Groups
    {
        get
        {
            List<SummaryValues> list = [];
            for (int i = 0; i < this.groupTotal; i++)
            {
                list.Add(ReadSummary(Address(this.groupState) + (i * SummaryWords)));
            }

            return list;
        }
    }

    /// <summary>Adds the counts of <paramref name="other"/> to this object; both need the same parts, limits and edges.</summary>
    /// <exception cref="SpecialException">The two objects have different parts.</exception>
    public void Merge(BulkStatistics other)
    {
        ArgumentNullException.ThrowIfNull(other);
        fixed (NativeStats* into = this.native)
        fixed (NativeStats* from = other.native)
        {
            if (ReferenceEquals(this, other) || Native.BulkStatsMerge(into, from) != 0)
            {
                throw SpecialException.Invalid("statistics", "the statistics have different parts and cannot be merged");
            }
        }
    }

    internal NativeStats* NativePointer => (NativeStats*)Unsafe.AsPointer(ref this.native[0]);

    private static T* Address<T>(T[] array)
        where T : unmanaged => (T*)Unsafe.AsPointer(ref MemoryMarshal.GetArrayDataReference(array));

    private static SummaryValues ReadSummary(ulong* state)
    {
        NativeSummaryValues v;
        _ = Native.SummaryValuesGet(state, &v);
        return new SummaryValues(v.Count, v.Failed, v.Mean, v.StdDev, v.MinRow, v.Min, v.MaxRow, v.Max);
    }
}

/// <summary>The result of a bulk call with statistics.</summary>
/// <param name="Value">The value column; empty when values were not asked for.</param>
/// <param name="Status">The status column: 0 for a good row, else the code of the bulk table.</param>
/// <param name="Statistics">The statistics that were passed in, now with the rows of this call counted; null when none were passed.</param>
public sealed record BulkResult(double[] Value, int[] Status, BulkStatistics? Statistics);

public static unsafe partial class SpecialFunctions
{
    /// <summary>
    /// The bulk call with the optional statistics parameter. With <paramref name="statistics"/> null it gives what
    /// <see cref="CallArray(string, double[][])"/> gives. Otherwise the C library also counts the results into
    /// <paramref name="statistics"/>.
    /// </summary>
    /// <param name="name">The C name of the function.</param>
    /// <param name="columns">One column for each input of the function; a column of length 1 is used for every row.</param>
    /// <param name="statistics">The statistics to count into, or null.</param>
    /// <param name="firstRow">The number of the first row of this call in the whole file.</param>
    /// <param name="values">False leaves the value column empty when only the statistics are wanted.</param>
    /// <returns>The value column, the status column and the statistics.</returns>
    /// <exception cref="SpecialException">The call itself is wrong.</exception>
    public static BulkResult CallArray(string name, double[][] columns, BulkStatistics? statistics = null, ulong firstRow = 0, bool values = true)
    {
        if (statistics is null)
        {
            if (!values || firstRow != 0)
            {
                throw SpecialException.Invalid("statistics", "firstRow and values need a statistics object");
            }

            (double[] plainValue, int[] plainStatus) = CallArray(name, columns);
            return new BulkResult(plainValue, plainStatus, null);
        }

        if (columns.Length is < 1 or > 2 || Native.FunctionId(name, out int id) != 0 || Native.FunctionArity(id) != columns.Length)
        {
            throw SpecialException.Invalid("columns", "unknown function or wrong number of columns");
        }

        int rows = columns.Select(c => c.Length).Where(n => n != 1).DefaultIfEmpty(1).First();
        if (columns.Any(c => c.Length != 1 && c.Length != rows))
        {
            throw SpecialException.Invalid("columns", "columns of other lengths");
        }

        double[][] wide = [.. columns.Select(c => c.Length == rows ? c : Enumerable.Repeat(c[0], rows).ToArray())];
        double[] value = new double[values ? rows : 0];
        int[] status = new int[rows];
        if (rows > 0)
        {
            fixed (double* first = wide[0])
            fixed (double* second = wide[^1])
            fixed (double* output = value)
            fixed (int* codes = status)
            {
                double** inputs = stackalloc double*[2];
                inputs[0] = first;
                inputs[1] = second;
                if (Native.CallBatchStats(id, (nuint)rows, firstRow, (nuint)columns.Length, inputs, values ? output : null, codes, statistics.NativePointer) != 0)
                {
                    throw SpecialException.Invalid("columns", "the C library refused the call");
                }
            }
        }

        for (int i = 0; values && i < rows; i++)
        {
            if (status[i] != 0)
            {
                value[i] = double.NaN;
            }
        }

        return new BulkResult(value, status, statistics);
    }
}
