package openjdk;

import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

public abstract class JstatCase {
    protected List<String> jstat(String... args) throws Exception {
        var command = new ArrayList<>(List.of(
                Path.of(System.getProperty("java.home"), "bin", "jstat").toString(),
                "-J-XX:+UsePerfData", "-J-Duser.language=en", "-J-Duser.country=en"));
        command.addAll(List.of(args));
        var process = new ProcessBuilder(command).redirectErrorStream(true).start();
        try (var reader = process.inputReader()) {
            var lines = reader.lines().toList();
            process.waitFor();
            return lines;
        } finally {
            process.destroyForcibly();
        }
    }
}
