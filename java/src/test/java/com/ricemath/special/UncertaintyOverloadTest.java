package com.ricemath.special;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.Arrays;
import java.util.Map;

/** Tests of the Measured overloads of Special. Run with the C library path. */
public final class UncertaintyOverloadTest {
    private UncertaintyOverloadTest() {}

    private static void require(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    private static final Map<String, double[]> ARGS = Map.ofEntries(
            Map.entry("lnNormalQuantile", new double[] {-0.5}),
            Map.entry("boseEinstein", new double[] {1.5, -0.5}),
            Map.entry("lambertWm1", new double[] {-0.2}),
            Map.entry("logIntegralOffset", new double[] {3.0}),
            Map.entry("gammaPInv", new double[] {2.0, 0.5}),
            Map.entry("gammaQInv", new double[] {2.0, 0.5}),
            Map.entry("binomialCdf", new double[] {2.0, 5.0, 0.5}),
            Map.entry("binomial", new double[] {5.0, 2.0}),
            Map.entry("lnBinomial", new double[] {5.0, 2.0}),
            Map.entry("polygamma", new double[] {1.0, 1.5}),
            Map.entry("expintEn", new double[] {2.0, 1.5}),
            Map.entry("zeta", new double[] {2.5}),
            Map.entry("hurwitzZeta", new double[] {2.5, 1.5}));

    // Scenario 'Exact equals plain': every overload, with exact arguments, has the plain bits and stdDev 0.
    private static void exactEqualsPlain() throws Exception {
        int count = 0;
        for (Method m : Special.class.getDeclaredMethods()) {
            Class<?>[] types = m.getParameterTypes();
            if (!Modifier.isPublic(m.getModifiers()) || m.getReturnType() != MeasuredResult.class || types.length == 0
                    || m.getName().endsWith("Propagate") || types[types.length - 1] != Measured.class) continue;
            double[] a = ARGS.get(m.getName());
            if (a == null) {
                a = new double[types.length];
                Arrays.fill(a, 0.5);
            }
            Object[] measured = new Object[types.length];
            Object[] plain = new Object[types.length];
            Class<?>[] plainTypes = new Class<?>[types.length];
            for (int i = 0; i < types.length; i++) {
                if (types[i] == Measured.class) {
                    measured[i] = Measured.exact(a[i]);
                    plain[i] = a[i];
                    plainTypes[i] = double.class;
                } else {
                    measured[i] = (long) a[i];
                    plain[i] = (long) a[i];
                    plainTypes[i] = long.class;
                }
            }
            MeasuredResult r = (MeasuredResult) m.invoke(null, measured);
            double expected = (double) Special.class.getMethod(m.getName(), plainTypes).invoke(null, plain);
            require(Double.doubleToLongBits(r.value()) == Double.doubleToLongBits(expected),
                    m.getName() + " bits " + r.value() + " vs " + expected);
            require(r.stdDev() == 0.0, m.getName() + " stdDev");
            count++;
        }
        require(count == 79, "overload count " + count);
    }

    // Scenario 'Near limit warns': the full result comes back with a warning that names the input.
    private static void nearLimit() {
        MeasuredResult r = Special.erfInv(new Measured(0.99, 0.01));
        require(r.isAvailable() && r.stdDev() > 0.0, "full result");
        require(r.warnings().size() == 1 && r.warnings().get(0).contains("p"), "warning " + r.warnings());
        require(r.warnings().get(0).endsWith(": p"), "names the input " + r.warnings());
        MeasuredResult u = Special.expintE1(new Measured(0.1, 0.1));
        require(u.isAvailable() && u.stdDev() > 0.0, "expintE1 result");
        require(u.warnings().size() == 1 && u.warnings().get(0).endsWith(": x"), "warning " + u.warnings());
    }

    // Scenario 'Nominal outside range': the same kind of error as the plain call.
    private static void outside() {
        SpecialException plain = null;
        try {
            Special.erfInv(1.5);
        } catch (SpecialException e) {
            plain = e;
        }
        require(plain != null, "plain throws");
        try {
            Special.erfInv(new Measured(1.5, 0.01));
            throw new AssertionError("no error");
        } catch (SpecialException e) {
            require(e.kind == plain.kind, "kind " + e.kind);
        }
    }

    // Scenario 'Single output jump': a method with one output that is unavailable throws.
    private static void singleOutputJump() {
        for (double x : new double[] {-1.01, -0.02}) {
            try {
                Special.gamma(new Measured(x, 0.01));
                throw new AssertionError("no error at " + x);
            } catch (SpecialException e) {
                require(e.getMessage().toLowerCase().contains("unavailable"), e.getMessage());
            }
        }
        require(Special.gamma(new Measured(-1.05, 0.01)).isAvailable(), "far from the pole");
        try {
            Special.zeta(new Measured(1.01, 0.01));
            throw new AssertionError("no error");
        } catch (SpecialException e) {
            require(e.getMessage().toLowerCase().contains("unavailable"), e.getMessage());
        }
    }

    // Overloads with a propagate symbol carry the gradient.
    private static void gradient() {
        MeasuredResult r = Special.beta(new Measured(2.0, 0.1), new Measured(3.0, 0.1));
        double[] g = Special.betaPropagate(new double[] {2.0, 3.0}, new double[] {0.1, 0.1}, null).gradient();
        require(g.length == 2 && Arrays.equals(g, r.gradient()), "same gradient");
    }

    /**
     * Runs the tests.
     *
     * @param args not used
     * @throws Exception when a test fails
     */
    public static void main(String[] args) throws Exception {
        exactEqualsPlain();
        nearLimit();
        outside();
        singleOutputJump();
        gradient();
        System.out.println("UncertaintyOverloadTest ok");
    }
}
