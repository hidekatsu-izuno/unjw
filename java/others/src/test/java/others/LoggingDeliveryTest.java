// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.time.Instant;
import java.util.logging.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

class LoggingDeliveryTest {
    private static final Formatter LINE = new Line();

    private static class Line extends Formatter {
        Line() { super(); }
        public String format(LogRecord record) {
            return record.getLevel().toString() + " " + formatMessage(record) + "\n";
        }
    }

    private static class Switchable extends StreamHandler {
        Switchable(OutputStream output) { super(output, LINE); }
        void redirect(OutputStream output) { super.setOutputStream(output); }
    }

    @Test void redirectFlushesPreviousStreamAndKeepsFilter() {
        var first = new ByteArrayOutputStream();
        var second = new ByteArrayOutputStream();
        var streams = new Switchable(first);
        Handler handler = streams;
        Filter filter = record -> record.getMessage().startsWith("ok");
        handler.setFilter(filter);
        assertSame(filter, handler.getFilter());
        var ignored = new LogRecord(Level.WARNING, "ignore");
        assertFalse(handler.getFilter().isLoggable(ignored));
        handler.publish(ignored);
        handler.publish(new LogRecord(Level.INFO, "ok first"));
        streams.redirect(second);
        assertEquals("INFO ok first\n", first.toString(StandardCharsets.UTF_8));
        handler.publish(new LogRecord(Level.WARNING, "ok second"));
        handler.flush();
        assertEquals("WARNING ok second\n", second.toString(StandardCharsets.UTF_8));
        streams.close();
        handler.publish(new LogRecord(Level.SEVERE, "ok after close"));
        assertEquals("WARNING ok second\n", second.toString(StandardCharsets.UTF_8));
    }

    @Test void ringBufferPushesOnlyTheNewestRecordsAtThreshold() {
        var output = new ByteArrayOutputStream();
        var stream = new StreamHandler(output, LINE);
        var memory = new MemoryHandler(stream, 2, Level.WARNING);
        Handler target = memory;
        var first = new LogRecord(Level.INFO, "first");
        assertTrue(memory.isLoggable(first));
        target.publish(first);
        target.publish(new LogRecord(Level.INFO, "second"));
        target.flush();
        assertEquals(0, output.size());
        target.publish(new LogRecord(Level.WARNING, "last"));
        target.close();
        assertEquals("INFO second\nWARNING last\n", output.toString(StandardCharsets.UTF_8));
        assertFalse(memory.isLoggable(first));
    }

    @Test void fileRotationRetainsPreviousGenerationAndReleasesLock(@TempDir Path root) throws Exception {
        var file = new FileHandler(root.resolve("test-%g.log").toString(), 10, 2, false);
        try {
            file.setFormatter(LINE);
            file.publish(new LogRecord(Level.INFO, "rotate"));
            file.publish(new LogRecord(Level.INFO, "x"));
        } finally {
            file.close();
        }
        assertEquals("INFO rotate\n", Files.readString(root.resolve("test-1.log")));
        assertEquals("INFO x\n", Files.readString(root.resolve("test-0.log")));
        assertFalse(Files.exists(root.resolve("test-0.log.lck")));
    }

    @Test void instantAndLongThreadIdSurviveSerialization() throws Exception {
        var message = new LogRecord(Level.INFO, "value {0}");
        message.setParameters(new Object[]{"A"});
        var instant = Instant.ofEpochSecond(3, 123456789);
        message.setInstant(instant);
        long threadId = (1L << 40) + 9;
        message.setLongThreadID(threadId);
        var bytes = new ByteArrayOutputStream();
        try (var out = new ObjectOutputStream(bytes)) { out.writeObject(message); }
        try (var in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            var copy = (LogRecord) in.readObject();
            assertEquals(threadId, copy.getLongThreadID());
            assertEquals(instant, copy.getInstant());
            assertEquals("INFO value A\n", LINE.format(copy));
        }
    }
}
