using System.Runtime.InteropServices;

namespace RiceMath.Special;

/// <summary>Real-order Bessel pairs and the buffer form of the zeros of J.</summary>
public static partial class SpecialFunctions
{
    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_bessel_jy_nu")]
    private static partial int NativeJyNu(double nu, double x, Span<double> result, ref ErrorDetail detail);

    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_bessel_ik_nu")]
    private static partial int NativeIkNu(double nu, double x, Span<double> result, ref ErrorDetail detail);

    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_bessel_j_zeros")]
    private static partial int NativeJZeros(uint n, Span<double> result, ulong len, ref ErrorDetail detail);

    /// <summary>Gives J and Y of real order <paramref name="nu"/> at <paramref name="x"/>.</summary>
    /// <exception cref="SpecialException">The library rejects the input or does not support it.</exception>
    public static (double J, double Y) BesselJyNu(double nu, double x)
    {
        Span<double> pair = stackalloc double[2];
        ErrorDetail detail = default;
        int code = NativeJyNu(nu, x, pair, ref detail);
        return code == 0 ? (pair[0], pair[1]) : throw SpecialException.FromCode(code, in detail);
    }

    /// <summary>Gives I and K of real order <paramref name="nu"/> at <paramref name="x"/>.</summary>
    /// <exception cref="SpecialException">The library rejects the input or does not support it.</exception>
    public static (double I, double K) BesselIkNu(double nu, double x)
    {
        Span<double> pair = stackalloc double[2];
        ErrorDetail detail = default;
        int code = NativeIkNu(nu, x, pair, ref detail);
        return code == 0 ? (pair[0], pair[1]) : throw SpecialException.FromCode(code, in detail);
    }

    /// <summary>Gives the first <paramref name="count"/> positive zeros of J of whole order <paramref name="n"/>.</summary>
    /// <exception cref="SpecialException">The library rejects the input or does not support it.</exception>
    public static double[] BesselJZeros(uint n, int count)
    {
        double[] zeros = new double[count];
        ErrorDetail detail = default;
        int code = NativeJZeros(n, zeros, (ulong)count, ref detail);
        return code == 0 ? zeros : throw SpecialException.FromCode(code, in detail);
    }
}
