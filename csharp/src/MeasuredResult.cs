using System.Globalization;

namespace RiceMath.Special;

/// <summary>The result of a call with uncertain inputs.</summary>
public sealed record MeasuredResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;

    internal MeasuredResult(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string? reason)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        Warnings = warnings;
        Reason = reason;
    }

    /// <summary>Gets the value. It has the same bits as the plain call. Throws <see cref="SpecialException"/> of kind <see cref="SpecialErrorKind.Unavailable"/> when the output is unavailable.</summary>
    public double Value => IsAvailable ? value : throw SpecialException.Unavailable(Reason!);

    /// <summary>Gets the standard deviation of the value. Throws when the output is unavailable.</summary>
    public double StdDev => IsAvailable ? stdDev : throw SpecialException.Unavailable(Reason!);

    /// <summary>Gets a copy of the partial derivatives of the value, in the order of the inputs of the plain function.</summary>
    public double[] Gradient => (double[])gradient.Clone();

    /// <summary>Gets the warnings, for example a near_limit input. The list is empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets the reason why the output is unavailable, or null.</summary>
    public string? Reason { get; }

    /// <summary>Gets a value that tells if the output has a usable value.</summary>
    public bool IsAvailable => Reason is null;

    internal MeasuredResult WithLeadingGradient(int count)
    {
        double[] wide = new double[count + gradient.Length];
        gradient.CopyTo(wide, count);
        return new MeasuredResult(value, stdDev, wide, Warnings, Reason);
    }

    /// <summary>Shows the value, the deviation and the warnings.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        string body = IsAvailable
            ? string.Create(CultureInfo.InvariantCulture, $"{value:R} +/- {stdDev:R}")
            : "unavailable: " + Reason;
        return Warnings.Count == 0 ? body : body + " [" + string.Join("; ", Warnings) + "]";
    }
}
