package com.ricemath.special;

import java.nio.file.Files;
import java.nio.file.Path;

/** Replays the hypergeometric and polylogarithm reference files through the Java binding. */
public final class HypergeometricTest {
    private HypergeometricTest() {}

    private static void require(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static boolean close(double got, double want, double tol) {
        return Math.abs(got - want) <= tol * Math.max(Math.abs(want), Double.MIN_NORMAL);
    }

    private static int gauss() throws Exception {
        int checked = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/hyp2f1/hyp2f1_core.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) continue;
            String[] c = line.split("\t");
            double a = Double.parseDouble(c[1]);
            double b = Double.parseDouble(c[2]);
            double cc = Double.parseDouble(c[3]);
            double x = Double.parseDouble(c[4]);
            double want = Double.parseDouble(c[5]);
            try {
                double got = c[0].equals("hyp2f1") ? Special.hyp2f1(a, b, cc, x) : Special.hyp2f1Regularized(a, b, cc, x);
                require(close(got, want, 1e-12), line);
                checked++;
            } catch (SpecialException error) {
                require(error.kind == SpecialException.Kind.NO_VALUE, "kind " + line);
            }
        }
        return checked;
    }

    private static int polylog() throws Exception {
        int checked = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/polylog/polylog.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) continue;
            String[] c = line.split("\t");
            if (!c[3].equals("-")) continue;
            double s = Double.parseDouble(c[1]);
            double x = Double.parseDouble(c[2]);
            double want = Double.parseDouble(c[4]);
            double tol = Double.parseDouble(c[5]);
            try {
                double got = switch (c[0]) {
                    case "polylog" -> Special.polylog(s, x);
                    case "fermi_dirac" -> Special.fermiDirac(s, x);
                    case "bose_einstein" -> Special.boseEinstein(s, x);
                    default -> Double.NaN;
                };
                if (Double.isNaN(got)) continue;
                require(close(got, want, tol), line);
                checked++;
            } catch (SpecialException error) {
                require(error.kind == SpecialException.Kind.NO_VALUE, "kind " + line);
            }
        }
        return checked;
    }

    private static int kummer() throws Exception {
        int checked = 0;
        for (String file : new String[] {"hyp1f1/hyp1f1.tsv", "hyperu/hyperu.tsv"}) {
            for (String line : Files.readAllLines(Path.of("tests/data/" + file))) {
                if (line.startsWith("#") || line.isBlank()) continue;
                String[] kv = line.split("\t", 2);
                for (String point : kv[1].split(";")) {
                    String[] v = point.split(",");
                    if (v.length > 4 && !v[4].equals("0")) continue;
                    double a = Double.parseDouble(v[0]);
                    double b = Double.parseDouble(v[1]);
                    double x = Double.parseDouble(v[2]);
                    double want = Double.parseDouble(v[3]);
                    try {
                        double got = switch (kv[0]) {
                            case "hyp1f1" -> Special.hyp1f1(a, b, x);
                            case "hyp1f1_regularized" -> Special.hyp1f1Regularized(a, b, x);
                            case "hyperu" -> Special.hyperu(a, b, x);
                            default -> Double.NaN;
                        };
                        if (Double.isNaN(got)) continue;
                        require(close(got, want, 1e-12), line + " " + point);
                        checked++;
                    } catch (SpecialException error) {
                        require(error.kind == SpecialException.Kind.NO_VALUE, "kind " + point);
                    }
                }
            }
        }
        return checked;
    }

    /** Runs the replay and the error checks.
     * @param args unused
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        require(gauss() > 1000, "gauss replay");
        require(polylog() > 500, "polylog replay");
        require(kummer() > 1000, "kummer replay");
        try {
            Special.hyp1f1(Double.NaN, 1.0, 1.0);
            require(false, "NaN input must throw");
        } catch (SpecialException error) {
            require(error.kind == SpecialException.Kind.INVALID_INPUT, "invalid kind");
        }
        try {
            Special.polylog(-1.5, -5.0);
            require(false, "not supported must throw");
        } catch (SpecialException error) {
            require(error.kind == SpecialException.Kind.NO_VALUE, "no_value kind");
        }
        double[] pair = Special.lnHyp1f1(1.0, 2.0, 3.0);
        require(pair.length == 2 && pair[1] == 1.0 && close(pair[0], Math.log(Math.abs(Special.hyp1f1(1.0, 2.0, 3.0))), 1e-13), "pair");
        System.out.println("hypergeometric: replay and errors");
    }
}
