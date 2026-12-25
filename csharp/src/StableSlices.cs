using System.Runtime.InteropServices;

namespace RiceMath.Special;

internal static partial class Native
{
    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_logsumexp")]
    internal static unsafe partial int LogSumExp(double* x, ulong len, out double result, ref ErrorDetail detail);

    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_logsumexp_f32")]
    internal static unsafe partial int LogSumExpF32(float* x, ulong len, out float result, ref ErrorDetail detail);

    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_logsumexp_weighted")]
    internal static unsafe partial int LogSumExpWeighted(double* x, double* w, ulong len, out double result, out double sign, ref ErrorDetail detail);

    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_logsumexp_weighted_f32")]
    internal static unsafe partial int LogSumExpWeightedF32(float* x, float* w, ulong len, out float result, out float sign, ref ErrorDetail detail);
}

public static partial class SpecialFunctions
{
    /// <summary>Gives ln of the sum of e^x over the values, without overflow.</summary>
    /// <param name="x">The values; an empty span gives negative infinity.</param>
    /// <returns>The value of the function.</returns>
    /// <exception cref="SpecialException">The library rejects the input.</exception>
    public static unsafe double LogSumExp(ReadOnlySpan<double> x)
    {
        ErrorDetail detail = default;
        fixed (double* p = x)
        {
            int code = Native.LogSumExp(p, (ulong)x.Length, out double result, ref detail);
            return code == 0 ? result : throw SpecialException.FromCode(code, in detail);
        }
    }

    /// <summary>The <c>float</c> form of <see cref="LogSumExp(ReadOnlySpan{double})"/>.</summary>
    /// <param name="x">The values.</param>
    /// <returns>The value of the function.</returns>
    /// <exception cref="SpecialException">The library rejects the input.</exception>
    public static unsafe float LogSumExp(ReadOnlySpan<float> x)
    {
        ErrorDetail detail = default;
        fixed (float* p = x)
        {
            int code = Native.LogSumExpF32(p, (ulong)x.Length, out float result, ref detail);
            return code == 0 ? result : throw SpecialException.FromCode(code, in detail);
        }
    }

    /// <summary>Gives ln|sum(w e^x)| and the sign of the sum.</summary>
    /// <param name="x">The exponents.</param>
    /// <param name="w">The weights; the same length as <paramref name="x"/>.</param>
    /// <returns>The log of the absolute value, and the sign.</returns>
    /// <exception cref="SpecialException">The library rejects the input.</exception>
    public static unsafe (double Value, double Sign) LogSumExpWeighted(ReadOnlySpan<double> x, ReadOnlySpan<double> w)
    {
        ErrorDetail detail = default;
        fixed (double* p = x)
        fixed (double* q = w)
        {
            int code = Native.LogSumExpWeighted(p, q, (ulong)x.Length, out double result, out double sign, ref detail);
            return code == 0 ? (result, sign) : throw SpecialException.FromCode(code, in detail);
        }
    }

    /// <summary>The <c>float</c> form of <see cref="LogSumExpWeighted(ReadOnlySpan{double}, ReadOnlySpan{double})"/>.</summary>
    /// <param name="x">The exponents.</param>
    /// <param name="w">The weights.</param>
    /// <returns>The log of the absolute value, and the sign.</returns>
    /// <exception cref="SpecialException">The library rejects the input.</exception>
    public static unsafe (float Value, float Sign) LogSumExpWeighted(ReadOnlySpan<float> x, ReadOnlySpan<float> w)
    {
        ErrorDetail detail = default;
        fixed (float* p = x)
        fixed (float* q = w)
        {
            int code = Native.LogSumExpWeightedF32(p, q, (ulong)x.Length, out float result, out float sign, ref detail);
            return code == 0 ? (result, sign) : throw SpecialException.FromCode(code, in detail);
        }
    }
}
