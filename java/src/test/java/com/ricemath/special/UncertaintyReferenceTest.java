package com.ricemath.special;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/**
 * Replays tests/data/uncertain_reference.tsv against the Measured overloads of Special.
 * Run with the C library path and the table path as the first argument.
 */
public final class UncertaintyReferenceTest {
    private UncertaintyReferenceTest() {}

    private static void require(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    private static String camel(String snake) {
        StringBuilder out = new StringBuilder();
        boolean up = false;
        for (char c : snake.toCharArray()) {
            if (c == '_') {
                up = true;
            } else {
                out.append(up ? Character.toUpperCase(c) : c);
                up = false;
            }
        }
        return out.toString();
    }

    private static Method find(String name, Class<?>[] types) {
        try {
            return Special.class.getMethod(name, types);
        } catch (NoSuchMethodException e) {
            return null;
        }
    }

    private static boolean close(double got, double want, double rel) {
        return Math.abs(got - want) <= rel * Math.abs(want) + 1e-300;
    }

    // Scenario 'Replay reference table': value, stdDev and gradient agree with the table.
    private static void replay(Path table, int minimum) throws Exception {
        List<String> lines = Files.readAllLines(table);
        int rows = 0;
        for (String line : lines) {
            if (line.startsWith("#") || line.isBlank()) continue;
            String[] c = line.split("\t");
            if (c[0].endsWith("_u") || c[0].endsWith("_propagate")) continue;
            String[] xs = c[1].split("\\|");
            String[] ds = c[3].split("\\|");
            Class<?>[] types = new Class<?>[xs.length];
            Object[] args = new Object[xs.length];
            int measuredCount = 0;
            for (int i = 0; i < xs.length; i++) {
                boolean integer = ds[i].equals("-");
                types[i] = integer ? long.class : Measured.class;
                double x = Double.parseDouble(xs[i]);
                args[i] = integer ? (Object) (long) x : new Measured(x, 0.01);
                if (!integer) measuredCount++;
            }
            Method m = find(camel(c[0]), types);
            boolean allMeasured = false;
            if (m == null) {
                // The overload takes a Measured for every input; an integer input is exact.
                allMeasured = true;
                for (int i = 0; i < xs.length; i++) {
                    types[i] = Measured.class;
                    if (ds[i].equals("-")) args[i] = Measured.exact(Double.parseDouble(xs[i]));
                }
                m = find(camel(c[0]), types);
            }
            require(m != null, "no overload for " + c[0] + " with " + xs.length + " inputs");
            MeasuredResult r;
            try {
                r = (MeasuredResult) m.invoke(null, args);
            } catch (InvocationTargetException e) {
                throw new AssertionError(c[0] + "(" + c[1] + "): " + e.getCause(), e.getCause());
            }
            double value = Double.parseDouble(c[2]);
            require(Math.abs(r.value() - value) <= 1e-12 * Math.abs(value) + 1e-300,
                    c[0] + "(" + c[1] + ") value " + r.value() + " vs " + value);
            double[] g = r.gradient();
            // A method without a propagate symbol in the C library returns an empty gradient.
            boolean hasGradient = g.length > 0;
            require(!hasGradient || g.length == (allMeasured ? xs.length : measuredCount), c[0] + " gradient length");
            double variance = 0.0;
            int k = 0;
            for (int i = 0; i < ds.length; i++) {
                if (ds[i].equals("-")) {
                    if (allMeasured) k++;
                    continue;
                }
                double want = Double.parseDouble(ds[i]);
                require(!hasGradient || Math.abs(g[k] - want) <= 1e-9 * Math.abs(want) + 1e-300,
                        c[0] + "(" + c[1] + ") gradient " + k + " vs " + want);
                variance += (want * 0.01) * (want * 0.01);
                k++;
            }
            double sd = Math.sqrt(variance);
            require(Math.abs(r.stdDev() - sd) <= 1e-9 * sd + 1e-300,
                    c[0] + "(" + c[1] + ") stdDev " + r.stdDev() + " vs " + sd);
            rows++;
        }
        require(rows >= minimum, "rows replayed " + rows);
        System.out.println("replayed " + rows + " rows");
    }

    // Scenario 'C error is named': the exception names the reason and the input.
    private static void errorNamed() {
        try {
            Special.erfInv(new Measured(1.5, 0.01));
            throw new AssertionError("no error");
        } catch (SpecialException e) {
            String text = e.getMessage();
            require(e.kind == SpecialException.Kind.INVALID_INPUT, "kind " + e.kind);
            require(e.field != null && !e.field.isEmpty() && text.contains(e.field), "names the input: " + text);
            require(e.reason != null && !e.reason.isEmpty() && text.contains(e.reason), "names the reason: " + text);
        }
    }

    /**
     * Runs the tests.
     *
     * @param args the path of the reference table and, optionally, of the table of the newer functions
     * @throws Exception when a test fails
     */
    public static void main(String[] args) throws Exception {
        replay(Path.of(args[0]), 100);
        // The newer functions have their own table: args[1].
        if (args.length > 1) replay(Path.of(args[1]), 40);
        errorNamed();
        System.out.println("UncertaintyReferenceTest ok");
    }
}
