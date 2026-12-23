using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Special;

internal static class Loader
{
    internal const string VariableName = "RICEMATH_SPECIAL_LIB";
    private const string LibraryName = "ricemath_special_capi";
    private static readonly object Gate = new();
    private static bool installed;

    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return LibraryName + ".dll";
        }

        return OperatingSystem.IsMacOS() ? "lib" + LibraryName + ".dylib" : "lib" + LibraryName + ".so";
    }

    internal static string MissingMessage()
    {
        return $"Cannot load the C library {FileName()}. Set the environment variable {VariableName} "
            + $"to the full path of {FileName()}, or put it in the library search path.";
    }

    internal static void Install()
    {
        lock (Gate)
        {
            if (installed)
            {
                return;
            }

            NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
            installed = true;
        }
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != LibraryName)
        {
            return IntPtr.Zero;
        }

        string? explicitPath = Environment.GetEnvironmentVariable(VariableName);
        if (!string.IsNullOrEmpty(explicitPath))
        {
            if (NativeLibrary.TryLoad(explicitPath, out IntPtr chosen))
            {
                return chosen;
            }

            throw new DllNotFoundException($"{VariableName}={explicitPath} cannot be loaded. " + MissingMessage());
        }

        foreach (string path in PackagePaths(assembly))
        {
            if (File.Exists(path) && NativeLibrary.TryLoad(path, out IntPtr packaged))
            {
                return packaged;
            }
        }

        if (NativeLibrary.TryLoad(FileName(), assembly, searchPath, out IntPtr system))
        {
            return system;
        }

        throw new DllNotFoundException(MissingMessage());
    }

    private static string PortableIdentifier()
    {
        string system = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture switch
        {
            Architecture.Arm64 => "arm64",
            Architecture.X64 => "x64",
            Architecture.X86 => "x86",
            Architecture.Arm => "arm",
            _ => RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant(),
        };
        return system + "-" + arch;
    }

    private static IEnumerable<string> PackagePaths(Assembly assembly)
    {
        string? folder = Path.GetDirectoryName(assembly.Location);
        if (string.IsNullOrEmpty(folder))
        {
            yield break;
        }

        yield return Path.Combine(folder, FileName());
        yield return Path.Combine(folder, "runtimes", PortableIdentifier(), "native", FileName());
    }
}
