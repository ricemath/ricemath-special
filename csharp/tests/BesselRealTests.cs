using System.Globalization;
using RiceMath.Special;

namespace RiceMath.Special.Tests;

internal static class BesselRealTests
{
    internal static void Run()
    {
        Func<double, double, double>[] functions = [SpecialFunctions.BesselJNu, SpecialFunctions.BesselYNu,
            SpecialFunctions.BesselINu, SpecialFunctions.BesselKNu, SpecialFunctions.BesselINuScaled, SpecialFunctions.BesselKNuScaled];
        Func<float, float, float>[] singles = [SpecialFunctions.BesselJNu, SpecialFunctions.BesselYNu,
            SpecialFunctions.BesselINu, SpecialFunctions.BesselKNu, SpecialFunctions.BesselINuScaled, SpecialFunctions.BesselKNuScaled];
        // Given the common tables, when both precisions run, then the Rust error bounds hold.
        foreach (var (file, offset) in new[] { ("jy.tsv", 0), ("ik.tsv", 2) })
        {
            int checkedRows = 0;
            foreach (string line in File.ReadLines("tests/data/bessel_real/" + file))
            {
                if (!line.StartsWith("bessel_", StringComparison.Ordinal)) { continue; }
                string[] c = line.Split('\t');
                double nu = double.Parse(c[1], CultureInfo.InvariantCulture);
                double x = double.Parse(c[2], CultureInfo.InvariantCulture);
                bool whole = Math.Abs(nu - Math.Round(nu)) < 1e-12;
                bool transition = Math.Abs(nu) >= 1 && x >= 0.5 * Math.Abs(nu) && x <= 2 * Math.Abs(nu);
                double relative = offset == 0 && whole ? 1e-14 : transition ? 1e-13 : offset == 0 ? 2.2e-15 : 5e-15;
                for (int i = 3; i < c.Length; i++)
                {
                    if (c[i] == "-") { continue; }
                    double want = double.Parse(c[i], CultureInfo.InvariantCulture);
                    try
                    {
                        double got = functions[offset + i - 3](nu, x);
                        double error = Math.Abs(got - want);
                        Require(error <= relative * Math.Abs(want) || (offset == 0 && error <= 1e-15), line);
                        if ((double)(float)nu == nu && (double)(float)x == x && Math.Abs(want) >= 1e-30 && Math.Abs(want) <= 1e37)
                        {
                            double actual = singles[offset + i - 3]((float)nu, (float)x);
                            Require(Math.Abs(actual - want) <= 1e-6 * Math.Abs(want) || (offset == 0 && Math.Abs(actual - want) <= 1e-6), line);
                        }
                        checkedRows++;
                    }
                    catch (SpecialException error)
                    {
                        Require(offset == 0 && error.Kind == SpecialErrorKind.NoValue && error.Message.Contains("not supported", StringComparison.Ordinal), line);
                        Require(!whole && !(Math.Abs(nu - Math.Round(nu)) >= 0.25 && x <= 1.5 * Math.Sqrt(Math.Abs(nu) + 1)), line);
                    }
                }
            }
            Require(checkedRows > 800, "Bessel replay did not cover the table");
        }
        // Given an invalid order, when every function runs, then its normal exception preserves the detail.
        foreach (var function in functions)
        {
            try { function(201, 1); throw new InvalidOperationException("invalid order accepted"); }
            catch (SpecialException error) { Require(error.Kind == SpecialErrorKind.InvalidInput, "invalid order kind"); }
        }
        foreach (var function in singles)
        {
            try { function(201, 1); throw new InvalidOperationException("invalid single order accepted"); }
            catch (SpecialException error) { Require(error.Kind == SpecialErrorKind.InvalidInput, "invalid single order kind"); }
        }
        Require(SpecialFunctions.BesselJNu(0.0, 0.0) == 1.0, "documented origin example");
        Console.WriteLine("Bessel real-order scalar replay: passed");
    }

    private static void Require(bool condition, string message)
    {
        if (!condition) { throw new InvalidOperationException(message); }
    }
}
