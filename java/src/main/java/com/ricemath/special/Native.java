package com.ricemath.special;

import java.io.IOException;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.Arrays;
import java.util.Locale;
import java.nio.file.attribute.PosixFilePermissions;
import java.util.concurrent.ConcurrentHashMap;

/** Internal FFM implementation. Only the library mapping and handles have global lifetime. */
final class Native {
    private static final Arena LIBRARY_ARENA = Arena.ofShared();
    static {
        Runtime.getRuntime().addShutdownHook(new Thread(LIBRARY_ARENA::close, "ricemath-special-unload"));
    }
    private static final SymbolLookup LIBRARY = load();
    private static final Linker LINKER = Linker.nativeLinker();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private Native() {}

    static int functionCount() {
        return (int) invoke(handle("rm_special_function_count", FunctionDescriptor.of(ValueLayout.JAVA_INT)));
    }

    static String functionName(int function) {
        if (function < 0 || function >= functionCount()) {
            throw SpecialException.invalidArray("function", "unknown function id");
        }
        MethodHandle name = handle("rm_special_function_name", FunctionDescriptor.of(
                ValueLayout.JAVA_INT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG));
        try (Arena arena = Arena.ofConfined()) {
            for (long capacity = 64; ; capacity = Math.multiplyExact(capacity, 2)) {
                MemorySegment buffer = arena.allocate(capacity);
                if ((int) invoke(name, function, buffer, capacity) == 0) return buffer.getString(0);
            }
        }
    }


