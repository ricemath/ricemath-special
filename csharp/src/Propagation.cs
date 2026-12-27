using System.Runtime.InteropServices;

namespace RiceMath.Special;

[StructLayout(LayoutKind.Sequential)]
internal struct RmMeasured
{
    public double Value;
    public double StdDev;
}

[StructLayout(LayoutKind.Sequential)]
internal struct RmMeasuredOut
{
    public double Value;
    public double StdDev;
    public int Note;
}

/// <summary>Shared steps of the Propagate methods.</summary>
internal static class Propagation
{
    internal delegate int Call(ReadOnlySpan<RmMeasured> input, ReadOnlySpan<double> correlation, ref RmMeasuredOut output, Span<double> gradient, ref ErrorDetail detail);

    // Keep argument validation, buffers and result conversion common to scalar propagation calls.
    internal static MeasuredResult Run(Call call, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation, string[] names)
    {
        RmMeasured[] input = Pack(values, stdDevs, correlation, names.Length);
        double[] gradient = new double[names.Length];
        RmMeasuredOut output = default;
        ErrorDetail detail = default;
        int code = call(input, correlation, ref output, gradient, ref detail);
        return Finish(code, in detail, in output, gradient, names);
    }

    // Checks the arrays and packs them for the C call.
    internal static RmMeasured[] Pack(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation, int count)
    {
        if (values.Length != count)
        {
            throw SpecialException.Invalid("values", $"needs {count} entries");
        }

        if (stdDevs.Length != count)
        {
            throw SpecialException.Invalid("std_dev", $"needs {count} entries, one for each value");
        }

        if (!correlation.IsEmpty && correlation.Length != count * count)
        {
            throw SpecialException.Invalid("correlation", $"needs {count * count} entries, a {count} by {count} matrix in row order");
        }

        RmMeasured[] packed = new RmMeasured[count];
        for (int i = 0; i < count; i++)
        {
            double sd = stdDevs[i];
            if (!(sd >= 0.0) || double.IsInfinity(sd))
            {
                throw SpecialException.BadStdDev(sd);
            }

            packed[i] = new RmMeasured { Value = values[i], StdDev = sd };
        }

        return packed;
    }

    // Builds the result from the C output and reads the note.
    internal static MeasuredResult Finish(int code, in ErrorDetail detail, in RmMeasuredOut output, double[] gradient, string[] names)
    {
        if (code != 0)
        {
            throw SpecialException.FromCode(code, in detail);
        }

        List<string> warnings = [];
        string? reason = null;
        if (output.Note != 0)
        {
            string text = Marshal.PtrToStringUTF8(Native.NoteText(output.Note)) ?? string.Empty;
            int position = (output.Note >> 8) - 1;
            if (position >= 0 && position < names.Length)
            {
                text += ": " + names[position];
            }

            if ((output.Note & 255) == 2)
            {
                reason = text;
            }
            else
            {
                warnings.Add(text);
            }
        }

        return new MeasuredResult(output.Value, output.StdDev, gradient, warnings, reason);
    }

    // The count inputs of the plain function are counts: their standard deviation must be zero.
    internal static void RequireExact(string name, Measured m)
    {
        if (m.StdDev != 0.0)
        {
            throw SpecialException.Invalid("std_dev", name + " is a count: its std_dev must be 0");
        }
    }
}
