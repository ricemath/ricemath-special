package com.ricemath.special;

/** Bulk call: the good rows equal the plain call, a bad row is marked, a column of length 1 is used for every row. */
public final class BulkTest {
    private BulkTest() {}

    private static void require(boolean ok, String what) {
        if (!ok) throw new AssertionError(what);
    }

    /**
     * Run the checks.
     * @param args unused
     */
    public static void main(String[] args) {
        double[] x = {1, 2.5, Double.NaN, 4};
        BulkResult r = Special.callArray("ln_gamma", x);
        require(r.value().length == 4 && r.status().length == 4, "lengths");
        for (int i = 0; i < 4; i++) {
            if (i == 2) {
                require(r.status()[i] == 1 && Double.isNaN(r.value()[i]), "bad row is marked");
            } else {
                require(r.status()[i] == 0, "status " + i);
                require(Double.doubleToLongBits(r.value()[i]) == Double.doubleToLongBits(Special.lnGamma(x[i])), "bits " + i);
            }
        }
        double[] p = {0.5, 1, 2, 4};
        BulkResult c = Special.callArray("gamma_p", new double[] {2.5}, p);
        for (int i = 0; i < 4; i++) {
            require(c.status()[i] == 0, "constant status");
            require(Double.doubleToLongBits(c.value()[i]) == Double.doubleToLongBits(Special.gammaP(2.5, p[i])), "constant bits");
        }
        require(Special.callArray("ln_gamma", new double[0]).value().length == 0, "empty column");
        for (Runnable bad : new Runnable[] {
            () -> Special.callArray("no_such_function", x),
            () -> Special.callArray("ln_gamma", x, x),
            () -> Special.callArray("gamma_p", new double[] {1, 2}, new double[] {1, 2, 3}),
        }) {
            try {
                bad.run();
                throw new AssertionError("a wrong call must throw");
            } catch (SpecialException expected) {
                require(expected.kind == SpecialException.Kind.INVALID_INPUT, "kind");
            }
        }
        System.out.println("bulk ok");
    }
}
