using System.Runtime.InteropServices;

namespace RiceMath.Special;

/// <summary>Two doubles written by a C function: the real and the imaginary part.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct ComplexPair
{
    public double Re;
    public double Im;
}

/// <summary>Two floats written by a C function: the real and the imaginary part.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct ComplexPairF32
{
    public float Re;
    public float Im;
}

internal static partial class Native
{
    static Native()
    {
        Loader.Install();
    }
}
