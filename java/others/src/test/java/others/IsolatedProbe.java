// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.File;
import java.nio.file.*;
import java.util.*;
import java.util.concurrent.TimeUnit;
import static org.junit.jupiter.api.Assertions.*;

final class IsolatedProbe {
    private IsolatedProbe() {}

    static void run(Class<?> entry, Path dir, List<String> prefix, List<String> options) throws Exception {
        var cmd = new ArrayList<>(prefix);
        cmd.add(Path.of(System.getProperty("java.home"), "bin", File.separatorChar == '/' ? "java" : "java.exe").toString());
        cmd.addAll(options);
        cmd.addAll(List.of("-Dothers.audit=" + Boolean.getBoolean("others.audit"),
                "-cp", System.getProperty("java.class.path"), entry.getName(), dir.toString()));
        var log = dir.resolve("host.log");
        var process = new ProcessBuilder(cmd).redirectErrorStream(true).redirectOutput(log.toFile()).start();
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
