package com.ricemath.special;

/**
 * A value with a standard uncertainty.
 *
 * @param value the value
 * @param stdDev the standard uncertainty: finite and not negative
 */
public record Measured(double value, double stdDev) {
    /**
     * Checks the standard uncertainty.
     *
     * @throws SpecialException of kind {@code BAD_STD_DEV} when stdDev is negative, infinite or NaN
     */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) throw SpecialException.badStdDev(stdDev);
    }

    /**
     * Makes an exact value.
     *
     * @param x the value
     * @return a measured value with stdDev 0
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
