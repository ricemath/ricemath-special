using System.Runtime.InteropServices;

namespace RiceMath.Special;

/// <summary>The real special functions of the C library. Each method has a double form and a float form.</summary>
public static partial class SpecialFunctions
{
    /// <summary>Gives the version of the loaded C library.</summary>
    /// <returns>The version text.</returns>
    public static string Version()
    {
        return Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;
    }

    /// <summary>Decodes an encoded C error code.</summary>
    /// <param name="code">The code that the C library gave.</param>
    /// <returns>The error kind; <see cref="SpecialErrorKind.Ok"/> for success.</returns>
    public static SpecialErrorKind ErrorKind(int code)
    {
        if (code == 0)
        {
            return SpecialErrorKind.Ok;
        }

        int raw = Native.ErrorKind(code);
        return raw is >= 1 and <= 8 ? (SpecialErrorKind)raw : SpecialErrorKind.UnknownError;
    }

    /// <summary>Gives the C name of the kind of an encoded C error code, such as invalid_input.</summary>
    /// <param name="code">The code that the C library gave.</param>
    /// <returns>The C name.</returns>
    public static string ErrorKindName(int code)
    {
        return Marshal.PtrToStringUTF8(Native.ErrorKindName(code)) ?? string.Empty;
    }

    /// <summary>Gives the properties of the Dirichlet character with the Conrey label q, n.</summary>
    /// <param name="q">The modulus.</param>
    /// <param name="n">The Conrey number.</param>
    /// <returns>Whether the character is principal and even, its order and its conductor.</returns>
    /// <exception cref="SpecialException">The label is not valid.</exception>
    public static unsafe (bool IsPrincipal, bool IsEven, uint Order, uint Conductor) DirichletCharacterInfo(uint q, uint n)
    {
        ErrorDetail detail = default;
        uint* props = stackalloc uint[4];
        int code = Native.DirichletCharacterInfo(q, n, props, ref detail);
        return code == 0 ? (props[0] == 1, props[1] == 1, props[2], props[3]) : throw SpecialException.FromCode(code, in detail);
    }
}
