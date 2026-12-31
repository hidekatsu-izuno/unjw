// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.lang.management.*;
import java.nio.charset.StandardCharsets;
import java.time.Duration;
import java.util.Arrays;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class RuntimeSnapshotTest {
    @Test void operatingSystemAndProcessSnapshotsAgreeWithTheRunningVm() {
        var os = ManagementFactory.getOperatingSystemMXBean();
        assertEquals(System.getProperty("os.name"), os.getName());
        assertEquals(System.getProperty("os.arch"), os.getArch());
        assertEquals(System.getProperty("os.version"), os.getVersion());
        assertEquals(Runtime.getRuntime().availableProcessors(), os.getAvailableProcessors());
        assertTrue(Double.isFinite(os.getSystemLoadAverage()));
        var process = ProcessHandle.current();
        assertEquals(process.pid(), ManagementFactory.getRuntimeMXBean().getPid());
        ProcessHandle.Info before = process.info();
        before.user().ifPresent(user -> {
            assertFalse(user.isBlank());
            assertEquals(user, process.info().user().orElseThrow());
        });
        before.totalCpuDuration().ifPresent(cpu -> {
            assertFalse(cpu.isNegative());
            assertTrue(cpu.compareTo(process.info().totalCpuDuration().orElseThrow()) <= 0);
        });
    }

    @Test void depthLimitChangesOnlyTheStackInTheCurrentThreadSnapshot() {
        var threads = ManagementFactory.getThreadMXBean();
        var current = Thread.currentThread();
        var id = current.threadId();
        var info = threads.getThreadInfo(new long[]{id, Long.MAX_VALUE}, false, false, 0);
        assertNull(info[1]);
        assertEquals(0, info[0].getStackTrace().length);
        assertEquals(current.isDaemon(), info[0].isDaemon());
        assertEquals(current.getPriority(), info[0].getPriority());
        var dump = threads.dumpAllThreads(false, false, 1);
        var active = Arrays.stream(dump).filter(t -> t.getThreadId() == id).findFirst().orElseThrow();
        assertEquals(1, active.getStackTrace().length);
        assertEquals(info[0].getThreadName(), active.getThreadName());
        assertThrows(IllegalArgumentException.class, () -> threads.dumpAllThreads(false, false, -1));
    }

    static class Bytes extends Number {
        final long value;
        Bytes(long value) { super(); this.value = value; }
        public int intValue() { return (int) value; }
        public long longValue() { return value; }
        public float floatValue() { return value; }
        public double doubleValue() { return value; }
    }

    @Test void memorySummaryTruncatesPartialKilobytesAndRetainsUnknownLimits() {
        assertEquals("Heap memory", MemoryType.HEAP.toString());
        assertEquals("Non-heap memory", MemoryType.NON_HEAP.toString());
        var used = new Bytes(1537);
        assertEquals(1, used.byteValue());
        assertEquals(1537, used.shortValue());
        var memory = new MemoryUsage(0, used.longValue(), 2048, -1);
        assertEquals("init = 0(0K) used = 1537(1K) committed = 2048(2K) max = -1(-1K)", memory.toString());
    }

    static class Completed extends Process {
        final InputStream data = new ByteArrayInputStream("終了\n".getBytes(StandardCharsets.UTF_8));
        Completed() { super(); }
        public InputStream getInputStream() { return data; }
        public InputStream getErrorStream() { return InputStream.nullInputStream(); }
        public OutputStream getOutputStream() { return OutputStream.nullOutputStream(); }
        public int exitValue() { return 7; }
        public int waitFor() { return exitValue(); }
        public void destroy() { fail("already exited"); }
    }

    @Test void completedProcessRetainsTheReaderCharsetAndNeedsNoWait() throws Exception {
        var task = new Completed();
        assertFalse(task.isAlive());
        assertTrue(task.waitFor(Duration.ZERO));
        try (var reader = task.inputReader(StandardCharsets.UTF_8)) {
            assertSame(reader, task.inputReader(StandardCharsets.UTF_8));
            assertEquals("終了", reader.readLine());
            assertNull(reader.readLine());
            assertThrows(IllegalStateException.class, () -> task.inputReader(StandardCharsets.US_ASCII));
        }
    }

    static class Logs extends System.LoggerFinder {
        Logs() { super(); }
        public System.Logger getLogger(String name, Module module) {
            return System.LoggerFinder.getLoggerFinder().getLogger(name, module);
        }
    }

    @Test void localizedLoggerDelegatesTheNameAndLogLevel() {
        var logs = new Logs();
        var module = getClass().getModule();
        var bundle = new java.util.ListResourceBundle() {
            protected Object[][] getContents() { return new Object[][]{{"entry", "message"}}; }
        };
        var direct = logs.getLogger("others.runtime", module);
        var localized = logs.getLocalizedLogger("others.runtime", bundle, module);
        assertEquals(direct.getName(), localized.getName());
        for (var level : System.Logger.Level.values())
            assertEquals(direct.isLoggable(level), localized.isLoggable(level));
    }
}
