package com.ricemath.special;

/** The result of one bulk call: a value and a status for each row.
 * A bad row has NaN in {@code value} and a status that is not 0 (1 invalid input, 2 no value,
 * 3 no convergence).
 * @param value the result column
 * @param status the status code of each row
 */
public record BulkResult(double[] value, int[] status) {}
