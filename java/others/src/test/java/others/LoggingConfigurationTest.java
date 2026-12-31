// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.net.*;
import java.nio.file.*;
import java.util.Properties;
import java.util.concurrent.TimeUnit;
import java.util.logging.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

public class LoggingConfigurationTest {
    public static class Capture extends Handler {
        public Capture() { super(); }
        public void publish(LogRecord record) { System.out.println("push=" + record.getMessage()); }
        public void flush() {}
        public void close() {}
    }

    static class Manager extends LogManager {
        Manager() { super(); }
    }

    // Keep configuration changes and writes to stderr in a fresh VM.
    @SuppressWarnings({"deprecation", "removal"})
    public static void main(String[] args) throws Exception {
        try (var server = new ServerSocket(0, 1, InetAddress.getByName("127.0.0.1"))) {
            server.setSoTimeout(5000);
            var config = new Properties();
            config.setProperty("java.util.logging.FileHandler.pattern", "record.log");
            config.setProperty("java.util.logging.MemoryHandler.target", Capture.class.getName());
            config.setProperty("java.util.logging.MemoryHandler.push", "WARNING");
            config.setProperty("java.util.logging.SocketHandler.host", "127.0.0.1");
            config.setProperty("java.util.logging.SocketHandler.port", Integer.toString(server.getLocalPort()));
            config.setProperty("sample.level", "FINE");
            try (var out = Files.newOutputStream(Path.of("logging.properties"))) {
                config.store(out, null);
            }
            System.setProperty("java.util.logging.config.file", "logging.properties");
            LogManager manager = new Manager();
            manager.checkAccess();
            manager.updateConfiguration(null);
            System.out.println("level=" + manager.getProperty("sample.level"));
            var parent = Logger.getLogger("sample");
            var child = Logger.getLogger("sample.child");
            LoggingMXBean bean = LogManager.getLoggingMXBean();
            System.out.println("parent=" + bean.getParentLoggerName(child.getName()));
            System.out.println("missing=" + bean.getParentLoggerName("absent"));
            java.lang.ref.Reference.reachabilityFence(parent);

            var console = new ConsoleHandler();
            console.publish(new LogRecord(Level.INFO, "from-console"));
            console.close();
            System.err.println("after-close");
            var errors = new ErrorManager();
            errors.error("first-error", null, ErrorManager.WRITE_FAILURE);
            errors.error("ignored-error", null, ErrorManager.WRITE_FAILURE);

            var memory = new MemoryHandler();
            memory.publish(new LogRecord(Level.INFO, "buffered"));
            System.out.println("before-push");
            memory.publish(new LogRecord(Level.WARNING, "trigger"));
            memory.close();

            var file = new FileHandler();
            try { file.publish(new LogRecord(Level.WARNING, "from-file")); }
            finally { file.close(); }

            var socket = new SocketHandler();
            try { socket.publish(new LogRecord(Level.WARNING, "from-socket")); }
            finally { socket.close(); }
            try (var peer = server.accept()) {
                peer.setSoTimeout(5000);
                peer.getInputStream().transferTo(System.out);
            }
        }
    }

    @Test void defaultHandlersUseConfiguredTargetsAndConsoleLeavesStderrOpen(@TempDir Path dir) throws Exception {
        var java = Path.of(System.getProperty("java.home"), "bin", File.separatorChar == '/' ? "java" : "java.exe");
        var classes = Path.of(getClass().getProtectionDomain().getCodeSource().getLocation().toURI());
        var out = dir.resolve("out");
        var err = dir.resolve("err");
        var process = new ProcessBuilder(java.toString(), "-cp", classes.toString(), getClass().getName())
                .directory(dir.toFile()).redirectOutput(out.toFile()).redirectError(err.toFile()).start();
        try {
            assertTrue(process.waitFor(15, TimeUnit.SECONDS));
            String stderr = Files.readString(err);
            assertEquals(0, process.exitValue(), stderr);
            String stdout = Files.readString(out).replace("\r\n", "\n");
            assertTrue(stdout.contains("level=FINE\nparent=sample\nmissing=null"), stdout);
            assertTrue(stdout.contains("before-push\npush=buffered\npush=trigger"), stdout);
            assertTrue(stdout.contains("<message>from-socket</message>"), stdout);
            assertTrue(stderr.contains("from-console"), stderr);
            assertTrue(stderr.contains("after-close"), stderr);
            assertTrue(stderr.contains("first-error"), stderr);
            assertFalse(stderr.contains("ignored-error"), stderr);
            assertTrue(Files.readString(dir.resolve("record.log")).contains("<message>from-file</message>"));
            assertFalse(Files.exists(dir.resolve("record.log.lck")));
        } finally {
            process.destroyForcibly();
        }
    }
}
