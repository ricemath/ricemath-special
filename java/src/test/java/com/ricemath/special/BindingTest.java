package com.ricemath.special;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.Set;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.regex.Pattern;

/** Offline coverage, numerical replay, error, documentation and thread checks. */
public final class BindingTest {
    private BindingTest() {}

    private static void require(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    private static String camel(String text) {
        var out = new StringBuilder();
        boolean upper = false;
        for (char ch : text.toCharArray()) {
            if (ch == '_') upper = true;
            else { out.append(upper ? Character.toUpperCase(ch) : ch); upper = false; }
        }
        return out.toString();
    }

    private static Number invoke(String name, boolean single, String[] values) throws Exception {
        var types = new Class<?>[values.length];
        var args = new Object[values.length];
        for (int i = 0; i < values.length; i++) {
            if (i == 0 && (name.equals("expint_en") || name.equals("polygamma"))) {
                types[i] = long.class;
                args[i] = Long.parseLong(values[i]);
            } else if (single) {
                types[i] = float.class;
                args[i] = (float) number(values[i]);
            } else {
                types[i] = double.class;
                args[i] = number(values[i]);
            }
        }
        try {
            return (Number) Special.class.getMethod(camel(name), types).invoke(null, args);
        } catch (InvocationTargetException error) {
            if (error.getCause() instanceof SpecialException nativeError) throw nativeError;
            throw error;
        }
    }

    private static double number(String value) {
        return switch (value) {
            case "nan" -> Double.NaN;
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(value);
        };
    }

    private static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_special.h"));
        String page = Files.readString(Path.of("java/README.md"));
        var functions = Pattern.compile("(?:int32_t|const char \\*)\\s*(rm_special_\\w+)\\(([^;]*)\\);").matcher(header);
        int count = 0;
        while (functions.find()) {
            String name = functions.group(1).substring("rm_special_".length());
            // The C bulk entry points are for C and Python only; Java has no binding for them.
            if (name.startsWith("function_") || name.startsWith("call_batch")
                    || name.startsWith("summary_") || name.startsWith("bulk_stats_")) continue;
            boolean single = name.endsWith("_f32");
            String base = single ? name.substring(0, name.length() - 4) : name;
            String declaration = functions.group(2);
            if (base.startsWith("logsumexp")) {
                Class<?> e = single ? float.class : double.class;
                Method m = base.equals("logsumexp") ? Special.class.getMethod("logsumexp", e.arrayType())
                        : Special.class.getMethod("logsumexpWeighted", e.arrayType(), e.arrayType());
                require(m.getReturnType() == (base.equals("logsumexp") ? e : e.arrayType()), "return type " + name);
                require(page.contains("### " + camel(base)), "missing documentation " + base);
                count++;
                continue;
            }
            var parameters = new ArrayList<Class<?>>();
            if (base.equals("error_kind") || base.equals("error_kind_name")) parameters.add(int.class);
            else if (!base.equals("version")) {
                for (String param : declaration.split(",")) {
                    if (param.contains("*") || param.strip().startsWith("uint64_t")) continue;
                    parameters.add(param.strip().startsWith("uint32_t") ? long.class
                            : param.strip().startsWith("int32_t") ? int.class
                            : single ? float.class : double.class);
                }
                if (declaration.contains("uint64_t len") && !declaration.contains(" x,")) {
                    parameters.add((single ? float.class : double.class).arrayType());
                } else if (declaration.contains("uint64_t len")) parameters.add(int.class);
            }
            boolean array = declaration.contains("uint64_t len")
                    || base.equals("airy") || base.equals("airy_scaled") || base.equals("ln_hyp1f1")
                    || base.equals("faddeeva_w") || base.endsWith("_complex")
                    || base.equals("dirichlet_l") || base.equals("dirichlet_character_value")
                    || declaration.contains("out_a");
            Class<?> element = single ? float.class : double.class;
            Method method = Special.class.getMethod(camel(base) + (single && java.util.Set.of("gram_point", "zeta_zero", "stieltjes_gamma", "dirichlet_character_value", "bessel_j_zero", "bessel_y_zero", "bessel_j_prime_zero").contains(base) ? "Float" : ""), parameters.toArray(Class<?>[]::new));
            require(method.getReturnType() == (base.equals("dirichlet_character_info") ? long[].class
                    : base.equals("error_kind") ? SpecialException.Kind.class
                    : base.equals("error_kind_name") || base.equals("version") ? String.class
                    : array ? element.arrayType() : element), "return type " + name);
            require(page.contains("### " + camel(base)), "missing documentation " + base);
            count++;
        }
        require(count >= 99, "coverage parser missed declarations: " + count);
        require(page.contains("No C functions are excluded"), "exception list");
        System.out.println("coverage: " + count + " C functions");
    }

