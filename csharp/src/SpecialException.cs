using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Special;

/// <summary>The kind of an error of the C library.</summary>
public enum SpecialErrorKind
{
    /// <summary>No error.</summary>
    Ok = 0,

    /// <summary>An input is outside the domain of the function.</summary>
    InvalidInput = 1,

    /// <summary>The function has no value for the input.</summary>
    NoValue = 2,

    /// <summary>The calculation did not converge.</summary>
    NoConvergence = 3,

    /// <summary>A required pointer was null.</summary>
    NullPointer = 4,

    /// <summary>The library caught an internal panic.</summary>
    Panic = 5,

    /// <summary>The library reported a kind that this binding does not know.</summary>
    UnknownError = 6,

    /// <summary>The correlation matrix is not valid.</summary>
    InvalidCorrelation = 7,

    /// <summary>The only output has no usable value, or an unavailable output was read.</summary>
    Unavailable = 8,

    /// <summary>A std_dev is negative, infinite or NaN.</summary>
    BadStdDev = 9,
}

[InlineArray(32)]
internal struct FieldBuffer
{
    private byte element;
}

[InlineArray(128)]
internal struct ReasonBuffer
{
    private byte element;
}

[StructLayout(LayoutKind.Sequential)]
internal struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public FieldBuffer Field;
    public ReasonBuffer Reason;
}

/// <summary>An error of the C library. It holds every field of the C error detail.</summary>
public sealed class SpecialException : Exception
{
    private SpecialException(SpecialErrorKind kind, in ErrorDetail detail, string field, string reason, int code)
        : base(FormatMessage(kind, detail, field, reason, code))
    {
        Kind = kind;
        Code = code;
        ArgumentPosition = (code >> 8) == 0 ? -1 : (code >> 8) - 1;
        Set = detail.Set;
        Expected = detail.Expected;
        Found = detail.Found;
        Index = detail.Index;
        ExpectedValue = detail.ExpectedValue;
        FoundValue = detail.FoundValue;
        Field = field;
        Reason = reason;
    }

    private SpecialException(SpecialErrorKind kind, string field, string reason)
        : base($"{kind}: field={field} reason={reason}")
    {
        Kind = kind;
        ArgumentPosition = -1;
        Field = field;
        Reason = reason;
    }

    /// <summary>Gets the error kind.</summary>
    public SpecialErrorKind Kind { get; }

    /// <summary>Gets the code of the C error detail (kind plus 256 times position plus one).</summary>
    public int Code { get; }

    /// <summary>Gets the zero-based position of the argument in the C signature, or -1 if absent.</summary>
    public int ArgumentPosition { get; }

    /// <summary>Gets the set mask of the C error detail. This library leaves it at zero.</summary>
    public uint Set { get; }

    /// <summary>Gets the expected count of the C error detail.</summary>
    public ulong Expected { get; }

    /// <summary>Gets the found count of the C error detail.</summary>
    public ulong Found { get; }

    /// <summary>Gets the index of the C error detail.</summary>
    public ulong Index { get; }

    /// <summary>Gets the expected value of the C error detail.</summary>
    public double ExpectedValue { get; }

    /// <summary>Gets the found value of the C error detail.</summary>
    public double FoundValue { get; }

    /// <summary>Gets the name of the core argument.</summary>
    public string Field { get; }

    /// <summary>Gets the explanation of the error.</summary>
    public string Reason { get; }

    internal static SpecialException BadStdDev(double found)
    {
        return new SpecialException(SpecialErrorKind.BadStdDev, "std_dev", "must be finite and not negative, found " + found.ToString("R", System.Globalization.CultureInfo.InvariantCulture));
    }

    internal static SpecialException Unavailable(string reason)
    {
        return new SpecialException(SpecialErrorKind.Unavailable, "value", reason);
    }

    internal static SpecialException Invalid(string field, string reason)
    {
        return new SpecialException(SpecialErrorKind.InvalidInput, field, reason);
    }

    internal static SpecialException FromCode(int code, in ErrorDetail detail)
    {
        int raw = Native.ErrorKind(code);
        SpecialErrorKind kind = raw is >= 1 and <= 8 ? (SpecialErrorKind)raw : SpecialErrorKind.UnknownError;
        ErrorDetail copy = detail;
        string field = Text(copy.Field);
        string reason = Text(copy.Reason);
        return new SpecialException(kind, in detail, field, reason, code);
    }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }

    private static string FormatMessage(SpecialErrorKind kind, in ErrorDetail detail, string field, string reason, int code)
    {
        return $"{kind}: field={field} reason={reason} code={code} set={detail.Set} expected={detail.Expected} "
            + $"found={detail.Found} index={detail.Index} expected_value={detail.ExpectedValue:R} found_value={detail.FoundValue:R}";
    }
}
