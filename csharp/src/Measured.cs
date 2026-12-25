namespace RiceMath.Special;

/// <summary>A value with a standard deviation, in the unit of the value. For a temperature the deviation is a difference.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation: finite and not negative. Zero is an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Gets the standard deviation. A negative, infinite or NaN value throws <see cref="SpecialException"/> of kind <see cref="SpecialErrorKind.BadStdDev"/>.</summary>
    public double StdDev { get; } = Check(StdDev);

    /// <summary>Makes an exact input: the standard deviation is zero.</summary>
    /// <param name="x">The value.</param>
    /// <returns>The measured value.</returns>
    public static Measured Exact(double x)
    {
        return new Measured(x, 0.0);
    }

    private static double Check(double stdDev)
    {
        return stdDev >= 0.0 && !double.IsInfinity(stdDev) ? stdDev : throw SpecialException.BadStdDev(stdDev);
    }
}