    static String platform() {
        String os = System.getProperty("os.name").toLowerCase(Locale.ROOT);
        os = os.startsWith("windows") ? "windows" : os.startsWith("mac") ? "macos"
                : os.equals("linux") ? "linux" : os.replaceAll("[^a-z0-9]", "_");
        String arch = System.getProperty("os.arch").toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch.replaceAll("[^a-z0-9]", "_");
        };
        return os + "-" + arch;
    }

    // FFM requires native access; paths, descriptors and static strings follow the C ABI.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        String file = System.mapLibraryName("ricemath_special_capi");
        String explicit = System.getProperty("ricemath.special.lib");
        if (explicit == null || explicit.isBlank()) explicit = System.getenv("RICEMATH_SPECIAL_LIB");
        try {
            if (explicit != null && !explicit.isBlank()) {
                return SymbolLookup.libraryLookup(Path.of(explicit).toAbsolutePath(), LIBRARY_ARENA);
            }
            String resource = "/native/" + platform() + "/" + file;
            try (var input = Native.class.getResourceAsStream(resource)) {
                if (input != null) {
                    Path directory = Files.createTempDirectory("ricemath-special-");
                    if (Files.getFileStore(directory).supportsFileAttributeView("posix")) {
                        Files.setPosixFilePermissions(directory, PosixFilePermissions.fromString("rwx------"));
                    }
                    Path extracted = directory.resolve(file);
                    directory.toFile().deleteOnExit();
                    extracted.toFile().deleteOnExit();
                    Files.copy(input, extracted, StandardCopyOption.REPLACE_EXISTING);
                    return SymbolLookup.libraryLookup(extracted, LIBRARY_ARENA);
                }
            }
            if (Native.class.getResource("Native.class").getProtocol().equals("jar")
                    || !platform().matches("(linux|macos|windows)-(x86_64|aarch64)")) {
                throw new UnsatisfiedLinkError("No bundled library for " + platform());
            }
            return SymbolLookup.libraryLookup(file, LIBRARY_ARENA);
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError error) {
            var failure = new UnsatisfiedLinkError("Cannot load " + platform() + "/" + file
                    + "; set -Dricemath.special.lib=/path/to/" + file
                    + " or RICEMATH_SPECIAL_LIB, supply a packed native library, or use the system library path.");
            failure.initCause(error);
            throw failure;
        }
    }

    // FFM requires native access; paths, descriptors and static strings follow the C ABI.
    @SuppressWarnings("restricted")
    static MethodHandle handle(String name, FunctionDescriptor descriptor) {
        return HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
                LIBRARY.find(key).orElseThrow(() -> new UnsatisfiedLinkError("Missing C symbol " + key)), descriptor));
    }

    // The bulk call with statistics: one C call; the C library counts the results into the structure.
    static BulkResult callBatchStats(String name, double[][] columns, BulkStatistics stats, long firstRow, boolean values) {
        if (columns.length < 1 || columns.length > 2) {
            throw SpecialException.invalidArray("columns", "wrong number of columns");
        }
        int rows = 1;
        for (double[] c : columns) if (c.length != 1) rows = c.length;
        for (double[] c : columns) {
            if (c.length != 1 && c.length != rows) throw SpecialException.invalidArray("columns", "columns of other lengths");
        }
        MethodHandle idHandle = handle("rm_special_function_id",
                FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        MethodHandle arityHandle = handle("rm_special_function_arity",
                FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT));
        MethodHandle batch = handle("rm_special_call_batch_stats", FunctionDescriptor.of(ValueLayout.JAVA_INT,
                ValueLayout.JAVA_INT, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG,
                ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        double[] value = new double[values ? rows : 0];
        int[] status = new int[rows];
        MemorySegment structure = stats.segment();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment idOut = arena.allocate(ValueLayout.JAVA_INT);
            if ((int) invoke(idHandle, arena.allocateFrom(name), idOut) != 0) {
                throw SpecialException.invalidArray("name", "unknown function " + name);
            }
            int id = idOut.get(ValueLayout.JAVA_INT, 0);
            if ((int) invoke(arityHandle, id) != columns.length) {
                throw SpecialException.invalidArray("columns", "wrong number of columns");
            }
            if (rows == 0) return new BulkResult(value, status);
            long bytes = 8L * rows;
            MemorySegment inputs = arena.allocate(8L * columns.length, 8);
            for (int k = 0; k < columns.length; k++) {
                MemorySegment column = arena.allocate(bytes, 8);
                for (int i = 0; i < rows; i++) {
                    column.setAtIndex(ValueLayout.JAVA_DOUBLE, i, columns[k][columns[k].length == 1 ? 0 : i]);
                }
                inputs.setAtIndex(ValueLayout.ADDRESS, k, column);
            }
            MemorySegment outColumn = values ? arena.allocate(bytes, 8) : MemorySegment.NULL;
            MemorySegment codes = arena.allocate(4L * rows, 4);
            int code = (int) invoke(batch, id, (long) rows, firstRow, (long) columns.length, inputs, outColumn, codes, structure);
            if (code != 0) throw SpecialException.invalidArray("columns", "the C library refused the call");
            for (int i = 0; i < rows; i++) {
                status[i] = codes.getAtIndex(ValueLayout.JAVA_INT, i);
                if (values) value[i] = status[i] == 0 ? outColumn.getAtIndex(ValueLayout.JAVA_DOUBLE, i) : Double.NaN;
            }
        }
        return new BulkResult(value, status);
    }

    // One C call for the whole column; a column of length 1 is used for every row.
    static BulkResult callBatch(String name, double[][] columns) {
        if (columns.length < 1 || columns.length > 2) {
            throw SpecialException.invalidArray("columns", "wrong number of columns");
        }
        int rows = 1;
        for (double[] c : columns) if (c.length != 1) rows = c.length;
        for (double[] c : columns) {
            if (c.length != 1 && c.length != rows) throw SpecialException.invalidArray("columns", "columns of other lengths");
        }
        MethodHandle idHandle = handle("rm_special_function_id",
                FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        MethodHandle arityHandle = handle("rm_special_function_arity",
                FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT));
        MethodHandle batch = handle("rm_special_call_batch", FunctionDescriptor.of(ValueLayout.JAVA_INT,
                ValueLayout.JAVA_INT, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS,
                ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        double[] value = new double[rows];
        int[] status = new int[rows];
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment idOut = arena.allocate(ValueLayout.JAVA_INT);
            if ((int) invoke(idHandle, arena.allocateFrom(name), idOut) != 0) {
                throw SpecialException.invalidArray("name", "unknown function " + name);
            }
            int id = idOut.get(ValueLayout.JAVA_INT, 0);
            if ((int) invoke(arityHandle, id) != columns.length) {
                throw SpecialException.invalidArray("columns", "wrong number of columns");
            }
            if (rows == 0) return new BulkResult(value, status);
            long bytes = 8L * rows;
            MemorySegment inputs = arena.allocate(8L * columns.length, 8);
            for (int k = 0; k < columns.length; k++) {
                MemorySegment column = arena.allocate(bytes, 8);
                for (int i = 0; i < rows; i++) {
                    column.setAtIndex(ValueLayout.JAVA_DOUBLE, i, columns[k][columns[k].length == 1 ? 0 : i]);
                }
                inputs.setAtIndex(ValueLayout.ADDRESS, k, column);
            }
            MemorySegment outColumn = arena.allocate(bytes, 8);
            MemorySegment outputs = arena.allocate(8, 8);
            outputs.setAtIndex(ValueLayout.ADDRESS, 0, outColumn);
            MemorySegment codes = arena.allocate(4L * rows, 4);
            int code = (int) invoke(batch, id, (long) rows, (long) columns.length, inputs, 1L, outputs, codes);
            if (code != 0) throw SpecialException.invalidArray("columns", "the C library refused the call");
            for (int i = 0; i < rows; i++) {
                status[i] = codes.getAtIndex(ValueLayout.JAVA_INT, i);
                value[i] = status[i] == 0 ? outColumn.getAtIndex(ValueLayout.JAVA_DOUBLE, i) : Double.NaN;
            }
        }
        return new BulkResult(value, status);
    }

    static int unsigned(long n) {
        if (n < 0 || n > 0xffff_ffffL) throw SpecialException.unsignedRange();
        return (int) n;
    }

    static Number call(String name, boolean single, Object... inputs) {
        ValueLayout value = single ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE;
        MemoryLayout[] layouts = new MemoryLayout[inputs.length + 2];
        for (int i = 0; i < inputs.length; i++) {
            layouts[i] = inputs[i] instanceof Integer ? ValueLayout.JAVA_INT : value;
        }
        layouts[inputs.length] = ValueLayout.ADDRESS;
        layouts[inputs.length + 1] = ValueLayout.ADDRESS;
        MethodHandle function = handle(name, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(value);
            MemorySegment detail = arena.allocate(208, 8);
            Object[] arguments = Arrays.copyOf(inputs, inputs.length + 2);
            arguments[inputs.length] = out;
            arguments[inputs.length + 1] = detail;
            int code = (int) invoke(function, arguments);
            if (code != 0) throw SpecialException.read(detail);
            if (single) return out.get(ValueLayout.JAVA_FLOAT, 0);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    // Calls logsumexp (w null) or logsumexp_weighted: (x, [w], len, out, [sign], detail). Returns {value} or {value, sign}.
    static Object stable(String name, boolean single, Object x, Object w) {
        ValueLayout value = single ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE;
        int n = single ? ((float[]) x).length : ((double[]) x).length;
        if (w != null && (single ? ((float[]) w).length : ((double[]) w).length) != n) {
            throw SpecialException.invalidArray("w", "must have as many values as x");
        }
        int pointers = w == null ? 1 : 2;
        MemoryLayout[] layouts = new MemoryLayout[pointers + 1 + 1 + (w == null ? 0 : 1) + 1];
        int k = 0;
        for (int i = 0; i < pointers; i++) layouts[k++] = ValueLayout.ADDRESS;
        layouts[k++] = ValueLayout.JAVA_LONG;
        layouts[k++] = ValueLayout.ADDRESS;
        if (w != null) layouts[k++] = ValueLayout.ADDRESS;
        layouts[k] = ValueLayout.ADDRESS;
        MethodHandle function = handle(name, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment xs = arena.allocate(value.byteSize() * Math.max(n, 1), 8);
            MemorySegment ws = arena.allocate(value.byteSize() * Math.max(n, 1), 8);
            MemorySegment out = arena.allocate(value.byteSize() * 2, 8);
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment.copy(x, 0, xs, value, 0, n);
            if (w != null) MemorySegment.copy(w, 0, ws, value, 0, n);
            int code;
            if (w == null) {
                code = (int) invoke(function, n == 0 ? MemorySegment.NULL : xs, (long) n, out, detail);
            } else {
                code = (int) invoke(function, n == 0 ? MemorySegment.NULL : xs, n == 0 ? MemorySegment.NULL : ws,
                        (long) n, out, out.asSlice(value.byteSize()), detail);
            }
            if (code != 0) throw SpecialException.read(detail);
            int count = w == null ? 1 : 2;
            return single ? out.asSlice(0, 4L * count).toArray(ValueLayout.JAVA_FLOAT)
                    : out.asSlice(0, 8L * count).toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    // Calls a C function that writes count values: (inputs, out[, len], detail). Returns double[] or float[].
    static Object buffer(String name, boolean single, boolean withLength, int count, Object... inputs) {
        if (count < 0) throw SpecialException.invalidArray("count", "must not be negative");
        ValueLayout value = single ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE;
        int extra = withLength ? 1 : 0;
        MemoryLayout[] layouts = new MemoryLayout[inputs.length + 2 + extra];
        for (int i = 0; i < inputs.length; i++) {
            layouts[i] = inputs[i] instanceof Integer ? ValueLayout.JAVA_INT : value;
        }
        layouts[inputs.length] = ValueLayout.ADDRESS;
        if (withLength) layouts[inputs.length + 1] = ValueLayout.JAVA_LONG;
        layouts[layouts.length - 1] = ValueLayout.ADDRESS;
        MethodHandle function = handle(name, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(value.byteSize() * Math.max(count, 1), 8);
            MemorySegment detail = arena.allocate(208, 8);
            Object[] arguments = new Object[layouts.length];
            System.arraycopy(inputs, 0, arguments, 0, inputs.length);
            arguments[inputs.length] = out;
            if (withLength) arguments[inputs.length + 1] = (long) count;
            arguments[layouts.length - 1] = detail;
            int code = (int) invoke(function, arguments);
            if (code != 0) throw SpecialException.read(detail);
            MemorySegment used = out.asSlice(0, value.byteSize() * count);
            if (single) return used.toArray(ValueLayout.JAVA_FLOAT);
            return used.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    // Calls a C function with two result pointers: (inputs, out_a, out_b, detail). Returns double[2] or float[2].
    static Object pair(String name, boolean single, Number... inputs) {
        ValueLayout value = single ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE;
        MemoryLayout[] layouts = new MemoryLayout[inputs.length + 3];
        Arrays.fill(layouts, ValueLayout.ADDRESS);
        for (int i = 0; i < inputs.length; i++) layouts[i] = value;
        MethodHandle function = handle(name, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment first = arena.allocate(value);
            MemorySegment second = arena.allocate(value);
            MemorySegment detail = arena.allocate(208, 8);
            Object[] arguments = Arrays.copyOf(inputs, inputs.length + 3, Object[].class);
            arguments[inputs.length] = first;
            arguments[inputs.length + 1] = second;
            arguments[inputs.length + 2] = detail;
            int code = (int) invoke(function, arguments);
            if (code != 0) throw SpecialException.read(detail);
            if (single) return new float[] {first.get(ValueLayout.JAVA_FLOAT, 0), second.get(ValueLayout.JAVA_FLOAT, 0)};
            return new double[] {first.get(ValueLayout.JAVA_DOUBLE, 0), second.get(ValueLayout.JAVA_DOUBLE, 0)};
        }
    }

    // Calls a C function with two inputs and two result pointers: (a, b, out_a, out_b, detail). Returns double[2] or float[2].
    static Object pair(String name, boolean single, Number a, Number b) {
        ValueLayout value = single ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE;
        MethodHandle function = handle(name, FunctionDescriptor.of(ValueLayout.JAVA_INT,
                value, value, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment first = arena.allocate(value);
            MemorySegment second = arena.allocate(value);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) invoke(function, a, b, first, second, detail);
            if (code != 0) throw SpecialException.read(detail);
            if (single) return new float[] {first.get(ValueLayout.JAVA_FLOAT, 0), second.get(ValueLayout.JAVA_FLOAT, 0)};
            return new double[] {first.get(ValueLayout.JAVA_DOUBLE, 0), second.get(ValueLayout.JAVA_DOUBLE, 0)};
        }
    }

    // Calls rm_special_dirichlet_character_info(q, n, props, detail). Returns {principal, even, order, conductor}.
    static long[] info(int q, int n) {
        MethodHandle function = handle("rm_special_dirichlet_character_info", FunctionDescriptor.of(ValueLayout.JAVA_INT,
                ValueLayout.JAVA_INT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment props = arena.allocate(16, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) invoke(function, q, n, props, detail);
            if (code != 0) throw SpecialException.read(detail);
            long[] result = new long[4];
            for (int i = 0; i < 4; i++) result[i] = Integer.toUnsignedLong(props.getAtIndex(ValueLayout.JAVA_INT, i));
            return result;
        }
    }

    private static final System.Logger LOG =System.getLogger("com.ricemath.special");

    // Calls rm_special_<name>_propagate with n inputs; correlation null means the identity.
    static MeasuredResult propagate(String name, double[] values, double[] stdDevs, double[][] correlation) {
        return propagate(name, values, stdDevs, correlation, null);
    }

    static MeasuredResult propagate(String name, double[] values, double[] stdDevs, double[][] correlation,
            String[] names) {
        int n = values.length;
        if (stdDevs.length != n) {
            throw SpecialException.invalidArray("stdDevs", "must have one entry for each value");
        }
        for (double sd : stdDevs) {
            if (!(sd >= 0.0) || Double.isInfinite(sd)) throw SpecialException.badStdDev(sd);
        }
        if (correlation != null) {
            if (correlation.length != n) throw SpecialException.invalidArray("correlation", "must be n by n");
            for (double[] row : correlation) {
                if (row.length != n) throw SpecialException.invalidArray("correlation", "must be n by n");
            }
        }
        ValueLayout.OfDouble d = ValueLayout.JAVA_DOUBLE;
        MethodHandle function = handle(name, FunctionDescriptor.of(ValueLayout.JAVA_INT,
                ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS,
                ValueLayout.ADDRESS));
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment in = arena.allocate(16L * Math.max(n, 1), 8);
            for (int i = 0; i < n; i++) {
                in.setAtIndex(d, 2L * i, values[i]);
                in.setAtIndex(d, 2L * i + 1, stdDevs[i]);
            }
            MemorySegment corr = MemorySegment.NULL;
            if (correlation != null) {
                corr = arena.allocate(8L * Math.max(n * n, 1), 8);
                for (int i = 0; i < n; i++) {
                    for (int j = 0; j < n; j++) corr.setAtIndex(d, (long) i * n + j, correlation[i][j]);
                }
            }
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment gradient = arena.allocate(8L * Math.max(n, 1), 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (int) invoke(function, in, corr, out, gradient, detail);
            if (code != 0) throw SpecialException.read(detail);
            int note = out.get(ValueLayout.JAVA_INT, 16);
            double[] g = new double[n];
            for (int i = 0; i < n; i++) g[i] = gradient.getAtIndex(d, i);
            java.util.List<String> warnings = new java.util.ArrayList<>();
            String reason = null;
            if (note != 0) {
                String text = describe(note, names);
                if ((note & 255) == 2) reason = text;
                else warnings.add(text);
            }
            MeasuredResult result = new MeasuredResult(out.get(d, 0), out.get(d, 8), g, warnings, reason);
            if (!warnings.isEmpty()) LOG.log(System.Logger.Level.WARNING, "near_limit: " + warnings.get(0));
            return result;
        }
    }

    // Calls rm_special_<name>_propagate with the values and deviations of the measured inputs.
    static MeasuredResult propagateMeasured(String[] names, String name, Measured... args) {
        double[] v = new double[args.length];
        double[] u = new double[args.length];
        for (int i = 0; i < args.length; i++) {
            v[i] = args[i].value();
            u[i] = args[i].stdDev();
        }
        return propagate(name, v, u, null, names);
    }

    // Calls rm_special_<name>_u for methods with no _propagate symbol. order is null or an unsigned integer order.
    // The C library applies the near_limit, corner and jump rules; no gradient is returned.
    static MeasuredResult measuredCall(String[] names, String name, Long order, Measured... args) {
        int lead = order == null ? 0 : 1;
        java.lang.foreign.StructLayout pair = MemoryLayout.structLayout(
                ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE);
        MemoryLayout[] layouts = new MemoryLayout[lead + args.length + 2];
        if (lead == 1) layouts[0] = ValueLayout.JAVA_INT;
        for (int i = 0; i < args.length; i++) layouts[lead + i] = pair;
        layouts[lead + args.length] = ValueLayout.ADDRESS;
        layouts[lead + args.length + 1] = ValueLayout.ADDRESS;
        MethodHandle function = handle(name, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
        ValueLayout.OfDouble d = ValueLayout.JAVA_DOUBLE;
        try (Arena arena = Arena.ofConfined()) {
            Object[] arguments = new Object[layouts.length];
            if (lead == 1) arguments[0] = unsigned(order);
            for (int i = 0; i < args.length; i++) {
                MemorySegment m = arena.allocate(pair);
                m.setAtIndex(d, 0, args[i].value());
                m.setAtIndex(d, 1, args[i].stdDev());
                arguments[lead + i] = m;
            }
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            arguments[lead + args.length] = out;
            arguments[lead + args.length + 1] = detail;
            int code = (int) invoke(function, arguments);
            if (code != 0) throw SpecialException.read(detail);
            int note = out.get(ValueLayout.JAVA_INT, 16);
            java.util.List<String> warnings = new java.util.ArrayList<>();
            String reason = null;
            if (note != 0) {
                String text = describe(note, names);
                if ((note & 255) == 2) reason = text;
                else warnings.add(text);
            }
            MeasuredResult result = new MeasuredResult(out.get(d, 0), out.get(d, 8), new double[0], warnings, reason);
            if (!warnings.isEmpty()) LOG.log(System.Logger.Level.WARNING, "near_limit: " + warnings.get(0));
            return result;
        }
    }

    // Adds the name of the input (position in the order of the plain method) to a note text.
    private static String describe(int note, String[] names) {
        String text = noteText(note);
        int position = (note >> 8) - 1;
        if (names != null && position >= 0 && position < names.length) text += ": " + names[position];
        return text;
    }

    // FFM requires native access; the note text is a static NUL-terminated C string.
    @SuppressWarnings("restricted")
    private static String noteText(int note) {
        MemorySegment address = (MemorySegment) invoke(handle("rm_special_note_text",
                FunctionDescriptor.of(ValueLayout.ADDRESS, ValueLayout.JAVA_INT)), note);
        try (Arena arena = Arena.ofConfined()) {
            return address.reinterpret(256, arena, null).getString(0);
        }
    }

    static int kind(int code) {
        return (int) invoke(handle("rm_special_error_kind",
                FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT)), code);
    }

    // FFM requires native access; paths, descriptors and static strings follow the C ABI.
    @SuppressWarnings("restricted")
    static String string(String name, Object... args) {
        MemoryLayout[] layouts = new MemoryLayout[args.length];
        Arrays.fill(layouts, ValueLayout.JAVA_INT);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment address = (MemorySegment) invoke(handle(name,
                    FunctionDescriptor.of(ValueLayout.ADDRESS, layouts)), args);
            // The C ABI guarantees a static, NUL-terminated string. Copy it before returning.
            return address.reinterpret(name.equals("rm_special_version") ? 128 : 32, arena, null).getString(0);
        }
    }

    static Object invoke(MethodHandle function, Object... args) {
        try {
            return function.invokeWithArguments(args);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new AssertionError("Unexpected FFM invocation failure", error);
        }
    }
}
