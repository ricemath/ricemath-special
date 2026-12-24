package com.ricemath.special;

import java.util.List;

/**
 * The result of a propagation call.
 *
 * @param value the value (read through {@link #value()}, which throws when the output is unavailable)
 * @param stdDev the standard uncertainty of the value
 * @param gradient the partial derivatives of the value, in input order
 * @param warnings the warnings, for example a near_limit input
 * @param reason the reason the output is unavailable, or null when it is available
 */
public record MeasuredResult(double value, double stdDev, double[] gradient, List<String> warnings, String reason) {
    /** Copies the mutable parts. */
    public MeasuredResult {
        gradient = gradient == null ? new double[0] : gradient.clone();
        warnings = List.copyOf(warnings);
    }

    /**
     * Tells if the output has a usable value.
     *
     * @return true when available
     */
    public boolean isAvailable() {
        return reason == null;
    }

    /**
     * Returns the value.
     *
     * @return the value
     * @throws SpecialException of kind {@code UNAVAILABLE} with the reason when the output is unavailable
     */
    @Override
    public double value() {
        if (reason != null) throw SpecialException.unavailable(reason);
        return value;
    }

    /**
     * Returns the standard uncertainty.
     *
     * @return the standard uncertainty
     * @throws SpecialException of kind {@code UNAVAILABLE} with the reason when the output is unavailable
     */
    @Override
    public double stdDev() {
        if (reason != null) throw SpecialException.unavailable(reason);
        return stdDev;
    }

    /**
     * Returns a copy of the gradient.
     *
     * @return the partial derivatives
     */
    @Override
    public double[] gradient() {
        return gradient.clone();
    }

    @Override
    public String toString() {
        return "MeasuredResult[" + (reason == null ? "value=" + value + ", stdDev=" + stdDev
                : "unavailable: " + reason) + ", warnings=" + warnings + "]";
    }
}
