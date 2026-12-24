package com.ricemath.special;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.net.URI;
import java.net.URLClassLoader;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import javax.tools.JavaCompiler;
import javax.tools.JavaFileObject;
import javax.tools.SimpleJavaFileObject;
import javax.tools.ToolProvider;

/**
 * Scenario 'Plain calls stay unambiguous': plain calls with double, float and integer literals
 * compile without a cast, and the results have the bits of the exact-typed plain methods.
 */
public final class PlainAmbiguityTest {
    private PlainAmbiguityTest() {}

    private static final String SOURCE = String.join("\n",
            "import com.ricemath.special.Special;",
            "public class PlainCalls {",
            "    public static long[] run() {",
            "        double d = 0.75;",
            "        float f = 0.75f;",
            "        return new long[] {",
            "            Double.doubleToLongBits(Special.gamma(d)),",
            "            Double.doubleToLongBits(Special.gamma(2.5)),",
            "            Double.doubleToLongBits(Special.gamma(5)),",
            "            Float.floatToIntBits(Special.gamma(f)),",
            "            Float.floatToIntBits(Special.gamma(2.5f)),",
            "            Double.doubleToLongBits(Special.erf(d)),",
            "            Float.floatToIntBits(Special.erf(f)),",
            "            Double.doubleToLongBits(Special.beta(d, 1.5)),",
            "            Float.floatToIntBits(Special.beta(f, 1.5f)),",
            "            Double.doubleToLongBits(Special.erfInv(d)),",
            "            Float.floatToIntBits(Special.erfInv(f)),",
            "            Double.doubleToLongBits(Special.polygamma(1, d)),",
            "            Float.floatToIntBits(Special.polygamma(1, f)),",
            "        };",
            "    }",
            "}");

    private static final class Source extends SimpleJavaFileObject {
        Source() {
            super(URI.create("string:///PlainCalls.java"), Kind.SOURCE);
        }

        @Override
        public CharSequence getCharContent(boolean ignoreEncodingErrors) {
            return SOURCE;
        }
    }

    private static void require(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a test fails
     */
    public static void main(String[] args) throws Exception {
        JavaCompiler compiler = ToolProvider.getSystemJavaCompiler();
        require(compiler != null, "no compiler");
        Path out = Files.createTempDirectory("plaincalls");
        ByteArrayOutputStream log = new ByteArrayOutputStream();
        String classPath = Special.class.getProtectionDomain().getCodeSource().getLocation().getPath();
        // No cast and no type hint: the compiler must choose each overload by itself.
        JavaCompiler.CompilationTask task = compiler.getTask(new java.io.PrintWriter(log, true), null, null,
                List.of("--release", "22", "-Xlint:all", "-Werror", "-cp", classPath, "-d", out.toString()), null,
                List.<JavaFileObject>of(new Source()));
        require(task.call(), "plain calls do not compile: " + log);
        long[] got;
        try (URLClassLoader loader = new URLClassLoader(new java.net.URL[] {out.toUri().toURL()},
                Special.class.getClassLoader())) {
            got = (long[]) loader.loadClass("PlainCalls").getMethod("run").invoke(null);
        } finally {
            Files.deleteIfExists(out.resolve("PlainCalls.class"));
            Files.deleteIfExists(out);
        }
        double d = 0.75;
        float f = 0.75f;
        long[] want = {
            Double.doubleToLongBits(Special.gamma(d)),
            Double.doubleToLongBits(Special.gamma(2.5)),
            Double.doubleToLongBits(Special.gamma(5.0)),
            Float.floatToIntBits(Special.gamma(f)),
            Float.floatToIntBits(Special.gamma(2.5f)),
            Double.doubleToLongBits(Special.erf(d)),
            Float.floatToIntBits(Special.erf(f)),
            Double.doubleToLongBits(Special.beta(d, 1.5)),
            Float.floatToIntBits(Special.beta(f, 1.5f)),
            Double.doubleToLongBits(Special.erfInv(d)),
            Float.floatToIntBits(Special.erfInv(f)),
            Double.doubleToLongBits(Special.polygamma(1L, d)),
            Float.floatToIntBits(Special.polygamma(1L, f)),
        };
        require(got.length == want.length, "length");
        for (int i = 0; i < want.length; i++) {
            require(got[i] == want[i], "bits differ at " + i + ": " + got[i] + " vs " + want[i]);
        }
        require(Special.gamma(5.0) == 24.0, "gamma(5)");
        require(new File(classPath).exists(), "class path");
        System.out.println("PlainAmbiguityTest ok");
    }
}
