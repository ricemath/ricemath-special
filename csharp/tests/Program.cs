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
            DataTable("tests/data/lambert_w/lambert_w.tsv", true, false);
            DataTable("tests/data/lambert_w/lambert_w_f32.tsv", true, true);
            DataTable("tests/data/faddeeva/faddeeva.tsv", false, false);
            DataTable("tests/data/faddeeva/faddeeva_f32.tsv", false, true);
            LambertVoigtErrors();
            TrigEi();
            Distributions();
            ZetaComplexData();
            Errors();
<<<<<<< HEAD
            RealOrderAndZeros();
=======
            Hypergeometric();
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
            UncertainTests.Run();
            BulkTests.Run();
            StableData(false);
            StableData(true);
            StableInvalid();
            Threads();
            LoaderMessage();
            Console.WriteLine("csharp tests: all passed");
            return 0;
        }
        catch (Exception error)
        {
            Console.Error.WriteLine("csharp tests: FAILED: " + error);
            return 1;
        }
    }

    private static void Require(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }


    private static bool Close(double got, double want, double tol)
    {
        return Math.Abs(got - want) <= tol * Math.Max(Math.Abs(want), double.Epsilon);
    }

    private static double Parse(string text)
    {
        return double.Parse(text, CultureInfo.InvariantCulture);
    }

    private static void Hypergeometric()
    {
        int checkedRows = 0;
        foreach (string line in File.ReadLines("tests/data/hyp2f1/hyp2f1_core.tsv"))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal) || line.Length == 0)
            {
                continue;
            }

            string[] c = line.Split('\t');
            try
            {
                double got = c[0] == "hyp2f1"
                    ? SpecialFunctions.Hyp2f1(Parse(c[1]), Parse(c[2]), Parse(c[3]), Parse(c[4]))
                    : SpecialFunctions.Hyp2f1Regularized(Parse(c[1]), Parse(c[2]), Parse(c[3]), Parse(c[4]));
                Require(Close(got, Parse(c[5]), 1e-12), line);
                checkedRows++;
            }
            catch (SpecialException error)
            {
                Require(error.Kind == SpecialErrorKind.NoValue, "kind " + line);
            }
        }

        foreach (string line in File.ReadLines("tests/data/polylog/polylog.tsv"))
        {
            string[] c = line.Split('\t');
            if (line.StartsWith('#') || c.Length < 6 || c[3] != "-" || c[0] == "function")
            {
                continue;
            }

            try
            {
                double got = c[0] switch
                {
                    "polylog" => SpecialFunctions.Polylog(Parse(c[1]), Parse(c[2])),
                    "fermi_dirac" => SpecialFunctions.FermiDirac(Parse(c[1]), Parse(c[2])),
                    "bose_einstein" => SpecialFunctions.BoseEinstein(Parse(c[1]), Parse(c[2])),
                    _ => double.NaN,
                };
                if (!double.IsNaN(got))
                {
                    Require(Close(got, Parse(c[4]), Parse(c[5])), line);
                    checkedRows++;
                }
            }
            catch (SpecialException error)
            {
                Require(error.Kind == SpecialErrorKind.NoValue, "kind " + line);
            }
        }

        foreach (string line in File.ReadLines("tests/data/hyp1f1/hyp1f1.tsv"))
        {
            string[] kv = line.Split('\t', 2);
            if (line.StartsWith('#') || kv[0] != "hyp1f1")
            {
                continue;
            }

            foreach (string point in kv[1].Split(';'))
            {
                string[] v = point.Split(',');
                if (v.Length > 4 && v[4] != "0")
                {
                    continue;
                }

                try
                {
                    Require(Close(SpecialFunctions.Hyp1f1(Parse(v[0]), Parse(v[1]), Parse(v[2])), Parse(v[3]), 1e-12), point);
                    checkedRows++;
                }
                catch (SpecialException error)
                {
                    Require(error.Kind == SpecialErrorKind.NoValue, "kind " + point);
                }
            }
        }

        Require(checkedRows > 2000, "hypergeometric replay too small");
        SpecialException invalid = Catch(() => SpecialFunctions.Hyp1f1(double.NaN, 1.0, 1.0));
        Require(invalid.Kind == SpecialErrorKind.InvalidInput, "invalid input kind");
        SpecialException notSupported = Catch(() => SpecialFunctions.Polylog(-1.5, -5.0));
        Require(notSupported.Kind == SpecialErrorKind.NoValue, "not supported kind");
        double[] pair = SpecialFunctions.LnHyp1f1(1.0, 2.0, 3.0);
        Require(pair.Length == 2 && pair[1] == 1.0 && Close(pair[0], Math.Log(Math.Abs(SpecialFunctions.Hyp1f1(1.0, 2.0, 3.0))), 1e-13), "pair");
        Console.WriteLine($"hypergeometric: {checkedRows} rows");
    }

    private static SpecialException Catch(Action action)
    {
        try
        {
            action();
        }
        catch (SpecialException error)
        {
            return error;
        }

        throw new InvalidOperationException("no exception");
    }

    private static string Pascal(string text)
    {
        return string.Concat(text.Split('_').Select(part => part.Length == 0 ? part : char.ToUpperInvariant(part[0]) + part[1..]));
    }

    private static double Number(string value)
    {
        return value switch
        {
            "nan" => double.NaN,
            "inf" => double.PositiveInfinity,
            "-inf" => double.NegativeInfinity,
            _ => double.Parse(value, CultureInfo.InvariantCulture),
        };
    }

    private static MethodInfo Method(string name, Type[] types)
    {
        MethodInfo? method = typeof(SpecialFunctions).GetMethod(Pascal(name), types);
        Require(method is not null, "no method for " + name);
        return method!;
    }

    private static void Coverage()
    {
        string header = File.ReadAllText("capi/include/ricemath_special.h");
        string page = File.ReadAllText("csharp/README.md");
        int count = 0;
        foreach (Match match in Regex.Matches(header, @"(?:int32_t|const char \*)\s*rm_special_(\w+)\(([^;]*)\);"))
        {
            string name = match.Groups[1].Value;
            // The C bulk entry points are for C and Python only; C# has no binding for them.
            if (name.StartsWith("function_", StringComparison.Ordinal) || name == "call_batch")
            {
                continue;
            }

            bool single = name.EndsWith("_f32", StringComparison.Ordinal);
            string baseName = single ? name[..^4] : name;
            var types = new List<Type>();
            if (baseName is "logsumexp" or "logsumexp_weighted")
            {
                continue;
            }

            if (baseName is "error_kind" or "error_kind_name")
            {
                types.Add(typeof(int));
            }
            else if (baseName != "version")
            {
                foreach (string param in match.Groups[2].Value.Split(','))
                {
                    if (param.Contains('*'))
                    {
                        continue;
                    }

                    string kind = param.Trim();
                    types.Add(kind.StartsWith("uint32_t", StringComparison.Ordinal) ? typeof(uint)
                        : baseName == "gram_point" ? typeof(int)
                        : single ? typeof(float) : typeof(double));
                }
            }

<<<<<<< HEAD
            if (baseName is "bessel_jy_nu" or "bessel_ik_nu" or "bessel_j_zeros")
            {
                // Written by hand: a pair or a buffer result. Only the name and the page are checked here.
                Require(typeof(SpecialFunctions).GetMethod(Pascal(baseName)) is not null, "no method for " + name);
                Require(page.Contains("### " + Pascal(baseName), StringComparison.Ordinal), "README lacks " + baseName);
                count++;
                continue;
            }

            // Two uint inputs cannot tell the float form from the double form, so the float form ends in F32.
            string callName = single && types.All(t => t == typeof(uint)) ? baseName + "_f32" : baseName;
=======
            string callName = single && (baseName.StartsWith("bessel_", StringComparison.Ordinal) && baseName.EndsWith("_zero", StringComparison.Ordinal) || baseName is "gram_point" or "zeta_zero" or "stieltjes_gamma" or "dirichlet_character_value") ? baseName + "_f32" : baseName;
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
            MethodInfo method = Method(callName, types.ToArray());
            bool pair = match.Groups[2].Value.Contains("out_a", StringComparison.Ordinal);
            Type expected = pair ? (single ? typeof((float, float)) : typeof((double, double)))
                : baseName == "dirichlet_character_info" ? typeof((bool, bool, uint, uint))
                : baseName == "error_kind" ? typeof(SpecialErrorKind)
                : baseName is "error_kind_name" or "version" ? typeof(string)
                : baseName == "ln_hyp1f1" ? (single ? typeof(float[]) : typeof(double[]))
                : baseName is "faddeeva_w" or "zeta_complex" or "hurwitz_zeta_complex" or "dirichlet_l" or "dirichlet_character_value" or "erf_complex" or "erfc_complex" or "erfi_complex"
                    ? (single ? typeof((float, float)) : typeof((double, double)))
                : single ? typeof(float) : typeof(double);
            Require(method.ReturnType == expected, "return type of " + name);
            Require(page.Contains("### " + Pascal(baseName), StringComparison.Ordinal), "README lacks " + baseName);
            count++;
        }

        Require(count >= 99, "header parser found too few functions: " + count);
        Require(page.Contains("No C functions are excluded", StringComparison.Ordinal), "README exception list");
        Require(SpecialNames.Length == 3, "special names");
        Console.WriteLine($"coverage: {count} C functions");
    }

    private static object Invoke(string name, bool single, List<string> values)
    {
        var types = new Type[values.Count];
        var args = new object[values.Count];
        for (int i = 0; i < values.Count; i++)
        {
            if (i == 0 && name is "expint_en" or "polygamma")
            {
                types[i] = typeof(uint);
                args[i] = uint.Parse(values[i], CultureInfo.InvariantCulture);
            }
            else if (single)
            {
                types[i] = typeof(float);
                args[i] = (float)Number(values[i]);
            }
            else
            {
                types[i] = typeof(double);
                args[i] = Number(values[i]);
            }
        }

        try
        {
            return Method(name, types).Invoke(null, args)!;
        }
        catch (TargetInvocationException error) when (error.InnerException is SpecialException inner)
        {
            throw inner;
        }
    }

    private static void Fixtures(bool single)
    {
        string path = "tests/fixtures/values" + (single ? "_f32" : string.Empty) + ".tsv";
        int count = 0;
        var names = new HashSet<string>();
        foreach (string line in File.ReadLines(path))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal) || line.Length == 0)
            {
                continue;
            }

            string[] row = line.Split('\t');
            var arguments = new List<string>();
            for (int i = 1; i <= 3 && row[i] != "-"; i++)
            {
                arguments.Add(row[i]);
            }

            names.Add(row[0]);
            try
            {
                double actual = Convert.ToDouble(Invoke(row[0], single, arguments), CultureInfo.InvariantCulture);
                Require(row[4] == "-", "expected an error: " + line);
                double expected = Number(row[5]);
                double bound = Number(row[8]) * Math.ScaleB(1.0, single ? -23 : -52) * Number(row[7]);
                Require(Math.Abs(actual - expected) <= bound, $"oracle {line} actual={actual:R}");
                if (row[9] != "-")
                {
                    double other = Number(row[9]);
                    Require(Math.Abs(actual - other) <= bound + Math.Abs(other - expected), "scipy " + line);
                }
            }
            catch (SpecialException error)
            {
                Require(row[4] != "-", $"unexpected {error.Message} for {line}");
                bool invalid = row[4].StartsWith("InvalidInput:", StringComparison.Ordinal);
                Require(error.Kind == (invalid ? SpecialErrorKind.InvalidInput : SpecialErrorKind.NoValue), "error kind " + line);
                if (invalid)
                {
                    Require(error.Field == row[4][13..], "field " + line);
                }
            }

            count++;
        }

        Require(names.Count >= 21 && count > 3000, "incomplete replay");
        Console.WriteLine($"replay {(single ? "float" : "double")}: {count} rows");
    }

