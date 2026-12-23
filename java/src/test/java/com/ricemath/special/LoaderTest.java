package com.ricemath.special;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Map;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Exercise loader selection in independent JVMs so each test starts unloaded. */
public final class LoaderTest {
    private LoaderTest() {}

    private static void child(String classPath, Map<String, String> properties,
            String environmentLibrary, String mode, String... libraryDirectory) throws Exception {
        var command = new ArrayList<String>();
        command.add(Path.of(System.getProperty("java.home"), "bin", "java").toString());
        command.add("--enable-native-access=ALL-UNNAMED");
        properties.forEach((key, value) -> command.add("-D" + key + "=" + value));
        command.add("-cp");
        command.add(classPath);
        command.add(LoaderTest.class.getName());
        command.add(mode);
        var builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_SPECIAL_LIB");
        if (environmentLibrary != null) builder.environment().put("RICEMATH_SPECIAL_LIB", environmentLibrary);
        for (String key : new String[] {"LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH", "JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS"}) {
            builder.environment().remove(key);
        }
        if (libraryDirectory.length != 0) builder.environment().put("LD_LIBRARY_PATH", libraryDirectory[0]);
        Process process = builder.start();
        if (!process.waitFor(10, TimeUnit.SECONDS)) {
            process.destroyForcibly();
            throw new AssertionError("loader subprocess timeout");
        }
        String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if (process.exitValue() != 0 || !output.contains("loader probe ok")) throw new AssertionError(command + "\n" + output);
    }

    private static void add(JarOutputStream jar, Path source, String name) throws IOException {
        jar.putNextEntry(new JarEntry(name));
        Files.copy(source, jar);
        jar.closeEntry();
    }

    /** Run loader tests, or a single subprocess probe.
     * @param args native library path, or the internal probe mode
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        if (args[0].equals("probe")) {
            if (Special.gamma(5.0) != 24.0) throw new AssertionError("loaded library result");
            System.out.println("loader probe ok");
            return;
        }
        if (args[0].equals("missing") || args[0].equals("platform")) {
            try { Special.version(); throw new AssertionError("missing library accepted"); }
            catch (UnsatisfiedLinkError error) {
                String message = error.getMessage();
                if (args[0].equals("platform") && !message.contains("linux-unsupported")) {
                    throw new AssertionError("missing platform diagnostic: " + message);
                }
                if (!message.contains("ricemath.special.lib") || !message.contains(System.mapLibraryName("ricemath_special_capi"))) {
                    throw new AssertionError("loader diagnostic: " + message);
                }
            }
            System.out.println("loader probe ok");
            return;
        }
        String library = Path.of(args[0]).toAbsolutePath().toString();
        String classes = System.getProperty("java.class.path");
        String missing = Path.of("target/java/does-not-exist", System.mapLibraryName("ricemath_special_capi")).toAbsolutePath().toString();
        child(classes, Map.of("ricemath.special.lib", library), missing, "probe");
        child(classes, Map.of(), library, "probe");
        child(classes, Map.of("ricemath.special.lib", ""), library, "probe");
        child(classes, Map.of("ricemath.special.lib", missing), library, "missing");
        child(classes, Map.of(), missing, "missing");
        String directory = Path.of(library).getParent().toString();
        child(classes, Map.of("java.library.path", directory), null, "probe", directory);
        Path jarPath = Path.of("target/java/loader-test.jar");
        Files.createDirectories(jarPath.getParent());
        try (var jar = new JarOutputStream(Files.newOutputStream(jarPath))) {
            for (String entry : classes.split(java.util.regex.Pattern.quote(java.io.File.pathSeparator))) {
                try (var files = Files.walk(Path.of(entry))) {
                    for (Path file : files.filter(Files::isRegularFile).filter(p -> p.toString().endsWith(".class")).toList()) {
                        add(jar, file, Path.of(entry).relativize(file).toString().replace('\\', '/'));
                    }
                }
            }
            add(jar, Path.of(library), "native/" + (System.getProperty("os.name").startsWith("Mac") ? "macos" : System.getProperty("os.name").startsWith("Windows") ? "windows" : "linux") + "-" + (System.getProperty("os.arch").equals("aarch64") ? "aarch64" : "x86_64") + "/" + System.mapLibraryName("ricemath_special_capi"));
        }
        Path temporary = Files.createTempDirectory(Path.of("target/java"), "loader-cleanup-");
        child(jarPath.toString(), Map.of("java.io.tmpdir", temporary.toAbsolutePath().toString(),
                "java.library.path", ""), null, "probe");
        try (var files = Files.list(temporary)) {
            if (files.findAny().isPresent()) throw new AssertionError("extraction directory was not cleaned");
        }
        Files.delete(temporary);
        child(jarPath.toString(), Map.of("os.name", "Linux", "os.arch", "unsupported"), null, "platform");
        child(jarPath.toString(), Map.of("ricemath.special.lib", missing), null, "missing");
        System.out.println("loader: property, environment, packed jar, system path and diagnostics");
    }
}
