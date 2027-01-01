// SPDX-License-Identifier: Apache-2.0
package others;

import java.nio.file.*;
import java.util.List;
import java.util.concurrent.TimeUnit;
import static org.junit.jupiter.api.Assertions.*;

final class IsolatedProvider {
    private IsolatedProvider() {}

    // A temporary classpath root can contain service registrations private to the provider VM.
    static List<String> run(Class<?> entry, Path dir) throws Exception {
        var log = dir.resolve("provider.log");
        var process = IsolatedProbe.mainClass(entry, dir, false)
                .redirectErrorStream(true).redirectOutput(log.toFile()).start();
        try {
            assertTrue(process.waitFor(15, TimeUnit.SECONDS));
            var lines = Files.readAllLines(log);
            assertEquals(0, process.exitValue(), lines.toString());
            lines.stream().filter(line -> line.startsWith("others-invoked\t")).forEach(System.out::println);
            return lines;
        } finally {
            process.destroyForcibly();
        }
    }
}