    private static void fixtures(boolean single) throws Exception {
        Path path = Path.of("tests/fixtures/values" + (single ? "_f32" : "") + ".tsv");
        int count = 0;
        Set<String> names = new HashSet<>();
        for (String line : Files.readAllLines(path)) {
            if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) continue;
            String[] row = line.split("\\t");
            var arguments = new ArrayList<String>();
            for (int i = 1; i <= 3 && !row[i].equals("-"); i++) arguments.add(row[i]);
            names.add(row[0]);
            try {
                double actual = invoke(row[0], single, arguments.toArray(String[]::new)).doubleValue();
                require(row[4].equals("-"), "expected error " + line);
                double expected = number(row[5]);
                double bound = number(row[8]) * (single ? Math.scalb(1.0, -23) : Math.scalb(1.0, -52)) * number(row[7]);
                require(Math.abs(actual - expected) <= bound, "oracle " + line + " actual=" + actual);
                if (!row[9].equals("-")) {
                    double other = number(row[9]);
                    require(Math.abs(actual - other) <= bound + Math.abs(other - expected), "scipy " + line);
                }
            } catch (SpecialException error) {
                require(!row[4].equals("-"), "unexpected " + error + " for " + line);
                require(error.kind == (row[4].startsWith("InvalidInput:")
                        ? SpecialException.Kind.INVALID_INPUT : SpecialException.Kind.NO_VALUE), "error kind " + line);
                if (row[4].startsWith("InvalidInput:")) require(error.field.equals(row[4].substring(13)), "field " + line);
            }
            count++;
        }
        require(names.size() == 21 && count > 3000, "incomplete replay");
        System.out.println("replay " + (single ? "float" : "double") + ": " + count + " rows");
    }

    private static void stable(boolean single) throws Exception {
        String file = "tests/data/stable" + (single ? "_f32" : "") + ".dat";
        double eps = single ? Math.scalb(1.0, -23) : Math.scalb(1.0, -52);
        double tiny = single ? Math.scalb(1.0, -126) : Math.scalb(1.0, -1022);
        int count = 0;
        for (String line : Files.readAllLines(Path.of(file))) {
            if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) continue;
            String[] row = line.split("\t");
            String[] text = row[1].split(",");
            double[] args = new double[text.length];
            for (int i = 0; i < args.length; i++) args[i] = number(text[i]);
            double actual;
            try {
                if (row[0].equals("logsumexp")) {
                    if (single) {
                        float[] f = new float[args.length];
                        for (int i = 0; i < f.length; i++) f[i] = (float) args[i];
                        actual = Special.logsumexp(f);
                    } else actual = Special.logsumexp(args);
                } else actual = invoke(row[0], single, text).doubleValue();
            } catch (SpecialException error) {
                require(row[2].equals("ERR"), "unexpected error " + line);
                count++;
                continue;
            }
            require(!row[2].equals("ERR"), "expected error " + line);
            double want = number(row[2]);
            if (Double.isNaN(want)) require(Double.isNaN(actual), line);
            else if (Double.isInfinite(want) || Double.isInfinite(actual)) require(actual == want, line);
            else {
                double scale = 0.0;
                if (row[0].equals("logsumexp") || row[0].equals("logaddexp") || row[0].equals("logsubexp")) {
                    for (double a : args) scale = Math.max(scale, Math.abs(a));
                }
                require(Math.abs(actual - want) <= 2 * eps * Math.abs(want) + tiny * eps + eps * scale,
                        "stable " + line + " actual=" + actual);
            }
            count++;
        }
        require(count >= (single ? 2000 : 3000), "stable replay too short");
        try { Special.logit(2.0); throw new AssertionError("no exception"); }
        catch (SpecialException error) { require(error.field.equals("p"), "logit field"); }
        double[] weighted = Special.logsumexpWeighted(new double[] {0.0, 0.0}, new double[] {1.0, -3.0});
        require(Math.abs(weighted[0] - Math.log(2.0)) < 1e-15 && weighted[1] == -1.0, "weighted");
        require(Special.logsumexp(new double[0]) == Double.NEGATIVE_INFINITY, "empty");
        System.out.println("stable " + (single ? "float" : "double") + ": " + count + " rows");
    }

    private static void reference(Path path) throws Exception {
        int count = 0;
        for (String line : Files.readAllLines(path)) {
            String[] row = line.split("\\t");
            boolean single = row[1].equals("f32");
            try {
                Number result = invoke(row[0], single, row[2].split(","));
                require(Integer.parseInt(row[3]) == 0, "expected C error: " + line);
                long actual = single ? Integer.toUnsignedLong(Float.floatToRawIntBits(result.floatValue()))
                        : Double.doubleToRawLongBits(result.doubleValue());
                require(actual == Long.parseUnsignedLong(row[4], 16), "C bits: " + line);
            } catch (SpecialException error) {
                require(error.code == Integer.parseInt(row[3]), "C code: " + line);
                require(error.field.equals(row[5]) && error.reason.equals(row[6]), "C detail: " + line);
            }
            count++;
        }
        require(count >= 192, "incomplete C reference");
        System.out.println("C reference: " + count + " calls");
    }

    // Replays the Lambert W and Faddeeva/Voigt tables of tests/data with the bound of the Rust tests.
    private static void dataTables(String file, boolean lambert, boolean single) throws Exception {
        int count = 0;
        double eps = single ? Math.scalb(1.0, -23) : Math.scalb(1.0, -52);
        for (String line : Files.readAllLines(Path.of(file))) {
            if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) continue;
            String[] row = line.split("\\t");
            if (row[0].endsWith("_u")) continue;
            int first = lambert ? 1 : 1, argc = lambert ? 1 : row[0].startsWith("voigt") ? 3 : 2;
            String error = lambert ? row[2] : row[4];
            String[] arguments = java.util.Arrays.copyOfRange(row, first, first + argc);
            double scale = error.equals("-") ? number(lambert ? row[5] : row[7]) : 1.0;
            double k = error.equals("-") ? number(lambert ? row[6] : row[8]) : 1.0;
            try {
                Object value = invoke2(row[0], single, arguments);
                require(error.equals("-"), "expected error " + line);
                double[] actual = value instanceof double[] pair ? pair
                        : value instanceof float[] pair32 ? new double[] {pair32[0], pair32[1]}
                        : new double[] {((Number) value).doubleValue()};
                double[] want = lambert ? new double[] {number(row[3])}
                        : actual.length == 2 ? new double[] {number(row[5]), number(row[6])} : new double[] {number(row[5])};
                double miss = actual.length == 2 ? Math.hypot(actual[0] - want[0], actual[1] - want[1]) : Math.abs(actual[0] - want[0]);
                require(miss <= k * eps * scale, "table " + line + " actual=" + actual[0]);
                count++;
            } catch (SpecialException failure) {
                require(!error.equals("-"), "unexpected " + failure + " for " + line);
                require(failure.kind == (error.startsWith("InvalidInput") ? SpecialException.Kind.INVALID_INPUT
                        : SpecialException.Kind.NO_VALUE), "error kind " + line);
            }
        }
        require(count > 50, "incomplete table " + file);
        System.out.println("table " + file + ": " + count + " rows");
    }

    private static Object invoke2(String name, boolean single, String[] values) throws Exception {
        var types = new Class<?>[values.length];
        var args = new Object[values.length];
        for (int i = 0; i < values.length; i++) {
            types[i] = single ? float.class : double.class;
            args[i] = single ? (Object) (float) number(values[i]) : (Object) number(values[i]);
        }
        try {
            return Special.class.getMethod(camel(name), types).invoke(null, args);
        } catch (InvocationTargetException error) {
            if (error.getCause() instanceof SpecialException nativeError) throw nativeError;
            throw error;
        }
    }

    private static void lambertVoigtErrors() {
        try { Special.lambertW0(-1.0); throw new AssertionError("no exception"); }
        catch (SpecialException error) { require(error.kind == SpecialException.Kind.INVALID_INPUT && error.field.equals("x"), "W0 below -1/e"); }
        try { Special.voigtProfile(0.0, -1.0, 1.0); throw new AssertionError("no exception"); }
        catch (SpecialException error) { require(error.field.equals("sigma"), "negative sigma"); }
        double[] w = Special.faddeevaW(0.0, 0.0);
        require(w.length == 2 && w[0] == 1.0 && w[1] == 0.0, "w(0) = 1");
        try { Special.faddeevaW(0.0, -30.0); throw new AssertionError("no exception"); }
        catch (SpecialException error) { require(error.kind == SpecialException.Kind.NO_VALUE, "overflow"); }
        System.out.println("lambert and voigt: errors and values");
    }

    private static void trigEi() throws Exception {
        int count = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/fresnel_trig/fresnel_trig.tsv"))) {
            if (line.startsWith("#") || line.isBlank()) continue;
            String[] row = line.split("\\t");
            double x = number(row[1]);
            Method method = Special.class.getMethod(camel(row[0]), double.class);
            Object got = method.invoke(null, x);
            double[] actual = got instanceof double[] pair ? pair : new double[] {(Double) got};
            String[] wants = row[2].split(",");
            require(actual.length == wants.length, "pair length " + line);
            for (int i = 0; i < wants.length; i++) {
                double want = Double.parseDouble(wants[i]);
                double floor = Math.abs(want) < 2.3e-308 ? 1e-300 : 0.0;
                double slack = row[3].equals("z") ? 2e-16 : 0.0;
                require(Math.abs(actual[i] - want) <= 1e-15 * Math.abs(want) + slack + floor, "fresnel_trig " + line);
            }
            count++;
        }
        require(count >= 3000, "incomplete fresnel_trig replay");
        int eiCount = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/ei/ei.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) continue;
            String[] row = line.split("\\t");
            double x = number(row[1]);
            Method method = Special.class.getMethod(camel(row[0]), double.class);
            try {
                double actual = (Double) method.invoke(null, x);
                if (row[2].equals("-")) {
                    require(Math.abs(actual - number(row[3])) / number(row[5]) <= number(row[6]) * Math.scalb(1.0, -52), "ei " + line);
                } else {
                    require(row[2].equals("-inf") && actual == Double.NEGATIVE_INFINITY, "ei expected error " + line);
                }
            } catch (InvocationTargetException error) {
                require(error.getCause() instanceof SpecialException, "ei exception " + line);
                SpecialException e = (SpecialException) error.getCause();
                require(row[2].equals("NoValue") ? e.kind == SpecialException.Kind.NO_VALUE
                        : e.kind == SpecialException.Kind.INVALID_INPUT, "ei kind " + line);
            }
            eiCount++;
        }
        require(eiCount >= 1000, "incomplete ei replay");
        double[] fresnel = Special.fresnel(1.0);
        require(fresnel.length == 2 && Math.abs(fresnel[0] - 0.4382591473903548) < 1e-15
                && Math.abs(fresnel[1] - 0.7798934003768228) < 1e-15, "fresnel pair");
        require(Special.sinCosIntegral(1.0f).length == 2, "float pair");
        try { Special.fresnelC(Double.NaN); throw new AssertionError("no exception"); }
        catch (SpecialException error) { require(error.kind == SpecialException.Kind.INVALID_INPUT, "fresnel NaN"); }
        System.out.println("fresnel, trig and Ei: " + count + " + " + eiCount + " rows");
    }

    private static void bessel() {
        for (double x : new double[] {0.5, 2.5, 30.0}) {
            require(Special.besselJn(0, x) == Special.besselJ0(x), "J0 as order 0");
            double[] fill = Special.besselJFill(x, 4);
            require(fill.length == 4 && Math.abs(fill[1] - Special.besselJ1(x)) < 1e-12
                    && Math.abs(fill[3] - Special.besselJn(3, x)) < 1e-12, "fill");
            require(Special.besselY1(x) == Special.besselYn(1, x), "Y1 as order 1");
            require(Special.besselKne(2, x) > 0.0 && Special.besselIne(2, x) > 0.0, "scaled I and K");
        }
        double[] four = Special.airy(0.75);
        require(four.length == 4 && four[0] == Special.airyAi(0.75) && four[3] == Special.airyBip(0.75), "airy");
        double[] zeros = Special.airyAiZeros(new double[3]);
        require(zeros.length == 3 && zeros[0] < 0.0 && zeros[1] < zeros[0], "airy zeros");
        float[] single = Special.besselIFill(1.5f, 3);
        require(single.length == 3 && Math.abs(single[0] - Special.besselI0(1.5f)) < 1e-6f, "float fill");
        try { Special.besselY0(-1.0); throw new AssertionError("no exception"); }
        catch (SpecialException error) { require(error.field.equals("x"), "Y0 negative x"); }
        try { Special.besselJFill(1.0, 100002); throw new AssertionError("no exception"); }
        catch (SpecialException error) { require(error.kind == SpecialException.Kind.INVALID_INPUT, "long fill"); }
        System.out.println("bessel and airy: identities, fills and errors");
    }

    private static void errors() {
        try { Special.beta(2.0, -1.0); throw new AssertionError("no exception"); }
        catch (SpecialException error) {
            require(error.kind == SpecialException.Kind.INVALID_INPUT && error.argumentPosition == 1, "position/kind");
            require(error.field.equals("b") && !error.reason.isEmpty(), "strings");
            require(error.set == 0 && error.expected == 0 && error.found == 0 && error.index == 0
                    && error.expectedValue == 0 && error.foundValue == 0, "numeric fields");
            require(error.getMessage().contains("INVALID_INPUT") && error.getMessage().contains("field=b"), "message");
            require(Special.errorKind(error.code) == error.kind, "decode kind");
            require(Special.errorKindName(error.code).equals("invalid_input"), "kind name");
        }
        require(Special.gamma(5.0) == 24.0, "process survives");
        require(Special.errorKind(0) == SpecialException.Kind.OK, "success kind");
        require(!Special.version().isEmpty(), "version");
        for (long n : new long[] {-1L, 0x1_0000_0000L}) {
            try { Special.expintEn(n, 1.0); throw new AssertionError("unsigned range"); }
            catch (SpecialException error) { require(error.field.equals("n"), "unsigned field"); }
        }
        System.out.println("errors: kind, position, all detail fields and recovery");
    }

    private static void threads() throws Exception {
        try (var pool = Executors.newFixedThreadPool(4)) {
            var work = new ArrayList<Callable<Void>>();
            for (int thread = 0; thread < 4; thread++) work.add(() -> {
                for (int i = 0; i < 100; i++) {
                    require(Special.gamma(5.0) == 24.0 && Special.gamma(5.0f) == 24.0f, "thread result");
                    errorsQuietly();
                }
                return null;
            });
            for (var future : pool.invokeAll(work, 20, TimeUnit.SECONDS)) future.get();
        }
        System.out.println("threads: 4 concurrent callers");
    }

    private static void errorsQuietly() {
        try { Special.beta(1.0, -1.0); throw new AssertionError("thread error"); }
        catch (SpecialException error) { require(error.field.equals("b"), "thread detail"); }
    }

    /** Replay tests/data/distributions/distributions.tsv with the tolerance of each row; error rows must throw. */
    private static void distributions() throws Exception {
        int count = 0;
        int errors = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/distributions/distributions.tsv"))) {
            if (line.isEmpty() || line.startsWith("#") || line.startsWith("function")) continue;
            String[] row = line.split("\t");
            boolean three = row[0].startsWith("gamma_dist") || row[0].startsWith("f_quantile")
                || row[0].startsWith("binomial") || row[0].startsWith("neg_binomial");
            double a = number(row[1]);
            double b = number(row[2]);
            double c = row[3].equals("-") ? 0.5 : number(row[3]);
            Method method = three
                ? Special.class.getMethod(camel(row[0]), double.class, double.class, double.class)
                : Special.class.getMethod(camel(row[0]), double.class, double.class);
            Object[] args = three ? new Object[] {a, b, c} : new Object[] {a, b};
            if (!row[7].equals("-")) {
                try {
                    method.invoke(null, args);
                    throw new AssertionError("no error " + line);
                } catch (InvocationTargetException error) {
                    require(error.getCause() instanceof SpecialException, "error class " + line);
                    errors++;
                }
                continue;
            }
            double got = (Double) method.invoke(null, args);
            double want = Double.parseDouble(row[4]);
            double err = want == 0.0 ? Math.abs(got) : Math.abs((got - want) / want);
            require(err <= Double.parseDouble(row[6]), "distributions " + line + " got " + got);
            count++;
        }
        require(count >= 1000 && errors >= 1, "incomplete distributions replay");
        System.out.println("distributions: " + count + " rows, " + errors + " errors");
    }

    // Given the real-order C API, when Java calls it, then values, pairs and errors retain the C contract.
    private static void besselRealAndZeros() throws Exception {
        double x = 1.25;
        double factor = Math.sqrt(2.0 / (Math.PI * x));
        String[] names = {"besselJNu", "besselYNu", "besselINu", "besselKNu",
                "besselINuScaled", "besselKNuScaled"};
        double[] expected = {factor * Math.sin(x), -factor * Math.cos(x),
                factor * Math.sinh(x), Math.sqrt(Math.PI / (2.0 * x)) * Math.exp(-x),
                factor * Math.sinh(x) * Math.exp(-x), Math.sqrt(Math.PI / (2.0 * x))};
        for (boolean single : new boolean[] {false, true}) {
            Class<?> type = single ? float.class : double.class;
            Number nu;
            Number argument;
            if (single) { nu = 0.5f; argument = (float) x; }
            else { nu = 0.5; argument = x; }
            for (int i = 0; i < names.length; i++) {
                Method method = Special.class.getMethod(names[i], type, type);
                double actual = ((Number) method.invoke(null, nu, argument)).doubleValue();
                require(Math.abs(actual - expected[i]) <= (single ? 2e-6 : 2e-13) * Math.abs(expected[i]),
                        "half-order " + names[i] + " single=" + single);
                try {
                    Number invalid;
                    if (single) invalid = Float.NaN; else invalid = Double.NaN;
                    method.invoke(null, invalid, argument);
                    throw new AssertionError("accepted invalid order " + names[i]);
                } catch (InvocationTargetException error) {
                    require(error.getCause() instanceof SpecialException nativeError
                            && nativeError.kind == SpecialException.Kind.INVALID_INPUT
                            && nativeError.field.equals("nu"), "real-order error detail");
                }
            }
        }
        double[] jy = Special.besselJyNu(0.5, x);
        double[] ik = Special.besselIkNu(0.5, x);
        float[] jyf = Special.besselJyNu(0.5f, (float) x);
        float[] ikf = Special.besselIkNu(0.5f, (float) x);
        require(jy.length == 2 && jy[0] == Special.besselJNu(0.5, x)
                && jy[1] == Special.besselYNu(0.5, x), "J/Y pair order");
        require(ik.length == 2 && ik[0] == Special.besselINu(0.5, x)
                && ik[1] == Special.besselKNu(0.5, x), "I/K pair order");
        require(jyf.length == 2 && jyf[0] == Special.besselJNu(0.5f, (float) x)
                && jyf[1] == Special.besselYNu(0.5f, (float) x), "float J/Y pair order");
        require(ikf.length == 2 && ikf[0] == Special.besselINu(0.5f, (float) x)
                && ikf[1] == Special.besselKNu(0.5f, (float) x), "float I/K pair order");
        for (String name : new String[] {"besselJyNu", "besselIkNu"}) {
            for (boolean single : new boolean[] {false, true}) {
                Class<?> type = single ? float.class : double.class;
                Object nu;
                Object invalid;
                if (single) { nu = 0.5f; invalid = -1.0f; }
                else { nu = 0.5; invalid = -1.0; }
                try {
                    Special.class.getMethod(name, type, type).invoke(null, nu, invalid);
                    throw new AssertionError("accepted negative x");
                } catch (InvocationTargetException error) {
                    require(error.getCause() instanceof SpecialException nativeError
                            && nativeError.field.equals("x"), "pair error detail");
                }
            }
        }
        double[] zeros = new double[3];
        float[] zerosf = new float[3];
        require(Special.besselJZeros(2, zeros) == zeros, "same double output array");
        require(Special.besselJZeros(2, zerosf) == zerosf, "same float output array");
        for (int k = 1; k <= zeros.length; k++) {
            require(zeros[k - 1] == Special.besselJZero(2, k), "double zero array");
            require(zerosf[k - 1] == Special.besselJZeroFloat(2, k), "float zero array");
            require(Math.abs(Special.besselJn(2, zeros[k - 1])) < 1e-12, "J zero residual");
            require(k == 1 || zeros[k - 2] < zeros[k - 1], "increasing zeros");
        }
        require(Special.besselJZeros(0, new double[0]).length == 0, "empty double zeros");
        require(Special.besselJZeros(0, new float[0]).length == 0, "empty float zeros");
        for (String name : new String[] {"besselJZero", "besselYZero", "besselJPrimeZero"}) {
            for (String suffix : new String[] {"", "Float"}) {
                Method method = Special.class.getMethod(name + suffix, long.class, long.class);
                double zero = ((Number) method.invoke(null, 0L, 1L)).doubleValue();
                double residual = name.equals("besselJZero") ? Special.besselJ0(zero)
                        : name.equals("besselYZero") ? Special.besselY0(zero) : Special.besselJ1(zero);
                require(zero > 0 && Math.abs(residual) < (suffix.isEmpty() ? 1e-12 : 1e-6), "positive zero residual");
                for (long[] bad : new long[][] {{0, 0}, {101, 1}, {0, 1001}, {-1, 1}, {0, 0x1_0000_0000L}}) {
                    try {
                        method.invoke(null, bad[0], bad[1]);
                        throw new AssertionError("accepted invalid zero inputs");
                    } catch (InvocationTargetException error) {
                        require(error.getCause() instanceof SpecialException nativeError
                                && nativeError.kind == SpecialException.Kind.INVALID_INPUT, "zero input error");
                    }
                }
            }
        }
        double[] unchanged = {7.0};
        try { Special.besselJZeros(101, unchanged); throw new AssertionError("accepted invalid array order"); }
        catch (SpecialException error) {
            require(error.field.equals("n") && unchanged[0] == 7.0, "array failure preserves output");
        }
        System.out.println("real-order Bessel and zeros: values, pairs, arrays and errors");
    }

    private static void zetaFamily() {
        double[] z = Special.zetaComplex(2.0, 0.0);
        require(Math.abs(z[0] - Math.PI * Math.PI / 6.0) < 1e-12 && Math.abs(z[1]) < 1e-12, "zeta(2)");
        float[] zf = Special.zetaComplex(2.0f, 0.0f);
        require(Math.abs(zf[0] - Math.PI * Math.PI / 6.0) < 1e-5, "zeta(2) float");
        double[] one = Special.dirichletCharacterValue(1, 1, 1);
        require(one[0] == 1.0 && one[1] == 0.0, "chi(1) of the trivial character");
        long[] info = Special.dirichletCharacterInfo(1, 1);
        require(info.length == 4 && info[0] == 1 && info[1] == 1, "trivial character info");
        try { Special.zetaComplex(1.0, 0.0); throw new AssertionError("no exception"); }
        catch (SpecialException error) { require(error.kind != null, "zeta pole"); }
        try { Special.dirichletL(2.0, 0.0, 0, 1); throw new AssertionError("no exception"); }
        catch (SpecialException error) { require(error.kind == SpecialException.Kind.INVALID_INPUT, "modulus 0"); }
        System.out.println("zeta family: values and errors");
    }

    /** Run all checks from the repository root.
     * @param args C reference result path
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        coverage();
        besselRealAndZeros();
        zetaFamily();
        fixtures(false);
        fixtures(true);
        reference(Path.of(args[0]));
        dataTables("tests/data/lambert_w/lambert_w.tsv", true, false);
        dataTables("tests/data/lambert_w/lambert_w_f32.tsv", true, true);
        dataTables("tests/data/faddeeva/faddeeva.tsv", false, false);
        dataTables("tests/data/faddeeva/faddeeva_f32.tsv", false, true);
        lambertVoigtErrors();
        trigEi();
        distributions();
        stable(false);
        stable(true);
        bessel();
        errors();
        threads();
    }
}
