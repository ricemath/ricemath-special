using System.Globalization;
using System.Reflection;
using RiceMath.Special;

namespace RiceMath.Special.Tests;

/// <summary>Checks of the Measured overloads and the Propagate methods. Run from the repository root.</summary>
internal static class UncertainTests
{
    internal static void Run()
    {
        PlainCallsCompile();
        Replay("tests/data/uncertain_reference.tsv", 100);
        Replay("tests/data/uncertain_reference_newer.tsv", 40);
        Warning();
        BadStdDevs();
        Unavailable();
        Correlation();
        Counts();
        Console.WriteLine("uncertain tests: all passed");
    }

    private static void Require(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    // Plain calls with double and float arguments compile without a cast, and the uncertain value has the same bits.
    private static void PlainCallsCompile()
    {
        double d = SpecialFunctions.Erf(0.5);
        float f = SpecialFunctions.Erf(0.5f);
        double b = SpecialFunctions.Beta(2.0, 3.0);
        float bf = SpecialFunctions.Beta(2.0f, 3.0f);
        double e = SpecialFunctions.ExpintEn(2, 1.5);
        float ef = SpecialFunctions.ExpintEn(2, 1.5f);
        Require(BitConverter.DoubleToInt64Bits(d) == BitConverter.DoubleToInt64Bits(SpecialFunctions.Erf(new Measured(0.5, 0.01)).Value), "erf bits");
        Require(BitConverter.DoubleToInt64Bits(b) == BitConverter.DoubleToInt64Bits(SpecialFunctions.Beta(new Measured(2.0, 0.1), Measured.Exact(3.0)).Value), "beta bits");
        Require(BitConverter.DoubleToInt64Bits(e) == BitConverter.DoubleToInt64Bits(SpecialFunctions.ExpintEn(2, new Measured(1.5, 0.1)).Value), "expint bits");
        Require(!float.IsNaN(f) && !float.IsNaN(bf) && !float.IsNaN(ef), "float calls");
    }

    private static double Number(string text)
    {
        return double.Parse(text, CultureInfo.InvariantCulture);
    }

    // The overload of a base name: the one with a Measured parameter.
    private static MethodInfo Overload(string name)
    {
        string pascal = string.Concat(name.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));
        return typeof(SpecialFunctions).GetMethods()
            .Single(m => m.Name == pascal && m.GetParameters().Any(p => p.ParameterType == typeof(Measured)));
    }

    // Replays the rows of the reference table: value, standard deviation and gradient agree.
    private static void Replay(string table, int minimum)
    {
        int rows = 0;
        foreach (string line in File.ReadLines(table))
        {
            if (line.StartsWith('#') || line.Length == 0)
            {
                continue;
            }

            string[] c = line.Split('\t');
            if (c[0].EndsWith("_u", StringComparison.Ordinal) || c[0].EndsWith("_propagate", StringComparison.Ordinal))
            {
                continue;
            }

            string[] xs = c[1].Split('|');
            string[] ds = c[3].Split('|');
            MethodInfo method = Overload(c[0]);
            ParameterInfo[] parameters = method.GetParameters();
            Require(parameters.Length == xs.Length, "parameter count " + c[0]);
            var args = new object[xs.Length];
            for (int i = 0; i < xs.Length; i++)
            {
                double x = Number(xs[i]);
                args[i] = parameters[i].ParameterType == typeof(uint) ? (uint)x
                    : ds[i] == "-" ? Measured.Exact(x) : new Measured(x, 0.01);
            }

            var result = (MeasuredResult)method.Invoke(null, args)!;
            double value = Number(c[2]);
            Require(Math.Abs(result.Value - value) <= (1e-12 * Math.Abs(value)) + 1e-300, $"{c[0]}({c[1]}) value {result.Value:R} vs {value:R}");
            double[] g = result.Gradient;
            // A function with no propagate call in the C library returns an empty gradient.
            bool hasGradient = g.Length > 0;
            int k = 0;
            double variance = 0.0;
            for (int i = 0; i < xs.Length; i++)
            {
                if (parameters[i].ParameterType == typeof(uint))
                {
                    continue;
                }

                if (ds[i] != "-")
                {
                    double want = Number(ds[i]);
                    Require(!hasGradient || Math.Abs(g[k] - want) <= (1e-9 * Math.Abs(want)) + 1e-300, $"{c[0]}({c[1]}) gradient {k}");
                    variance += want * 0.01 * want * 0.01;
                }

                k++;
            }

            Require(!hasGradient || g.Length == k, c[0] + " gradient length");
            double sd = Math.Sqrt(variance);
            Require(Math.Abs(result.StdDev - sd) <= (1e-9 * sd) + 1e-300, $"{c[0]}({c[1]}) std_dev {result.StdDev:R} vs {sd:R}");
            rows++;
        }

        Require(rows >= minimum, "rows replayed " + rows);
        Console.WriteLine($"uncertain replay: {rows} rows");
    }

