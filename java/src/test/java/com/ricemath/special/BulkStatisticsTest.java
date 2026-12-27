package com.ricemath.special;

import java.util.List;

/** Statistics in the bulk call: the rows of BULK-4 replayed in Java. The fields equal a second pass, the plain call is unchanged, merge equals the whole, groups. */
public final class BulkStatisticsTest {
    private BulkStatisticsTest() {}

    private static void require(boolean ok, String what) {
        if (!ok) throw new AssertionError(what);
    }

    private static double[] input(int n) {
        double[] x = new double[n];
        for (int i = 0; i < n; i++) x[i] = i % 7 == 3 ? Double.NaN : (i + 1) * 0.004 - 2.0;
        return x;
    }

    private static boolean near(double a, double b, double tol) {
        return Math.abs(a - b) <= tol * Math.max(1.0, Math.abs(b));
    }

    /**
     * Run the checks.
     * @param args unused
     */
    public static void main(String[] args) {
        double[] x = input(500);
        BulkResult plain = Special.callArray("erf", x);
        double sum = 0;
        double lo = Double.POSITIVE_INFINITY;
        double hi = Double.NEGATIVE_INFINITY;
        int good = 0;
        int below0 = 0;
        int atOrAbove = 0;
        for (int i = 0; i < x.length; i++) {
            if (plain.status()[i] != 0) continue;
            double v = plain.value()[i];
            good++;
            sum += v;
            lo = Math.min(lo, v);
            hi = Math.max(hi, v);
            if (v < 0) below0++;
            if (v >= 0.5) atOrAbove++;
        }
        double mean = sum / good;
        double ss = 0;
        for (int i = 0; i < x.length; i++) {
            if (plain.status()[i] == 0) ss += (plain.value()[i] - mean) * (plain.value()[i] - mean);
        }
        double sd = Math.sqrt(ss / (good - 1));
        try (BulkStatistics st = new BulkStatistics(true, new double[] {0.0, 0.5}, 8, -1.0, 1.0, null)) {
            BulkResult r = Special.callArrayStats("erf", st, 0, true, x);
            for (int i = 0; i < x.length; i++) {
                require(Double.doubleToLongBits(r.value()[i]) == Double.doubleToLongBits(plain.value()[i])
                        && r.status()[i] == plain.status()[i], "stats call keeps the plain result " + i);
            }
            BulkStatistics.Summary s = st.summary();
            require(s.count() == good && s.failed() == x.length - good, "counts");
            require(near(s.mean(), mean, 1e-13) && near(s.stdDev(), sd, 1e-12), "mean and deviation");
            require(s.min() == lo && s.max() == hi && plain.value()[(int) s.minRow()] == s.min(), "extremes");
            List<BulkStatistics.Limit> lim = st.limits();
            require(lim.size() == 2 && lim.get(0).below() == below0 && lim.get(1).atOrAbove() == atOrAbove, "limits");
            BulkStatistics.Histogram h = st.histogram();
            long total = h.below() + h.above();
            for (long c : h.counts()) total += c;
            require(total == good, "histogram total");
        }
        try (BulkStatistics only = BulkStatistics.summaryOnly()) {
            BulkResult r = Special.callArrayStats("erf", only, 0, false, x);
            require(r.value().length == 0 && only.summary().count() == good, "values false");
        }

        double[] all = input(300);
        double[] first = java.util.Arrays.copyOfRange(all, 0, 120);
        double[] second = java.util.Arrays.copyOfRange(all, 120, 300);
        try (BulkStatistics whole = new BulkStatistics(true, new double[] {0.25}, 5, -1.0, 1.0, null);
                BulkStatistics a = new BulkStatistics(true, new double[] {0.25}, 5, -1.0, 1.0, null);
                BulkStatistics b = new BulkStatistics(true, new double[] {0.25}, 5, -1.0, 1.0, null);
                BulkStatistics other = new BulkStatistics(false, null, 0, 0, 0, null)) {
            Special.callArrayStats("erf", whole, 0, false, all);
            Special.callArrayStats("erf", a, 0, true, first);
            Special.callArrayStats("erf", b, 120, true, second);
            a.merge(b);
            require(a.summary().count() == whole.summary().count() && a.summary().failed() == whole.summary().failed(), "merge counts");
            require(near(a.summary().mean(), whole.summary().mean(), 1e-13) && a.summary().minRow() == whole.summary().minRow(), "merge mean");
            require(a.limits().equals(whole.limits()) && java.util.Arrays.equals(a.histogram().counts(), whole.histogram().counts()), "merge limits and bins");
            try {
                a.merge(other);
                throw new AssertionError("merge of different parts must throw");
            } catch (SpecialException expected) {
                require(true, "different parts");
            }
        }
        try (BulkStatistics g = new BulkStatistics(false, null, 0, 0, 0, new long[] {0, 1, 0, 1, 0, 1})) {
            Special.callArrayStats("erf", g, 0, true, new double[] {0.1, 0.2, 0.3, 0.4, 0.5, 0.6});
            List<BulkStatistics.Summary> groups = g.groups();
            require(groups.size() == 2 && groups.get(0).count() == 3, "group counts");
            require(near(groups.get(0).mean(), (Special.erf(0.1) + Special.erf(0.3) + Special.erf(0.5)) / 3.0, 1e-14), "group mean");
        }
        try {
            new BulkStatistics(true, null, 4, 1.0, 0.0, null).close();
            throw new AssertionError("a bad histogram must throw");
        } catch (SpecialException expected) {
            require(true, "bad histogram");
        }
    }
}
