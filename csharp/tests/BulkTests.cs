using RiceMath.Special;

namespace RiceMath.Special.Tests;

/// <summary>Bulk call: good rows equal the plain call, a bad row is marked, a column of length 1 is used for every row.</summary>
internal static class BulkTests
{
    private static void Require(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    internal static void Run()
    {
        Catalogue();
        double[] x = [1, 2.5, double.NaN, 4];
        (double[] value, int[] status) = SpecialFunctions.CallArray("ln_gamma", x);
        Require(value.Length == 4 && status.Length == 4, "bulk lengths");
        for (int i = 0; i < 4; i++)
        {
            if (i == 2)
            {
                Require(status[i] == 1 && double.IsNaN(value[i]), "bulk bad row is marked");
            }
            else
            {
                Require(status[i] == 0, "bulk status");
                Require(BitConverter.DoubleToInt64Bits(value[i]) == BitConverter.DoubleToInt64Bits(SpecialFunctions.LnGamma(x[i])), "bulk bits");
            }
        }

        double[] p = [0.5, 1, 2, 4];
        (double[] cv, int[] cs) = SpecialFunctions.CallArray("gamma_p", [2.5], p);
        for (int i = 0; i < 4; i++)
        {
            Require(cs[i] == 0, "bulk constant status");
            Require(BitConverter.DoubleToInt64Bits(cv[i]) == BitConverter.DoubleToInt64Bits(SpecialFunctions.GammaP(2.5, p[i])), "bulk constant bits");
        }

        double[] none = [];
        Require(SpecialFunctions.CallArray("ln_gamma", none).Value.Length == 0, "bulk empty column");
        Action[] wrong =
        [
            () => SpecialFunctions.CallArray("no_such_function", x),
            () => SpecialFunctions.CallArray("ln_gamma", x, x),
            () => SpecialFunctions.CallArray("gamma_p", [1, 2], [1, 2, 3]),
        ];
        foreach (Action call in wrong)
        {
            try
            {
                call();
                throw new InvalidOperationException("a wrong call must throw");
            }
            catch (SpecialException error)
            {
                Require(error.Kind == SpecialErrorKind.InvalidInput, "bulk error kind");
            }
        }

        Statistics();
    }

    // Given the catalogue, when its names replay the shared data, then names are unique and results meet the oracle bound.
    private static void Catalogue()
    {
        int count = SpecialFunctions.FunctionCount();
        Require(count > 0, "catalogue count");
        HashSet<string> names = [];
        for (int id = 0; id < count; id++)
        {
            string name = SpecialFunctions.FunctionName(id);
            Require(name.Length > 0 && names.Add(name), "catalogue name");
        }

        int rows = 0;
        foreach (string line in File.ReadLines("tests/data/erfi_normal.tsv").Where(l => !l.StartsWith('#')).Skip(1))
        {
            string[] row = line.Split('\t');
            Require(names.Contains(row[0]), "catalogue replay name");
            if (row[2] != "-")
            {
                continue;
            }

            static double Parse(string s) => double.Parse(s, System.Globalization.CultureInfo.InvariantCulture);
            (double[] value, int[] status) = SpecialFunctions.CallArray(row[0], [Parse(row[1])]);
            double bound = Parse(row[6]) * Math.ScaleB(1.0, -52) * Parse(row[5]);
            Require(status[0] == 0 && Math.Abs(value[0] - Parse(row[3])) <= bound, "catalogue replay value");
            rows++;
        }

        Require(rows > 0, "catalogue replay rows");
        foreach (int id in new[] { -1, count, count + 1, int.MaxValue })
        {
            try
            {
                SpecialFunctions.FunctionName(id);
                throw new InvalidOperationException("invalid catalogue id accepted");
            }
            catch (SpecialException error)
            {
                Require(error.Kind == SpecialErrorKind.InvalidInput && error.Field == "function", "catalogue invalid id");
            }
        }
    }

    private static double[] StatsInput(int n)
    {
        double[] x = new double[n];
        for (int i = 0; i < n; i++)
        {
            x[i] = i % 7 == 3 ? double.NaN : ((i + 1) * 0.004) - 2.0;
        }

        return x;
    }

    private static bool Near(double a, double b, double tolerance) => Math.Abs(a - b) <= tolerance * Math.Max(1.0, Math.Abs(b));

    /// <summary>Statistics in the bulk call: fields equal a second pass, no argument is unchanged, merge equals the whole, groups.</summary>
    private static void Statistics()
    {
        double[] x = StatsInput(500);
        (double[] plain, int[] plainStatus) = SpecialFunctions.CallArray("erf", x);
        double[] good = [.. plain.Where((_, i) => plainStatus[i] == 0)];
        BulkResult r = SpecialFunctions.CallArray("erf", [x], new BulkStatistics(limits: [0.0, 0.5], histogram: (-1.0, 1.0, 8)));
        Require(r.Value.SequenceEqual(plain, new BitEquality()) && r.Status.SequenceEqual(plainStatus), "stats call keeps the plain result");
        SummaryValues sm = r.Statistics!.Summary!.Value;
        double mean = good.Average();
        double sd = Math.Sqrt(good.Sum(v => (v - mean) * (v - mean)) / (good.Length - 1));
        Require(sm.Count == (ulong)good.Length && sm.Failed == (ulong)(x.Length - good.Length), "stats counts");
        Require(Near(sm.Mean, mean, 1e-13) && Near(sm.StdDev, sd, 1e-12), "stats mean and deviation");
        Require(sm.Min == good.Min() && sm.Max == good.Max() && plain[(int)sm.MinRow] == sm.Min, "stats extremes");
        IReadOnlyList<LimitCounts> lim = r.Statistics.Limits;
        Require(lim.Count == 2 && lim[0].Below == (ulong)good.Count(v => v < 0) && lim[1].AtOrAbove == (ulong)good.Count(v => v >= 0.5), "stats limits");
        HistogramValues h = r.Statistics.Histogram!;
        Require(h.Counts.Aggregate(h.Below + h.Above, (a, c) => a + c) == (ulong)good.Length && h.Below == (ulong)good.Count(v => v < -1), "stats histogram");

        BulkResult none = SpecialFunctions.CallArray("erf", [x], statistics: null);
        Require(none.Statistics is null && none.Value.SequenceEqual(plain, new BitEquality()) && none.Status.SequenceEqual(plainStatus), "no statistics argument is unchanged");

        double[] all = StatsInput(300);
        static BulkStatistics Make() => new(limits: [0.25], histogram: (-1.0, 1.0, 5));
        BulkStatistics whole = SpecialFunctions.CallArray("erf", [all], Make(), values: false).Statistics!;
        BulkStatistics a = SpecialFunctions.CallArray("erf", [all[..120]], Make()).Statistics!;
        BulkStatistics b = SpecialFunctions.CallArray("erf", [all[120..]], Make(), 120).Statistics!;
        a.Merge(b);
        Require(a.Summary!.Value.Count == whole.Summary!.Value.Count && a.Summary.Value.Failed == whole.Summary.Value.Failed, "merge counts");
        Require(Near(a.Summary.Value.Mean, whole.Summary.Value.Mean, 1e-13) && a.Summary.Value.MinRow == whole.Summary.Value.MinRow, "merge mean");
        Require(a.Limits.SequenceEqual(whole.Limits) && a.Histogram!.Counts.SequenceEqual(whole.Histogram!.Counts), "merge limits and bins");
        BulkStatistics other = new(summary: false);
        try
        {
            a.Merge(other);
            throw new InvalidOperationException("merge of different parts must throw");
        }
        catch (SpecialException)
        {
        }

        BulkStatistics grouped = new(summary: false, groups: [0, 1, 0, 1, 0, 1]);
        double[] gx = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6];
        SpecialFunctions.CallArray("erf", [gx], grouped);
        Require(grouped.Groups.Count == 2 && grouped.Groups[0].Count == 3, "group counts");
        double groupMean = (SpecialFunctions.Erf(0.1) + SpecialFunctions.Erf(0.3) + SpecialFunctions.Erf(0.5)) / 3.0;
        Require(Near(grouped.Groups[0].Mean, groupMean, 1e-14), "group mean");
        try
        {
            _ = new BulkStatistics(histogram: (1.0, 0.0, 4));
            throw new InvalidOperationException("a bad histogram must throw");
        }
        catch (SpecialException)
        {
        }
    }

    private sealed class BitEquality : IEqualityComparer<double>
    {
        public bool Equals(double x, double y) => BitConverter.DoubleToInt64Bits(x) == BitConverter.DoubleToInt64Bits(y);

        public int GetHashCode(double obj) => obj.GetHashCode();
    }
}