    private static void Warning()
    {
        MeasuredResult near = SpecialFunctions.ErfInv(new Measured(0.99, 0.01));
        Require(near.IsAvailable && near.Warnings.Count == 1, "one warning");
        Require(near.Warnings[0].Contains("near_limit", StringComparison.Ordinal) && near.Warnings[0].EndsWith(": p", StringComparison.Ordinal), "warning names the input");
        Require(near.ToString().Contains("near_limit", StringComparison.Ordinal), "ToString shows the warning");
        Require(SpecialFunctions.Erf(new Measured(0.5, 0.01)).Warnings.Count == 0, "no warning");
        try
        {
            SpecialFunctions.ErfInv(new Measured(1.5, 0.01));
            throw new InvalidOperationException("no exception");
        }
        catch (SpecialException error)
        {
            Require(error.Kind == SpecialErrorKind.InvalidInput && error.Field == "p", "nominal outside the range is an error");
        }
    }

    private static void BadStdDevs()
    {
        foreach (double bad in new[] { -1.0, double.PositiveInfinity, double.NaN })
        {
            try
            {
                _ = new Measured(1.0, bad);
                throw new InvalidOperationException("no exception");
            }
            catch (SpecialException error)
            {
                Require(error.Kind == SpecialErrorKind.BadStdDev && error.Message.Contains("std_dev", StringComparison.Ordinal), "bad std_dev");
            }

            try
            {
                SpecialFunctions.ErfPropagate([0.5], [bad]);
                throw new InvalidOperationException("no exception");
            }
            catch (SpecialException error)
            {
                Require(error.Kind == SpecialErrorKind.BadStdDev, "bad std_dev in Propagate");
            }
        }

        Require(new Measured(1.0, 0.0).StdDev == 0.0 && default(Measured).StdDev == 0.0, "zero is exact");
    }

    private static void Unavailable()
    {
        var gone = new MeasuredResult(double.NaN, double.NaN, [0.0], [], "jump of the value");
        Require(!gone.IsAvailable && gone.Reason == "jump of the value", "IsAvailable");
        foreach (Func<double> read in new Func<double>[] { () => gone.Value, () => gone.StdDev })
        {
            try
            {
                read();
                throw new InvalidOperationException("no exception");
            }
            catch (SpecialException error)
            {
                Require(error.Kind == SpecialErrorKind.Unavailable && error.Reason == "jump of the value", "unavailable reason");
            }
        }
    }

    private static void Correlation()
    {
        double[] values = [2.0, 3.0];
        double[] devs = [0.1, 0.2];
        MeasuredResult independent = SpecialFunctions.BetaPropagate(values, devs);
        MeasuredResult identity = SpecialFunctions.BetaPropagate(values, devs, [1.0, 0.0, 0.0, 1.0]);
        Require(independent.StdDev == identity.StdDev, "identity matrix equals none");
        MeasuredResult linked = SpecialFunctions.BetaPropagate(values, devs, [1.0, 0.5, 0.5, 1.0]);
        double[] g = linked.Gradient;
        double variance = (g[0] * g[0] * 0.01) + (g[1] * g[1] * 0.04) + (2.0 * g[0] * g[1] * 0.1 * 0.2 * 0.5);
        Require(Math.Abs(linked.StdDev - Math.Sqrt(variance)) <= 1e-12 * linked.StdDev, "variance formula");
        MeasuredResult exact = SpecialFunctions.Beta(Measured.Exact(2.0), Measured.Exact(3.0));
        Require(exact.StdDev == 0.0, "exact inputs give std_dev 0");
        try
        {
            SpecialFunctions.BetaPropagate(values, devs, [1.0, 0.5, 0.5]);
            throw new InvalidOperationException("no exception");
        }
        catch (SpecialException error)
        {
            Require(error.Field == "correlation", "correlation size");
        }

        try
        {
            SpecialFunctions.BetaPropagate(values, [1.0, 2.0], [1.0, 2.0, 2.0, 1.0]);
            throw new InvalidOperationException("no exception");
        }
        catch (SpecialException error)
        {
            Require(error.Kind == SpecialErrorKind.InvalidCorrelation, "correlation kind " + error.Kind);
        }
    }

    private static void Counts()
    {
        try
        {
            SpecialFunctions.BinomialCdf(new Measured(3.0, 0.5), Measured.Exact(10.0), new Measured(0.5, 0.01));
            throw new InvalidOperationException("no exception");
        }
        catch (SpecialException error)
        {
            Require(error.Message.Contains("std_dev", StringComparison.Ordinal), "count std_dev");
        }

        Require(SpecialFunctions.BinomialCdf(Measured.Exact(3.0), Measured.Exact(10.0), new Measured(0.5, 0.01)).Gradient.Length == 3, "gradient length");
    }
}
