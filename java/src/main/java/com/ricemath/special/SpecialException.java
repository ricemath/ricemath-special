package com.ricemath.special;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** An error from the C library, with a copied caller-owned detail structure. */
public final class SpecialException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The error categories of the C ABI. */
    public enum Kind {
        /** Successful call. */ OK,
        /** Invalid input argument. */ INVALID_INPUT,
        /** Pole, overflow or unavailable result. */ NO_VALUE,
        /** Iteration did not converge. */ NO_CONVERGENCE,
        /** Null output pointer. */ NULL_POINTER,
        /** Native panic was caught. */ PANIC,
        /** Unrecognised error. */ UNKNOWN_ERROR,
        /** Invalid correlation matrix. */ INVALID_CORRELATION,
        /** The only output has no usable value. */ UNAVAILABLE,
        /** The standard deviation is negative, infinite or NaN. */ BAD_STD_DEV,
        /** An input is near the limit of its range, or outside it. */ NEAR_LIMIT,
        /** A jump of the output is unavailable. */ JUMP_UNAVAILABLE;

        static Kind fromCode(int code) {
            int kind = code & 255;
            if (kind <= 6) return values()[kind];
            return kind == 7 ? INVALID_CORRELATION : kind == 8 ? UNAVAILABLE : UNKNOWN_ERROR;
        }
    }

    /** Error category. */ public final Kind kind;
    /** Original encoded C detail code. */ public final int code;
    /** Zero-based C argument position, or -1 when absent. */ public final int argumentPosition;
    /** Numeric-field presence flags (zero in this library). */ public final long set;
    /** Expected unsigned count, stored as raw 64-bit bits. */ public final long expected;
    /** Found unsigned count, stored as raw 64-bit bits. */ public final long found;
    /** Unsigned index, stored as raw 64-bit bits. */ public final long index;
    /** Expected numeric value. */ public final double expectedValue;
    /** Found numeric value. */ public final double foundValue;
    /** Core argument name. */ public final String field;
    /** Explanation from the C library. */ public final String reason;

    private SpecialException(Kind kind, String field, String reason) {
        super(kind + ": field=" + field + ", reason=" + reason);
        this.kind = kind;
        this.code = -1;
        this.argumentPosition = -1;
        this.set = 0;
        this.expected = 0;
        this.found = 0;
        this.index = 0;
        this.expectedValue = 0;
        this.foundValue = 0;
        this.field = field;
        this.reason = reason;
    }

    private SpecialException(int code, long set, long expected, long found, long index,
            double expectedValue, double foundValue, String field, String reason) {
        super(Kind.fromCode(code) + ": field=" + field + ", reason=" + reason
                + ", code=" + code + ", argumentPosition=" + ((code >>> 8) - 1)
                + ", set=" + set + ", expected=" + Long.toUnsignedString(expected)
                + ", found=" + Long.toUnsignedString(found) + ", index=" + Long.toUnsignedString(index)
                + ", expectedValue=" + expectedValue + ", foundValue=" + foundValue);
        this.kind = Kind.fromCode(code);
        this.code = code;
        this.argumentPosition = (code >>> 8) - 1;
        this.set = set;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
        this.field = field;
        this.reason = reason;
    }

    static SpecialException read(MemorySegment detail) {
        return new SpecialException(detail.get(ValueLayout.JAVA_INT, 0),
                Integer.toUnsignedLong(detail.get(ValueLayout.JAVA_INT, 4)),
                detail.get(ValueLayout.JAVA_LONG, 8), detail.get(ValueLayout.JAVA_LONG, 16),
                detail.get(ValueLayout.JAVA_LONG, 24), detail.get(ValueLayout.JAVA_DOUBLE, 32),
                detail.get(ValueLayout.JAVA_DOUBLE, 40), detail.asSlice(48, 32).getString(0),
                detail.asSlice(80, 128).getString(0));
    }

    static SpecialException badStdDev(double found) {
        return new SpecialException(Kind.BAD_STD_DEV, "stdDev",
                "stdDev must be finite and not negative, found " + found);
    }

    static SpecialException unavailable(String reason) {
        return new SpecialException(Kind.UNAVAILABLE, "value", reason);
    }

    static SpecialException invalidArray(String field, String reason) {
        return new SpecialException(Kind.INVALID_INPUT, field, reason);
    }

    static SpecialException unsignedRange(String field, int position) {
        return new SpecialException(((position + 1) << 8) + 1, 0, 0, 0, 0, 0, 0,
                field, "must be an unsigned 32-bit integer");
    }
}
