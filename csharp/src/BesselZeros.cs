using System.Runtime.InteropServices;

namespace RiceMath.Special;

internal static partial class Native
{
    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_bessel_j_zeros")]
    internal static unsafe partial int BesselJZeros(uint n, double* output, ulong len, ref ErrorDetail detail);

    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_bessel_j_zeros_f32")]
    internal static unsafe partial int BesselJZerosF32(uint n, float* output, ulong len, ref ErrorDetail detail);
}

public static partial class SpecialFunctions
{
    /// <summary>Writes the first zeros of the Bessel function J of whole order, smallest first.</summary>
    /// <param name="n">The order, at most 100.</param>
    /// <param name="zeros">The span to fill; it has at most 1000 values.</param>
    /// <exception cref="SpecialException">The order or the length is not supported.</exception>
    public static unsafe void BesselJZeros(uint n, Span<double> zeros)
    {
        ErrorDetail detail = default;
        fixed (double* p = zeros)
        {
            int code = Native.BesselJZeros(n, p, (ulong)zeros.Length, ref detail);
            if (code != 0)
            {
                throw SpecialException.FromCode(code, in detail);
            }
        }
    }

    /// <summary>The <c>float</c> form of <see cref="BesselJZeros(uint, Span{double})"/>.</summary>
    /// <param name="n">The order, at most 100.</param>
    /// <param name="zeros">The span to fill; it has at most 1000 values.</param>
    /// <exception cref="SpecialException">The order or the length is not supported.</exception>
    public static unsafe void BesselJZeros(uint n, Span<float> zeros)
    {
        ErrorDetail detail = default;
        fixed (float* p = zeros)
        {
            int code = Native.BesselJZerosF32(n, p, (ulong)zeros.Length, ref detail);
            if (code != 0)
            {
                throw SpecialException.FromCode(code, in detail);
            }
        }
    }
}