<<<<<<< HEAD
    private static void RealOrderAndZeros()
    {
        // One-line reason: replays the common reference files of tests/data with the tolerance of the Rust test.
        int checkedRows = 0;
        foreach (string line in File.ReadLines("tests/data/bessel_real/jy.tsv"))
        {
            string[] f = line.Split('\t');
            if (line.StartsWith('#') || f[0] == "function" || f.Length < 5 || f[3] == "-" || f[4] == "-")
=======
    // Replays the Lambert W and Faddeeva/Voigt tables of tests/data with the bound of the Rust tests.
    private static void DataTable(string path, bool lambert, bool single)
    {
        int count = 0;
        double eps = Math.ScaleB(1.0, single ? -23 : -52);
        foreach (string line in File.ReadLines(path))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal) || line.Length == 0)
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
            {
                continue;
            }

<<<<<<< HEAD
            double nu = Number(f[1]);
            double x = Number(f[2]);
            try
            {
                (double j, double y) = SpecialFunctions.BesselJyNu(nu, x);
                Require(Math.Abs(j - Number(f[3])) <= 1e-13 * Math.Abs(Number(f[3])) + 1e-14, "J " + line);
                Require(Math.Abs(y - Number(f[4])) <= 1e-13 * Math.Abs(Number(f[4])) + 1e-14, "Y " + line);
                Require(SpecialFunctions.BesselJNu(nu, x) == j, "single J equals pair " + line);
                checkedRows++;
            }
            catch (SpecialException error)
            {
                Require(error.Kind == SpecialErrorKind.NoValue, "only not supported may refuse: " + line);
            }
        }

        Require(checkedRows > 100, "too few real-order rows");
        int zeroRows = 0;
        foreach (string line in File.ReadLines("tests/data/bessel_zeros/zeros.tsv"))
        {
            string[] f = line.Split('\t');
            if (line.StartsWith('#') || f[0] != "bessel_j_zero")
            {
                continue;
            }

            double want = Number(f[3]);
            double got = SpecialFunctions.BesselJZero(uint.Parse(f[1], CultureInfo.InvariantCulture), uint.Parse(f[2], CultureInfo.InvariantCulture));
            Require(Math.Abs(got - want) <= 8.9e-16 * want, "zero " + line);
            zeroRows++;
        }

        Require(zeroRows > 50, "too few zero rows");
        Require(Math.Abs(SpecialFunctions.BesselJZeros(0, 3)[0] - 2.404825557695773) < 1e-14, "zeros buffer");
        Require(Math.Abs(SpecialFunctions.BesselIkNu(0.5, 1.0).K - 0.4610685044478946) < 1e-13, "ik pair");
        try
        {
            SpecialFunctions.BesselJZero(101, 1);
=======
            string[] row = line.Split('\t');
            if (row[0].EndsWith("_u", StringComparison.Ordinal))
            {
                continue;
            }

            int argc = lambert ? 1 : row[0].StartsWith("voigt", StringComparison.Ordinal) ? 3 : 2;
            string error = lambert ? row[2] : row[4];
            var arguments = new List<string>(row[1..(1 + argc)]);
            try
            {
                object value = Invoke(row[0], single, arguments);
                Require(error == "-", "expected an error: " + line);
                double scale = Number(lambert ? row[5] : row[7]);
                double k = Number(lambert ? row[6] : row[8]);
                double miss;
                if (value is ValueTuple<double, double> pair)
                {
                    miss = Math.Sqrt(Math.Pow(pair.Item1 - Number(row[5]), 2) + Math.Pow(pair.Item2 - Number(row[6]), 2));
                }
                else if (value is ValueTuple<float, float> pair32)
                {
                    miss = Math.Sqrt(Math.Pow(pair32.Item1 - Number(row[5]), 2) + Math.Pow(pair32.Item2 - Number(row[6]), 2));
                }
                else
                {
                    miss = Math.Abs(Convert.ToDouble(value, CultureInfo.InvariantCulture) - Number(lambert ? row[3] : row[5]));
                }

                Require(miss <= k * eps * scale, "table " + line);
                count++;
            }
            catch (SpecialException failure)
            {
                Require(error != "-", $"unexpected {failure.Message} for {line}");
                Require(failure.Kind == (error.StartsWith("InvalidInput", StringComparison.Ordinal)
                    ? SpecialErrorKind.InvalidInput : SpecialErrorKind.NoValue), "error kind " + line);
            }
        }

        Require(count > 50, "incomplete table " + path);
        Console.WriteLine($"table {path}: {count} rows");
    }

    private static void LambertVoigtErrors()
    {
        try
        {
            SpecialFunctions.LambertW0(-1.0);
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
            throw new InvalidOperationException("no exception");
        }
        catch (SpecialException error)
        {
<<<<<<< HEAD
            Require(error.Kind == SpecialErrorKind.InvalidInput, "invalid zero order");
        }
=======
            Require(error.Kind == SpecialErrorKind.InvalidInput && error.Field == "x", "W0 below -1/e");
        }

        try
        {
            SpecialFunctions.VoigtProfile(0.0, -1.0, 1.0);
            throw new InvalidOperationException("no exception");
        }
        catch (SpecialException error)
        {
            Require(error.Field == "sigma", "negative sigma");
        }

        var (re, im) = SpecialFunctions.FaddeevaW(0.0, 0.0);
        Require(re == 1.0 && im == 0.0, "w(0) = 1");
        Console.WriteLine("lambert and voigt: errors and values");
    }

    // Replays tests/data/distributions/distributions.tsv with the tolerance of each row; an error row must throw.
    private static void Distributions()
    {
        int count = 0;
        int errors = 0;
        foreach (string line in File.ReadLines("tests/data/distributions/distributions.tsv"))
        {
            if (line.StartsWith('#') || line.StartsWith("function") || line.Length == 0)
            {
                continue;
            }

            string[] row = line.Split('\t');
            double a = Number(row[1]);
            double b = Number(row[2]);
            double c = row[3] == "-" ? 0.5 : Number(row[3]);
            bool three = row[0].StartsWith("gamma_dist") || row[0].StartsWith("f_quantile") || row[0].StartsWith("binomial") || row[0].StartsWith("neg_binomial");
            MethodInfo method = typeof(SpecialFunctions).GetMethod(Pascal(row[0]), three ? [typeof(double), typeof(double), typeof(double)] : [typeof(double), typeof(double)])!;
            object[] args = three ? [a, b, c] : [a, b];
            if (row[7] != "-")
            {
                try
                {
                    method.Invoke(null, args);
                    throw new InvalidOperationException("no error " + line);
                }
                catch (TargetInvocationException error) when (error.InnerException is SpecialException)
                {
                    errors++;
                }

                continue;
            }

            double got = (double)method.Invoke(null, args)!;
            double want = double.Parse(row[4], CultureInfo.InvariantCulture);
            double tol = double.Parse(row[6], CultureInfo.InvariantCulture);
            double err = want == 0.0 ? Math.Abs(got) : Math.Abs((got - want) / want);
            Require(err <= tol, "distributions " + line + " got " + got);
            count++;
        }

        Require(count >= 1000 && errors >= 1, "incomplete distributions replay");
        Console.WriteLine($"distributions: {count} rows, {errors} errors");
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
    }

    private static void TrigEi()
    {
        int count = 0;
        foreach (string line in File.ReadLines("tests/data/fresnel_trig/fresnel_trig.tsv"))
        {
            if (line.StartsWith('#') || line.Length == 0)
            {
                continue;
            }

            string[] row = line.Split('\t');
            object got = typeof(SpecialFunctions).GetMethod(Pascal(row[0]), [typeof(double)])!
                .Invoke(null, [Number(row[1])])!;
            double[] actual = got is ValueTuple<double, double> pair ? [pair.Item1, pair.Item2] : [(double)got];
            string[] wants = row[2].Split(',');
            Require(actual.Length == wants.Length, "pair length " + line);
            for (int i = 0; i < wants.Length; i++)
            {
                double want = double.Parse(wants[i], CultureInfo.InvariantCulture);
                double floor = Math.Abs(want) < 2.3e-308 ? 1e-300 : 0.0;
                double slack = row[3] == "z" ? 2e-16 : 0.0;
                Require(Math.Abs(actual[i] - want) <= (1e-15 * Math.Abs(want)) + slack + floor, "fresnel_trig " + line);
            }

            count++;
        }

        Require(count >= 3000, "incomplete fresnel_trig replay");
        int eiCount = 0;
        foreach (string line in File.ReadLines("tests/data/ei/ei.tsv"))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal) || line.Length == 0)
            {
                continue;
            }

            string[] row = line.Split('\t');
            MethodInfo method = typeof(SpecialFunctions).GetMethod(Pascal(row[0]), [typeof(double)])!;
            try
            {
                double actual = (double)method.Invoke(null, [Number(row[1])])!;
                if (row[2] == "-")
                {
                    Require(Math.Abs(actual - Number(row[3])) / Number(row[5]) <= Number(row[6]) * Math.ScaleB(1.0, -52), "ei " + line);
                }
                else
                {
                    Require(row[2] == "-inf" && double.IsNegativeInfinity(actual), "ei expected an error " + line);
                }
            }
            catch (TargetInvocationException error) when (error.InnerException is SpecialException inner)
            {
                Require(inner.Kind == (row[2] == "NoValue" ? SpecialErrorKind.NoValue : SpecialErrorKind.InvalidInput), "ei kind " + line);
            }

            eiCount++;
        }

        Require(eiCount >= 1000, "incomplete ei replay");
        (double s, double c) = SpecialFunctions.Fresnel(1.0);
        Require(Math.Abs(s - 0.4382591473903548) < 1e-15 && Math.Abs(c - 0.7798934003768228) < 1e-15, "fresnel pair");
        bool threw = false;
        try
        {
            SpecialFunctions.FresnelC(double.NaN);
        }
        catch (SpecialException error)
        {
            threw = error.Kind == SpecialErrorKind.InvalidInput;
        }

        Require(threw, "fresnel NaN");
        Console.WriteLine($"fresnel, trig and Ei: {count} + {eiCount} rows");
    }

    private static void ZetaComplexData()
    {
        int count = 0;
        foreach (string file in new[] { "zeta_complex.tsv", "dirichlet_characters.tsv" })
        {
            foreach (string line in File.ReadLines("tests/data/zeta_complex/" + file))
            {
                if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal) || line.Length == 0)
                {
                    continue;
                }

                string[] r = line.Split('\t');
                double a = Number(r[1]);
                double b = Number(r[2]);
                double c = Number(r[3]);
                double d = Number(r[4]);
                double re = Number(r[5]);
                double im = Number(r[6]);
                double scale = Math.Max(1.0, Math.Sqrt((re * re) + (im * im)));
                (double Re, double Im) got = (0.0, 0.0);
                switch (r[0])
                {
                    case "zeta_complex":
                        got = SpecialFunctions.ZetaComplex(a, b);
                        Require(Math.Abs(got.Re - re) + Math.Abs(got.Im - im) < 2e-9 * scale, "zeta_complex " + line);
                        break;
                    case "hurwitz_zeta_complex":
                        got = SpecialFunctions.HurwitzZetaComplex(a, b, c);
                        Require(Math.Abs(got.Re - re) + Math.Abs(got.Im - im) < 2e-10 * scale, "hurwitz " + line);
                        break;
                    case "riemann_siegel_theta":
                        Require(Math.Abs(SpecialFunctions.RiemannSiegelTheta(a) - re) < 1e-10 * Math.Max(1.0, Math.Abs(re)), "theta " + line);
                        break;
                    case "hardy_z":
                        Require(Math.Abs(SpecialFunctions.HardyZ(a) - re) < (a < 1e4 ? 1e-9 : 5e-8), "hardy_z " + line);
                        break;
                    case "gram_point":
                        Require(Math.Abs(SpecialFunctions.GramPoint((int)a) - re) < 1e-8, "gram_point " + line);
                        break;
                    case "zeta_zero":
                        Require(Math.Abs(SpecialFunctions.ZetaZero((uint)a) - re) < 1e-7, "zeta_zero " + line);
                        break;
                    case "stieltjes_gamma":
                        Require(Math.Abs(SpecialFunctions.StieltjesGamma((uint)a) - re) <= 1e-15 * Math.Max(1.0, Math.Abs(re)), "stieltjes " + line);
                        break;
                    case "dirichlet_l":
                        got = SpecialFunctions.DirichletL(c, d, (uint)a, (uint)b);
                        Require(Math.Abs(got.Re - re) + Math.Abs(got.Im - im) < 2e-9 * scale, "dirichlet_l " + line);
                        break;
                    case "dirichlet_value":
                        got = SpecialFunctions.DirichletCharacterValue((uint)a, (uint)b, (uint)c);
                        Require(Math.Abs(got.Re - re) + Math.Abs(got.Im - im) < 1e-14, "dirichlet_value " + line);
                        break;
                    case "dirichlet_props":
                        var info = SpecialFunctions.DirichletCharacterInfo((uint)a, (uint)b);
                        Require(info.IsEven == (re > 0.5) && info.IsPrincipal == (im > 0.5) && info.Order == (uint)c && info.Conductor == (uint)d, "dirichlet_props " + line);
                        break;
                    default:
                        throw new InvalidOperationException("unknown row " + line);
                }

                count++;
            }
        }

        Require(count >= 700, "incomplete zeta_complex replay");
        bool threw = false;
        try
        {
            SpecialFunctions.ZetaComplex(0.5, 1e9);
        }
        catch (SpecialException error)
        {
            threw = error.Kind == SpecialErrorKind.InvalidInput;
        }

        Require(threw, "zeta_complex invalid input");
        Console.WriteLine($"zeta_complex family: {count} rows");
    }

    private static void StableData(bool single)
    {
        string path = "tests/data/stable" + (single ? "_f32" : string.Empty) + ".dat";
        double eps = single ? Math.ScaleB(1.0, -23) : Math.ScaleB(1.0, -52);
        double tiny = single ? Math.ScaleB(1.0, -126) : Math.ScaleB(1.0, -1022);
        int count = 0;
        foreach (string line in File.ReadLines(path).Where(l => !l.StartsWith('#')).Skip(1))
        {
            string[] row = line.Split('\t');
            var args = row[1].Split(',').Select(Number).ToArray();
            double actual;
            try
            {
                if (row[0] == "logsumexp")
                {
                    actual = single ? SpecialFunctions.LogSumExp(args.Select(v => (float)v).ToArray())
                        : SpecialFunctions.LogSumExp(args);
                }
                else
                {
                    actual = Convert.ToDouble(
                        Invoke(row[0], single, args.Select(v => v.ToString("R", CultureInfo.InvariantCulture)).ToList()),
                        CultureInfo.InvariantCulture);
                }
            }
            catch (SpecialException)
            {
                Require(row[2] == "ERR", "unexpected error: " + line);
                count++;
                continue;
            }

            Require(row[2] != "ERR", "expected an error: " + line);
            double want = Number(row[2]);
            if (double.IsNaN(want))
            {
                Require(double.IsNaN(actual), line);
            }
            else if (double.IsInfinity(want) || double.IsInfinity(actual))
            {
                Require(actual == want, line);
            }
            else
            {
                double scale = row[0] is "logsumexp" or "logaddexp" or "logsubexp" ? args.Max(Math.Abs) : 0.0;
                Require(Math.Abs(actual - want) <= (2 * eps * Math.Abs(want)) + (tiny * eps) + (eps * scale), $"stable {line} actual={actual:R}");
            }

            count++;
        }

        Require(count >= (single ? 2000 : 3000), "stable replay too short");
        Console.WriteLine($"stable {(single ? "float" : "double")}: {count} rows");
    }

    private static void StableInvalid()
    {
        try
        {
            _ = SpecialFunctions.Logit(2.0);
        }
        catch (SpecialException error)
        {
            Require(error.Kind == SpecialErrorKind.InvalidInput && error.Field == "p", "logit(2) error");
            Require(Math.Abs(SpecialFunctions.LogSumExp(new[] { 0.0, 0.0 }) - Math.Log(2)) < 1e-15, "logsumexp");
            (double value, double sign) = SpecialFunctions.LogSumExpWeighted(new[] { 0.0, 0.0 }, new[] { 1.0, -3.0 });
            Require(Math.Abs(value - Math.Log(2)) < 1e-15 && sign == -1.0, "weighted");
            return;
        }

        throw new InvalidOperationException("logit(2) did not throw");
    }

    private static void Errors()
    {
        try
        {
            SpecialFunctions.Beta(2.0, -1.0);
            throw new InvalidOperationException("no exception");
        }
        catch (SpecialException error)
        {
            Require(error.Kind == SpecialErrorKind.InvalidInput && error.ArgumentPosition == 1, "position and kind");
            Require(error.Field == "b" && error.Reason.Length > 0, "strings");
            Require(error.Set == 0 && error.Expected == 0 && error.Found == 0 && error.Index == 0
                && error.ExpectedValue == 0 && error.FoundValue == 0, "numeric fields");
            Require(error.Message.Contains("InvalidInput", StringComparison.Ordinal) && error.Message.Contains("field=b", StringComparison.Ordinal), "message");
            Require(SpecialFunctions.ErrorKind(error.Code) == error.Kind, "decode kind");
            Require(SpecialFunctions.ErrorKindName(error.Code) == "invalid_input", "kind name");
        }

        Require(SpecialFunctions.Gamma(5.0) == 24.0, "process survives");
        Require(SpecialFunctions.ErrorKind(0) == SpecialErrorKind.Ok, "success kind");
        Require(SpecialFunctions.Version().Length > 0, "version");
        Console.WriteLine("errors: kind, position, detail fields and recovery");
    }

    private static void Threads()
    {
        var failures = new List<Exception>();
        var threads = new List<Thread>();
        for (int t = 0; t < 4; t++)
        {
            var thread = new Thread(() =>
            {
                try
                {
                    for (int i = 0; i < 100; i++)
                    {
                        Require(SpecialFunctions.Gamma(5.0) == 24.0 && SpecialFunctions.Gamma(5.0f) == 24.0f, "thread result");
                        try
                        {
                            SpecialFunctions.Beta(1.0, -1.0);
                            throw new InvalidOperationException("thread error missing");
                        }
                        catch (SpecialException error)
                        {
                            Require(error.Field == "b", "thread detail");
                        }
                    }
                }
                catch (Exception error)
                {
                    lock (failures)
                    {
                        failures.Add(error);
                    }
                }
            });
            threads.Add(thread);
            thread.Start();
        }

        foreach (Thread thread in threads)
        {
            Require(thread.Join(TimeSpan.FromSeconds(30)), "thread timeout");
        }

        Require(failures.Count == 0, "thread failure: " + (failures.Count > 0 ? failures[0] : string.Empty));
        Console.WriteLine("threads: 4 concurrent callers");
    }

    private static int ProbeMissing()
    {
        try
        {
            SpecialFunctions.Gamma(1.0);
            return 2;
        }
        catch (DllNotFoundException error)
        {
            Console.WriteLine(error.Message);
            return 0;
        }
    }

    private static void LoaderMessage()
    {
        string? self = Environment.ProcessPath;
        Require(self is not null, "process path");
        var info = new ProcessStartInfo(self!)
        {
            RedirectStandardOutput = true,
            UseShellExecute = false,
        };
        if (Path.GetFileNameWithoutExtension(self) == "dotnet")
        {
            info.ArgumentList.Add(typeof(Program).Assembly.Location);
        }

        info.ArgumentList.Add("--probe-missing");
        info.Environment["RICEMATH_SPECIAL_LIB"] = "/nonexistent/ricemath-special-missing.so";
        using Process child = Process.Start(info)!;
        string output = child.StandardOutput.ReadToEnd();
        child.WaitForExit();
        Require(child.ExitCode == 0, "probe exit code " + child.ExitCode);
        Require(output.Contains("RICEMATH_SPECIAL_LIB", StringComparison.Ordinal), "message names the variable: " + output);
        Require(output.Contains("ricemath_special_capi", StringComparison.Ordinal), "message names the file: " + output);
        Console.WriteLine("loader: bad explicit path names the variable and the file");
    }
}
