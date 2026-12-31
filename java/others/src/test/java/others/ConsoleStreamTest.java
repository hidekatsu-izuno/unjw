// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.concurrent.TimeUnit;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

class ConsoleStreamTest {
    // Use a separate VM so input is deterministic and never taken from the developer's terminal.
    public static class Probe {
        public static void main(String[] args) throws IOException {
            Console console = Objects.requireNonNull(System.console());
            console.writer().print("tty=" + console.isTerminal() + ",charset=" + console.charset().name());
            console.format("|%s", "a").format(Locale.FRANCE, "|%.1f", 1.5);
            console.printf("|%d", 12).printf(Locale.US, "|%.1f%n", 2.5);
            console.flush();
            String a = console.readLine("first%s", ">");
            String b = console.readLine(Locale.US, "%.1f>", 1.5);
            String c = console.readLine();
            char[] x = console.readPassword("next%s", ">");
            char[] y = console.readPassword(Locale.US, "%.1f>", 3.5);
            char[] z = console.readPassword();
            if (!Arrays.equals(x, "four".toCharArray()) || !Arrays.equals(y, "five".toCharArray())
                    || !Arrays.equals(z, "six".toCharArray())) throw new IOException("input mismatch");
            console.printf("lines=%s,%s,%s;end=%d%n", a, b, c, console.reader().read());
            console.flush();
        }
    }

    @Test void redirectedConsoleFormatsPromptsAndReadsUntilEnd(@TempDir Path directory) throws Exception {
        var executable = Path.of(System.getProperty("java.home"), "bin",
                File.separatorChar == '/' ? "java" : "java.exe").toFile();
        FileFilter runnable = file -> file.canExecute();
        assertTrue(runnable.accept(executable));
        var classes = Path.of(Probe.class.getProtectionDomain().getCodeSource().getLocation().toURI());
        var input = Files.writeString(directory.resolve("input"), "one\ntwo\nthree\nfour\nfive\nsix\n");
        var output = directory.resolve("output");
        var builder = new ProcessBuilder();
        builder.command(List.of(executable.toString(), "--add-modules=jdk.internal.le",
                "-Djdk.console=jdk.internal.le", "-Dstdout.encoding=UTF-8", "-cp", classes.toString(),
                Probe.class.getName()));
        var process = builder.redirectInput(input.toFile()).redirectErrorStream(true)
                .redirectOutput(output.toFile()).start();
        try {
            assertTrue(process.waitFor(15, TimeUnit.SECONDS));
            var log = Files.readString(output, StandardCharsets.UTF_8);
            assertEquals(0, process.exitValue(), log);
            assertTrue(log.contains("tty=false,charset=UTF-8|a|1,5|12|2.5"), log);
            assertTrue(log.contains("lines=one,two,three;end=-1"), log);
        } finally {
            process.destroyForcibly();
        }
    }
}
