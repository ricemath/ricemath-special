using System.Runtime.InteropServices;

namespace RiceMath.Special;

internal static partial class Native
{
    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_function_id", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int FunctionId(string name, out int id);

    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_function_count")]
    internal static partial int FunctionCount();

    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_function_name")]
    internal static unsafe partial int FunctionName(int function, byte* buffer, nuint capacity);

    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_function_arity")]
    internal static partial int FunctionArity(int function);

    [LibraryImport("ricemath_special_capi", EntryPoint = "rm_special_call_batch")]
    internal static unsafe partial int CallBatch(int function, nuint rows, nuint inputCount, double** inputs, nuint outputCount, double** outputs, int* rowStatus);
}

public static partial class SpecialFunctions
{
    /// <summary>The number of functions supported by the bulk catalogue.</summary>
    public static int FunctionCount() => Native.FunctionCount();

    /// <summary>The C name of a bulk function, for an id from 0 through FunctionCount() - 1.</summary>
    /// <exception cref="SpecialException">The id is outside the catalogue.</exception>
    public static unsafe string FunctionName(int function)
    {
        if (function < 0 || function >= FunctionCount())
        {
            throw SpecialException.Invalid("function", "unknown function id");
        }

        for (int capacity = 64; ; capacity = checked(capacity * 2))
        {
            byte[] buffer = new byte[capacity];
            fixed (byte* pointer = buffer)
            {
                if (Native.FunctionName(function, pointer, (nuint)capacity) == 0)
                {
                    return Marshal.PtrToStringUTF8((nint)pointer)!;
                }
            }
        }
    }

    /// <summary>
    /// Calculates a whole column with one call into the C library. Each row uses the plain function of the same name.
    /// A column of length 1 is used for every row. A bad row has NaN in the value and a status that is not 0
    /// (1 invalid input, 2 no value, 3 no convergence).
    /// </summary>
    /// <param name="name">The C name of the function, for example <c>"ln_gamma"</c>.</param>
    /// <param name="columns">One column for each input of the function.</param>
    /// <returns>The value column and the status column.</returns>
    /// <exception cref="SpecialException">The call itself is wrong: unknown name, wrong number of columns, or columns of other lengths.</exception>
    public static unsafe (double[] Value, int[] Status) CallArray(string name, params double[][] columns)
    {
        if (columns.Length is < 1 or > 2)
        {
            throw SpecialException.Invalid("columns", "wrong number of columns");
        }

        int rows = 1;
        foreach (double[] column in columns)
        {
            if (column.Length != 1)
            {
                rows = column.Length;
            }
        }

        foreach (double[] column in columns)
        {
            if (column.Length != 1 && column.Length != rows)
            {
                throw SpecialException.Invalid("columns", "columns of other lengths");
            }
        }

        if (Native.FunctionId(name, out int id) != 0)
        {
            throw SpecialException.Invalid("name", "unknown function " + name);
        }

        if (Native.FunctionArity(id) != columns.Length)
        {
            throw SpecialException.Invalid("columns", "wrong number of columns");
        }

        double[] value = new double[rows];
        int[] status = new int[rows];
        if (rows == 0)
        {
            return (value, status);
        }

        double[][] wide = new double[columns.Length][];
        for (int k = 0; k < columns.Length; k++)
        {
            wide[k] = columns[k].Length == rows ? columns[k] : new double[rows];
            if (columns[k].Length != rows)
            {
                Array.Fill(wide[k], columns[k][0]);
            }
        }

        fixed (double* first = wide[0])
        fixed (double* second = wide[^1])
        fixed (double* output = value)
        fixed (int* codes = status)
        {
            double** inputs = stackalloc double*[2];
            inputs[0] = first;
            inputs[1] = second;
            double** outputs = stackalloc double*[1];
            outputs[0] = output;
            if (Native.CallBatch(id, (nuint)rows, (nuint)columns.Length, inputs, 1, outputs, codes) != 0)
            {
                throw SpecialException.Invalid("columns", "the C library refused the call");
            }
        }

        for (int i = 0; i < rows; i++)
        {
            if (status[i] != 0)
            {
                value[i] = double.NaN;
            }
        }

        return (value, status);
    }
}
