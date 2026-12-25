using System.Diagnostics;
using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Special;

namespace RiceMath.Special.Tests;

/// <summary>Offline coverage, replay, error, loader and thread checks. Run from the repository root.</summary>
internal static class Program
{
    private static readonly string[] SpecialNames = ["error_kind", "error_kind_name", "version"];

    private static int Main(string[] args)
    {
        if (args.Length == 1 && args[0] == "--probe-missing")
        {
            return ProbeMissing();
        }

        try
        {
            Coverage();
            Fixtures(false);
            Fixtures(true);
            Errors();
            StableData(false);
            StableData(true);
            StableInvalid();
