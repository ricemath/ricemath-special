package com.ricemath.special;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Replays the Bessel real-order and zeros reference files (read in place) with the tolerance of the Rust tests. */
public final class BesselRealZerosTest {
    private BesselRealZerosTest() {}

    private static void require(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    private static List<String[]> rows(String path) throws IOException {
        return Files.readAllLines(Path.of(path)).stream()
                .filter(l -> !l.startsWith("#") && !l.startsWith("function\t"))
                .map(l -> l.split("\t")).toList();
    }

    private static boolean near(double y, double o, double bound) {
        return Math.abs((y - o) / o) <= bound || Math.abs(y - o) <= 1e-15;
    }

    private static double boundIk(double nu, double x) {
        double a = Math.abs(nu);
        return a >= 1.0 && x >= 0.5 * a && x <= 2.0 * a ? 1e-13 : 5e-15;
    }

    private static double boundJy(double nu, double x) {
        double a = Math.abs(nu);
        if (Math.abs(nu - Math.rint(nu)) < 1e-12) return 1e-14;
        return a >= 1.0 && x >= 0.5 * a && x <= 2.0 * a ? 1e-13 : 2.2e-15;
    }

    private static void expect(Runnable call, SpecialException.Kind kind) {
        try {
            call.run();
        } catch (SpecialException e) {
            require(e.kind == kind, "kind " + e.kind);
            return;
        }
        throw new AssertionError("no exception");
    }

    public static void main(String[] args) throws IOException {
        int checked = 0;
        for (String[] r : rows("tests/data/bessel_real/ik.tsv")) {
            double nu = Double.parseDouble(r[1]);
            double x = Double.parseDouble(r[2]);
            double[] got = new double[4];
            boolean all = !r[3].equals("-") && !r[4].equals("-");
            for (int k = 0; k < 4; k++) {
                if (r[3 + k].equals("-")) continue;
                got[k] = switch (k) {
                    case 0 -> Special.besselINu(nu, x);
                    case 1 -> Special.besselKNu(nu, x);
                    case 2 -> Special.besselINuScaled(nu, x);
                    default -> Special.besselKNuScaled(nu, x);
                };
                require(near(got[k], Double.parseDouble(r[3 + k]), boundIk(nu, x)), "ik " + k + " nu " + nu + " x " + x);
                checked++;
            }
            if (all) {
                double[] pair = Special.besselIkNu(nu, x);
                require(pair[0] == got[0] && pair[1] == got[1], "ik pair");
            }
        }
        int refused = 0;
        for (String[] r : rows("tests/data/bessel_real/jy.tsv")) {
            double nu = Double.parseDouble(r[1]);
            double x = Double.parseDouble(r[2]);
            for (int k = 0; k < 2; k++) {
                if (r[3 + k].equals("-")) continue;
                try {
                    double got = k == 0 ? Special.besselJNu(nu, x) : Special.besselYNu(nu, x);
                    require(near(got, Double.parseDouble(r[3 + k]), boundJy(nu, x)), "jy " + k + " nu " + nu + " x " + x);
                    checked++;
                } catch (SpecialException e) {
                    // "not supported" arrives as an exception of the kind NO_VALUE, never as a NaN.
                    require(e.kind == SpecialException.Kind.NO_VALUE, "refusal kind " + e.kind);
                    refused++;
                }
            }
        }
        require(checked > 4000 && refused > 100, "counts " + checked + " " + refused);
        double[] jy = Special.besselJyNu(0.5, 1.0);
        require(jy[0] == Special.besselJNu(0.5, 1.0) && jy[1] == Special.besselYNu(0.5, 1.0), "jy pair");

        int zeros = 0;
        int index = 0;
        for (String[] r : rows("tests/data/bessel_zeros/zeros.tsv")) {
            if (index++ % 3 != 0) continue;
            int n = Integer.parseInt(r[1]);
            int k = Integer.parseInt(r[2]);
            double want = Double.parseDouble(r[3]);
            double got = switch (r[0]) {
                case "bessel_j_zero", "bessel_j_zeros" -> Special.besselJZero(n, k);
                case "bessel_y_zero" -> Special.besselYZero(n, k);
                default -> Special.besselJPrimeZero(n, k);
            };
            require(Math.abs(got - want) <= 4.0 * Math.ulp(want), r[0] + " n " + n + " k " + k);
            zeros++;
        }
        require(zeros > 700, "zero rows " + zeros);
        double[] fill = Special.besselJZeros(1, 4);
        for (int i = 0; i < 4; i++) require(fill[i] == Special.besselJZero(1, i + 1), "fill equals single calls");
        require(Math.abs(Special.besselJZeros(0, 2)[0] - 2.404825557695773) < 1e-12, "fill value");
        require(Math.abs(Special.besselJZeroF32(0, 1) - 2.4048255577f) < 1e-5f, "float zero");
        require(Math.abs(Special.besselJNu(0.5f, 1.0f) - 0.6713967f) < 1e-5f, "float nu");

        expect(() -> Special.besselYZero(101, 1), SpecialException.Kind.INVALID_INPUT);
        expect(() -> Special.besselJZero(0, 0), SpecialException.Kind.INVALID_INPUT);
        expect(() -> Special.besselJNu(0.5, -1.0), SpecialException.Kind.INVALID_INPUT);
        expect(() -> Special.besselJZeros(101, 3), SpecialException.Kind.INVALID_INPUT);
        System.out.println("bessel real order and zeros: reference files, pairs, fills and errors");
    }
}
