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
    }
}
