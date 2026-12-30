package openjdk;

import java.io.ByteArrayOutputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import javax.tools.ToolProvider;
import org.junit.jupiter.api.io.TempDir;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assumptions.assumeTrue;

public abstract class CompilerCase {
    @TempDir protected Path output;

    private Path src;
    private String[] exports = {};
    private boolean external;

    private static void requireReference(String reason) {
        assumeTrue(Boolean.getBoolean("unjw.reference"), reason);
    }

    protected void useJavacProcess(String... exports) {
        requireReference("Requires an external javac process with JDK-specific options");
        external = true;
        this.exports = exports;
    }

    protected void assemble(String kind, String... files) throws Exception {
        requireReference("Requires the external java launcher for asmtools");
        Path tools = Path.of(org.openjdk.asmtools.Main.class.getProtectionDomain()
                .getCodeSource().getLocation().toURI());
        var command = new ArrayList<>(java.util.List.of(
                Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                "-jar", tools.toString(), kind, "-d", output.toString()));
        command.addAll(java.util.List.of(files));
        var process = new ProcessBuilder(command).directory(src.toFile()).redirectErrorStream(true).start();
        try (var stream = process.getInputStream()) {
            var log = new String(stream.readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
            assertEquals(0, process.waitFor(), log);
        } finally {
            process.destroyForcibly();
        }
    }

    protected void rewriteLatin1(String name) throws Exception {
        Path file = src.resolve(name);
        Files.writeString(file, Files.readString(file), java.nio.charset.StandardCharsets.ISO_8859_1);
    }

    protected void cleanClass(String name) throws Exception {
        Files.delete(output.resolve(name.replace('.', '/') + ".class"));
    }

    protected void prepare(String directory) throws Exception {
        src = Files.createDirectories(output.resolve(directory));
    }

    protected void fixture(String name, String... content) throws Exception {
        Path path = src.resolve(name).normalize();
        if (!path.startsWith(output)) throw new IllegalArgumentException(name);
        Files.createDirectories(path.getParent());
        Files.writeString(path, String.join("", content));
    }

    protected void helper(String name) throws Exception {
        var root = Path.of(System.getProperty("compiler.fixtures", "openjdk/src/test/resources/compiler"));
        fixture(name, Files.readString(root.resolve(name)));
    }

    protected void checkCompile(boolean negative, String reference,
                                String... arguments) throws Exception {
        var args = java.util.Arrays.asList(arguments);
        boolean patchBase = args.stream().anyMatch(a -> a.startsWith("java/lang/"));
        if (reference != null || args.contains("-XDrawDiagnostics")) {
            requireReference("Requires OpenJDK javac diagnostics");
        }
        if (args.stream().anyMatch(a -> a.startsWith("-XD") || a.startsWith("-Xplugin:"))) {
            requireReference("Requires javac internal options or compiler plugins");
        }
        if (patchBase || args.contains("--patch-module")) {
            requireReference("Requires JDK module patching");
        }
        if (args.contains("-processor") || args.contains("-proc:only") || args.contains("-proc:full")) {
            requireReference("Requires javac annotation processing rounds");
        }
        var options = new ArrayList<String>();
        if (patchBase) {
            options.add("--patch-module");
            options.add("java.base=" + src);
        }
        options.add("-d");
        options.add(output.toString());
        options.add("-classpath");
        // Surefire also lists the absent main output of test-only modules.
        // A missing classpath entry changes diagnostics under -Xlint:path.
        var classpath = new java.util.StringJoiner(java.io.File.pathSeparator);
        classpath.add(output.toString());
        for (String entry : System.getProperty("java.class.path").split(java.io.File.pathSeparator)) {
            if (Files.exists(Path.of(entry))) classpath.add(entry);
        }
        // The runtime may supply optional platform classes as separate archives.
        String extra = System.getProperty("compiler.classpath");
        if (extra != null && !extra.isEmpty()) classpath.add(extra);
        options.add(classpath.toString());
        if (!args.contains("--module-source-path") && !args.contains("--source-path")
                && !args.contains("-sourcepath")) {
            options.add("-sourcepath");
            options.add(src.toString());
        }
        if (java.util.Arrays.stream(exports).anyMatch(e -> e.startsWith("jdk.jdeps/"))) {
            options.add("--add-modules=jdk.jdeps");
        }
        for (var export : exports) {
            options.add("-J--add-exports=" + export + "=ALL-UNNAMED");
            if (!args.contains("--release")) {
                options.add("--add-exports=" + export + "=ALL-UNNAMED");
            }
        }
        for (String argument : arguments) {
            String value = argument.replace("${jdk.version}", Integer.toString(Runtime.version().feature()))
                                   .replace("${test.src}", src.toString())
                                   .replace("${test.classes}", output.toString());
            options.add(!external && value.endsWith(".java") && !value.startsWith("-")
                ? src.resolve(value).toString() : value);
        }
        int status;
        String actual;
        if (external) {
            var command = new ArrayList<String>();
            command.add(Path.of(System.getProperty("java.home"), "bin", "javac").toString());
            command.add("-J-Duser.language=en");
            command.add("-J-Duser.country=US");
            command.add("-J-Dtest.src=" + src);
            command.add("-J-Dtest.classes=" + output);
            command.addAll(options);
            var child = new ProcessBuilder(command).directory(src.toFile())
                    .redirectErrorStream(true).start();
            try (var stream = child.getInputStream()) {
                actual = new String(stream.readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
                status = child.waitFor();
            } finally {
                child.destroyForcibly();
            }
        } else {
            var diagnostics = new ByteArrayOutputStream();
            status = ToolProvider.getSystemJavaCompiler().run(null, diagnostics, diagnostics,
                    options.toArray(String[]::new));
            actual = diagnostics.toString();
        }
        assertEquals(negative ? 1 : 0, status, actual);
        if (reference != null) {
            // Compare complete diagnostic lines, including whitespace and line numbers.
            assertEquals(Files.readAllLines(src.resolve(reference)), actual.lines().toList());
        }
    }
}
