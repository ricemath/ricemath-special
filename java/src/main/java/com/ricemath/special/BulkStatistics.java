package com.ricemath.special;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.util.ArrayList;
import java.util.List;

/**
 * The statistics of a bulk call, with named fields and {@link #merge}. The C library calculates every
 * number. Pass the same object to a later {@link Special#callArrayStats} call to continue over chunks of
 * a file, and join the objects of several threads with {@link #merge}. The statistics describe the results
 * of the formula, not the uncertainty of the inputs. Close the object to free the native memory.
 */
public final class BulkStatistics implements AutoCloseable {
    /** The summary of some results. With count 0 the mean, deviation, smallest and largest are NaN.
     * @param count rows with a finite result
     * @param failed rows that failed or gave no finite result
     * @param mean the mean
     * @param stdDev the sample standard deviation
     * @param minRow the row of the smallest result in the whole file
     * @param min the smallest result
     * @param maxRow the row of the largest result in the whole file
     * @param max the largest result
     */
    public record Summary(long count, long failed, double mean, double stdDev, long minRow, double min, long maxRow, double max) {}

    /** The rows below a limit and the rows at or above it.
     * @param limit the limit
     * @param below finite results below the limit
     * @param atOrAbove finite results at the limit or above
     */
    public record Limit(double limit, long below, long atOrAbove) {}

    /** Bin counts between low and high; below and above count the rows outside.
     * @param low the low edge
     * @param high the high edge
     * @param counts the count of each bin
     * @param below results below the low edge
     * @param above results at or above the high edge
     */
    public record Histogram(double low, double high, long[] counts, long below, long above) {}

    private static final long STATS_SIZE = 112;
    private static final long SUMMARY_SIZE = 80;
    private static final long LIMIT_SIZE = 24;

    private final Arena arena = Arena.ofShared();
    private final MemorySegment stats;
    private final MemorySegment summary;
    private final MemorySegment limits;
    private final MemorySegment bins;
    private final MemorySegment groups;
    private final int limitCount;
    private final int binCount;
    private final int groupCount;
    private boolean closed;

