// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.File;
import java.nio.file.*;
import java.util.*;
import java.util.concurrent.TimeUnit;
import static org.junit.jupiter.api.Assertions.*;

final class IsolatedProbe {
    private IsolatedProbe() {}

    // Each Wasm image has one entry point and a fixed class path. Supply the
    // image with its service descriptors already bundled for the isolated VM.
    static ProcessBuilder image(Class<?> entry, Path dir, boolean loopback) {
        String image = System.getProperty("others.unjw.image." + entry.getName());
        if (image == null) return null;
        var cmd = new ArrayList<>(List.of("unjw", "run", "--allow-process", "",
                "--allow-dir", dir.toAbsolutePath() + "::.",
                "-Dothers.audit=" + Boolean.getBoolean("others.audit")));
        String cache = System.getProperty("others.unjw.cache");
        if (cache != null) cmd.addAll(List.of("--aot-cache-dir", cache));
        if (loopback) cmd.addAll(List.of("--allow-incoming", "127.0.0.1", "--allow-outgoing", "127.0.0.1"));
        cmd.addAll(List.of(image, "--", "."));
        return new ProcessBuilder(cmd);
    }

    static ProcessBuilder mainClass(Class<?> entry, Path dir, boolean loopback, String... options) throws Exception {
        var image = image(entry, dir, loopback);
        if (image != null) return image;
        var java = Path.of(System.getProperty("java.home"), "bin", File.separatorChar == '/' ? "java" : "java.exe");
        var classes = Path.of(entry.getProtectionDomain().getCodeSource().getLocation().toURI());
        var cmd = new ArrayList<>(List.of(java.toString(), "-Dothers.audit=" + Boolean.getBoolean("others.audit")));
        cmd.addAll(List.of(options));
        cmd.addAll(List.of("-cp", dir + File.pathSeparator + classes, entry.getName()));
        return new ProcessBuilder(cmd);
    }

    static void run(Class<?> entry, Path dir, List<String> prefix, List<String> options) throws Exception {
        var builder = prefix.isEmpty() && options.isEmpty() ? image(entry, dir, false) : null;
        if (builder == null) {
            var cmd = new ArrayList<>(prefix);
            cmd.add(Path.of(System.getProperty("java.home"), "bin", File.separatorChar == '/' ? "java" : "java.exe").toString());
            cmd.addAll(options);
            cmd.addAll(List.of("-Dothers.audit=" + Boolean.getBoolean("others.audit"),
                    "-cp", System.getProperty("java.class.path"), entry.getName(), dir.toString()));
            builder = new ProcessBuilder(cmd);
        }
        var log = dir.resolve("host.log");
        var process = builder.redirectErrorStream(true).redirectOutput(log.toFile()).start();
        try {
            assertTrue(process.waitFor(25, TimeUnit.SECONDS));
            var output = Files.readAllLines(log);
            assertEquals(0, process.exitValue(), output.toString());
            assertTrue(output.contains("probe complete"));
            output.stream().filter(line -> line.startsWith("others-invoked\t") || line.startsWith("others-instance\t")).forEach(System.out::println);
        } finally {
            process.destroyForcibly();
        }
    }
}
