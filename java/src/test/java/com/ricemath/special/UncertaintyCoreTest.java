package com.ricemath.special;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;
import java.util.logging.Logger;

/** Tests of the uncertainty core types and the Propagate methods. Run with the C library path. */
public final class UncertaintyCoreTest {
    private UncertaintyCoreTest() {}

    private static void require(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    private static void invalidStdDev() {
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                throw new AssertionError("accepted stdDev " + bad);
            } catch (SpecialException e) {
                require(e.getMessage().contains("stdDev"), "message names stdDev: " + e.getMessage());
                require(e.kind == SpecialException.Kind.BAD_STD_DEV, "kind");
            }
        }
        new Measured(1.0, 0.0);
    }

    private static void exact() {
        Measured m = Measured.exact(2.5);
        require(m.value() == 2.5 && m.stdDev() == 0.0, "exact");
    }

    private static void warningShownAndLogged() {
        List<LogRecord> seen = new ArrayList<>();
        Handler handler = new Handler() {
            @Override public void publish(LogRecord r) { seen.add(r); }
            @Override public void flush() {}
            @Override public void close() {}
        };
        Logger logger = Logger.getLogger("com.ricemath.special");
        logger.addHandler(handler);
        logger.setUseParentHandlers(false);
        MeasuredResult r = Special.erfInvPropagate(new double[] {0.999}, new double[] {0.01}, null);
        logger.removeHandler(handler);
        require(r.isAvailable() && !r.warnings().isEmpty(), "near_limit warning");
        require(r.toString().contains("near_limit"), "toString shows warning: " + r);
        long warnings = seen.stream().filter(x -> x.getLevel() == Level.WARNING).count();
        require(warnings == 1, "one WARNING, saw " + warnings);
        MeasuredResult ok = Special.erfInvPropagate(new double[] {0.5}, new double[] {0.01}, null);
        require(ok.warnings().isEmpty(), "no warning inside range");
    }

    private static void unavailable() {
        MeasuredResult r = new MeasuredResult(Double.NaN, Double.NaN, new double[0], List.of(), "no usable value");
        require(!r.isAvailable(), "not available");
        try {
            r.value();
            throw new AssertionError("value read did not throw");
        } catch (SpecialException e) {
            require(e.kind == SpecialException.Kind.UNAVAILABLE && e.getMessage().contains("no usable value"),
                    "reason: " + e.getMessage());
        }
    }

    private static void variance() {
        double[] values = {2.5, 3.5};
        double[] u = {0.01, 0.02};
        double[][] r = {{1.0, 0.4}, {0.4, 1.0}};
        MeasuredResult withR = Special.gammaPPropagate(values, u, r);
        double[] g = withR.gradient();
        double sum = 0;
        for (int i = 0; i < 2; i++) for (int j = 0; j < 2; j++) sum += g[i] * g[j] * u[i] * u[j] * r[i][j];
        require(Math.abs(withR.stdDev() * withR.stdDev() - sum) <= 1e-12 * sum, "variance " + sum);
        MeasuredResult none = Special.gammaPPropagate(values, u, null);
        MeasuredResult identity = Special.gammaPPropagate(values, u, new double[][] {{1, 0}, {0, 1}});
        require(none.stdDev() == identity.stdDev(), "identity when none");
        double independent = 0;
        for (int i = 0; i < 2; i++) independent += g[i] * g[i] * u[i] * u[i];
        require(Math.abs(none.stdDev() * none.stdDev() - independent) <= 1e-12 * independent, "independent");
        require(none.value() == withR.value(), "value does not depend on correlation");
    }

    private static void allExact() {
        MeasuredResult r = Special.gammaPPropagate(new double[] {2.5, 3.5}, new double[] {0, 0}, null);
        require(r.stdDev() == 0.0, "stdDev 0");
        try {
            Special.gammaPropagate(new double[] {2.5}, new double[] {-1}, null);
            throw new AssertionError("negative stdDev accepted");
        } catch (SpecialException e) {
            require(e.getMessage().contains("stdDev"), "names stdDev");
        }
    }

    /**
     * Runs the tests.
     *
     * @param args unused
     */
    public static void main(String[] args) {
        invalidStdDev();
        exact();
        warningShownAndLogged();
        unavailable();
        variance();
        allExact();
        System.out.println("UncertaintyCoreTest ok");
    }
}