    /**
     * Make empty statistics with the parts that are asked for.
     * @param withSummary whether the summary of all rows is wanted
     * @param limits up to 16 limits, each counted as below and at or above; may be empty
     * @param bins the number of histogram bins (1 to 256), or 0 for no histogram
     * @param low the low edge of the histogram
     * @param high the high edge of the histogram
     * @param groupIds one group number for each row of the whole file, or null
     * @throws SpecialException if a part is wrong
     */
    public BulkStatistics(boolean withSummary, double[] limits, int bins, double low, double high, long[] groupIds) {
        if (limits == null) limits = new double[0];
        if (limits.length > 16) throw SpecialException.invalidArray("limits", "at most 16 limits");
        if (bins != 0 && (bins < 1 || bins > 256 || !(low < high))) {
            throw SpecialException.invalidArray("histogram", "needs low < high and 1 to 256 bins");
        }
        long maxGroup = -1;
        if (groupIds != null) {
            for (long g : groupIds) {
                if (g < 0 || g > 0xFFFFFFFFL) throw SpecialException.invalidArray("groups", "group number out of range");
                maxGroup = Math.max(maxGroup, g);
            }
        }
        this.limitCount = limits.length;
        this.binCount = bins;
        this.groupCount = (int) (maxGroup + 1);
        MethodHandle init = Native.handle("rm_special_summary_init",
                FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG));
        stats = arena.allocate(STATS_SIZE, 8);
        stats.fill((byte) 0);
        stats.set(ValueLayout.JAVA_LONG, 0, STATS_SIZE);
        MemorySegment s = null;
        if (withSummary) {
            s = arena.allocate(SUMMARY_SIZE, 8);
            Native.invoke(init, s, 1L);
            stats.set(ValueLayout.ADDRESS, 8, s);
        }
        summary = s;
        MemorySegment l = null;
        if (limitCount > 0) {
            l = arena.allocate(LIMIT_SIZE * limitCount, 8);
            l.fill((byte) 0);
            for (int i = 0; i < limitCount; i++) l.set(ValueLayout.JAVA_DOUBLE, LIMIT_SIZE * i, limits[i]);
            stats.set(ValueLayout.JAVA_LONG, 16, (long) limitCount);
            stats.set(ValueLayout.ADDRESS, 24, l);
        }
        this.limits = l;
        MemorySegment b = null;
        if (bins > 0) {
            b = arena.allocate(8L * bins, 8);
            b.fill((byte) 0);
            stats.set(ValueLayout.JAVA_LONG, 32, (long) bins);
            stats.set(ValueLayout.JAVA_DOUBLE, 40, low);
            stats.set(ValueLayout.JAVA_DOUBLE, 48, high);
            stats.set(ValueLayout.ADDRESS, 56, b);
        }
        this.bins = b;
        MemorySegment g = null;
        if (groupCount > 0) {
            g = arena.allocate(SUMMARY_SIZE * groupCount, 8);
            Native.invoke(init, g, (long) groupCount);
            MemorySegment ids = arena.allocate(4L * groupIds.length, 4);
            for (int i = 0; i < groupIds.length; i++) ids.setAtIndex(ValueLayout.JAVA_INT, i, (int) groupIds[i]);
            stats.set(ValueLayout.JAVA_LONG, 80, (long) groupCount);
            stats.set(ValueLayout.ADDRESS, 88, g);
            stats.set(ValueLayout.JAVA_LONG, 96, (long) groupIds.length);
            stats.set(ValueLayout.ADDRESS, 104, ids);
        }
        this.groups = g;
    }

    /** Statistics with the summary only.
     * @return empty statistics
     */
    public static BulkStatistics summaryOnly() {
        return new BulkStatistics(true, null, 0, 0, 0, null);
    }

    /** The native structure, for the bulk call.
     * @return the structure
     */
    MemorySegment segment() {
        if (closed) throw SpecialException.invalidArray("statistics", "the statistics are closed");
        return stats;
    }

    private Summary read(MemorySegment state) {
        MemorySegment v = arena.allocate(64, 8);
        Native.invoke(Native.handle("rm_special_summary_values_get",
                FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS)), state, v);
        return new Summary(v.get(ValueLayout.JAVA_LONG, 0), v.get(ValueLayout.JAVA_LONG, 8),
                v.get(ValueLayout.JAVA_DOUBLE, 16), v.get(ValueLayout.JAVA_DOUBLE, 24), v.get(ValueLayout.JAVA_LONG, 32),
                v.get(ValueLayout.JAVA_DOUBLE, 40), v.get(ValueLayout.JAVA_LONG, 48), v.get(ValueLayout.JAVA_DOUBLE, 56));
    }

    /** The summary of all rows.
     * @return the summary, or null when it was not asked for
     */
    public Summary summary() {
        segment();
        return summary == null ? null : read(summary);
    }

    /** The counts on each side of each limit.
     * @return one entry for each limit
     */
    public List<Limit> limits() {
        segment();
        List<Limit> list = new ArrayList<>();
        for (int i = 0; i < limitCount; i++) {
            long at = LIMIT_SIZE * i;
            list.add(new Limit(limits.get(ValueLayout.JAVA_DOUBLE, at), limits.get(ValueLayout.JAVA_LONG, at + 8),
                    limits.get(ValueLayout.JAVA_LONG, at + 16)));
        }
        return list;
    }

    /** The histogram.
     * @return the histogram, or null when it was not asked for
     */
    public Histogram histogram() {
        segment();
        if (binCount == 0) return null;
        long[] counts = new long[binCount];
        for (int i = 0; i < binCount; i++) counts[i] = bins.getAtIndex(ValueLayout.JAVA_LONG, i);
        return new Histogram(stats.get(ValueLayout.JAVA_DOUBLE, 40), stats.get(ValueLayout.JAVA_DOUBLE, 48), counts,
                stats.get(ValueLayout.JAVA_LONG, 64), stats.get(ValueLayout.JAVA_LONG, 72));
    }

    /** The summary of each group, in the order of the group numbers.
     * @return one summary for each group
     */
    public List<Summary> groups() {
        segment();
        List<Summary> list = new ArrayList<>();
        for (int i = 0; i < groupCount; i++) list.add(read(groups.asSlice(SUMMARY_SIZE * i, SUMMARY_SIZE)));
        return list;
    }

    /**
     * Add the counts of another object to this one, with the C library. Both need the same parts, limits and edges.
     * @param other the statistics to add
     * @throws SpecialException if the two objects have different parts
     */
    public void merge(BulkStatistics other) {
        if (other == this) throw SpecialException.invalidArray("statistics", "cannot merge statistics into themselves");
        int code = (int) Native.invoke(Native.handle("rm_special_bulk_stats_merge",
                FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS)),
                segment(), other.segment());
        if (code != 0) throw SpecialException.invalidArray("statistics", "the statistics have different parts and cannot be merged");
    }

    @Override
    public void close() {
        if (!closed) {
            closed = true;
            arena.close();
        }
    }
}
