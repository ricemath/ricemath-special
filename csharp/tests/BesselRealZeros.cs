using System.Globalization;
using RiceMath.Special;

namespace RiceMath.Special.Tests;

/// <summary>Replays the Bessel real-order and zeros reference files with the tolerance of the Rust tests.</summary>
internal static class BesselRealZeros
{
    private static void Require(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static double Number(string text) => double.Parse(text, CultureInfo.InvariantCulture);

    private static IEnumerable<string[]> Rows(string path) =>
        File.ReadLines(path).Where(l => !l.StartsWith('#') && !l.StartsWith("function\t", StringComparison.Ordinal))
            .Select(l => l.Split('\t'));

    private static bool Near(double y, double o, double bound) =>
        Math.Abs((y - o) / o) <= bound || Math.Abs(y - o) <= 1e-15;

    private static double BoundIk(double nu, double x)
    {
        double a = Math.Abs(nu);
        return a >= 1.0 && x >= 0.5 * a && x <= 2.0 * a ? 1e-13 : 5e-15;
    }

    private static double BoundJy(double nu, double x)
    {
        double a = Math.Abs(nu);
        if (Math.Abs(nu - Math.Round(nu)) < 1e-12)
        {
            return 1e-14;
        }

        return a >= 1.0 && x >= 0.5 * a && x <= 2.0 * a ? 1e-13 : 2.2e-15;
    }

    internal static void Run()
    {
        int checkedValues = 0;
        foreach (string[] r in Rows("tests/data/bessel_real/ik.tsv"))
        {
            double nu = Number(r[1]);
            double x = Number(r[2]);
            Func<double, double, double>[] fs =
            [
                SpecialFunctions.BesselINu, SpecialFunctions.BesselKNu,
                SpecialFunctions.BesselINuScaled, SpecialFunctions.BesselKNuScaled,
            ];
            for (int k = 0; k < 4; k++)
            {
                if (r[3 + k] == "-")
                {
                    continue;
                }

                Require(Near(fs[k](nu, x), Number(r[3 + k]), BoundIk(nu, x)), $"ik column {k} nu {nu} x {x}");
                checkedValues++;
            }

            if (r[3] != "-" && r[4] != "-")
            {
                (double i, double kk) = SpecialFunctions.BesselIkNu(nu, x);
                Require(i == SpecialFunctions.BesselINu(nu, x) && kk == SpecialFunctions.BesselKNu(nu, x), "ik pair");
            }
        }

        int refused = 0;
        foreach (string[] r in Rows("tests/data/bessel_real/jy.tsv"))
        {
            double nu = Number(r[1]);
            double x = Number(r[2]);
            for (int k = 0; k < 2; k++)
            {
                if (r[3 + k] == "-")
                {
                    continue;
                }

                try
                {
                    double got = k == 0 ? SpecialFunctions.BesselJNu(nu, x) : SpecialFunctions.BesselYNu(nu, x);
                    Require(Near(got, Number(r[3 + k]), BoundJy(nu, x)), $"jy column {k} nu {nu} x {x}");
                    checkedValues++;
                }
                catch (SpecialException error)
                {
                    // "not supported" arrives as an exception of the kind NoValue, never as a NaN.
                    Require(error.Kind == SpecialErrorKind.NoValue && error.Reason.StartsWith("not supported", StringComparison.Ordinal), $"refusal {error.Message}");
                    refused++;
                }
            }
        }

        Require(checkedValues > 4000 && refused > 100, $"counts {checkedValues} {refused}");
        (double j, double y) = SpecialFunctions.BesselJyNu(0.5, 1.0);
        Require(j == SpecialFunctions.BesselJNu(0.5, 1.0) && y == SpecialFunctions.BesselYNu(0.5, 1.0), "jy pair");

        int zeros = 0;
        int index = 0;
        foreach (string[] r in Rows("tests/data/bessel_zeros/zeros.tsv"))
        {
            if (index++ % 3 != 0)
            {
                continue;
            }

            uint n = uint.Parse(r[1], CultureInfo.InvariantCulture);
            uint k = uint.Parse(r[2], CultureInfo.InvariantCulture);
            double want = Number(r[3]);
            double got = r[0] switch
            {
                "bessel_j_zero" or "bessel_j_zeros" => SpecialFunctions.BesselJZero(n, k),
                "bessel_y_zero" => SpecialFunctions.BesselYZero(n, k),
                _ => SpecialFunctions.BesselJPrimeZero(n, k),
            };
            double ulp = Math.BitIncrement(Math.Abs(want)) - Math.Abs(want);
            Require(Math.Abs(got - want) <= 4.0 * ulp, $"{r[0]} n {n} k {k}");
            zeros++;
        }

        Require(zeros > 700, $"zero rows {zeros}");
        double[] fill = new double[4];
        SpecialFunctions.BesselJZeros(1, fill);
        for (uint i = 0; i < 4; i++)
        {
            Require(fill[i] == SpecialFunctions.BesselJZero(1, i + 1), "fill equals single calls");
        }

        float[] fill32 = new float[2];
        SpecialFunctions.BesselJZeros(0, fill32);
        Require(Math.Abs(fill32[0] - 2.4048255577) < 1e-5, "float fill");

        ExpectError(() => SpecialFunctions.BesselYZero(101, 1), SpecialErrorKind.InvalidInput);
        ExpectError(() => SpecialFunctions.BesselJZero(0, 0), SpecialErrorKind.InvalidInput);
        ExpectError(() => SpecialFunctions.BesselJNu(0.5, -1.0), SpecialErrorKind.InvalidInput);
        ExpectError(() => SpecialFunctions.BesselJZeros(101, fill), SpecialErrorKind.InvalidInput);
        Console.WriteLine("bessel real order and zeros: reference files, pairs, fills and errors");
    }

    private static void ExpectError(Action call, SpecialErrorKind kind)
    {
        try
        {
            call();
        }
        catch (SpecialException error)
        {
            Require(error.Kind == kind && error.Reason.Length > 0, "error kind");
            return;
        }

        throw new InvalidOperationException("no exception");
    }
}
