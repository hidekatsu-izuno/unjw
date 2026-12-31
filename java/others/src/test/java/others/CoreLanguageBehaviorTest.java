// SPDX-License-Identifier: Apache-2.0

package others;

import java.io.StringReader;
import java.nio.CharBuffer;
import java.time.DayOfWeek;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.atomic.AtomicReference;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class CoreLanguageBehaviorTest {
    @Test
    void characterSlicesPreserveSurrogatePairs() throws Exception {
        CharSequence source = new StringBuilder("a😀z");
        char[] destination = "....".toCharArray();
        source.getChars(1, 3, destination, 1);
        assertEquals(".😀.", new String(destination));
        assertThrows(IndexOutOfBoundsException.class, () -> source.getChars(2, 1, destination, 0));
        assertEquals(0, CharSequence.compare(source, "a😀z"));
        assertTrue(CharSequence.compare(source, "a😀") > 0);
        Readable input = new StringReader("a😀z");
        CharBuffer buffer = CharBuffer.allocate(3);
        assertEquals(3, input.read(buffer));
        assertEquals("a😀", buffer.flip().toString());
        assertTrue(new String().isEmpty());
    }

    @Test
    void primitiveClassNamesAndBooleanOrder() {
        assertSame(int.class, Class.forPrimitiveName("int"));
        assertSame(void.class, Class.forPrimitiveName("void"));
        assertNull(Class.forPrimitiveName("Integer"));
        assertEquals(1231, Boolean.TRUE.hashCode());
        assertTrue(Boolean.FALSE.compareTo(Boolean.TRUE) < 0);
        assertEquals("TRUE", Boolean.TRUE.describeConstable().orElseThrow().constantName());
        assertTrue(Runtime.getRuntime().availableProcessors() >= 1);
    }

    @Test
    void recordEqualityIncludesTypeAndAllComponents() {
        record Pair(int x, int y) {}
        Record pair = new Pair(1, 2);
        assertTrue(pair.equals(new Pair(1, 2)));
        assertFalse(pair.equals(new Pair(2, 1)));
        assertEquals(new Pair(1, 2).hashCode(), pair.hashCode());
        assertEquals("Pair[x=1, y=2]", pair.toString());
    }

    @Test
    void missingEnumValueKeepsTheSuppliedName() {
        var failure = new EnumConstantNotPresentException(DayOfWeek.class, "FUNDAY");
        assertSame(DayOfWeek.class, failure.enumType());
        assertEquals("FUNDAY", failure.constantName());
        assertTrue(failure.getMessage().contains("FUNDAY"));
    }

    @Test
    void exceptionsCanDisableSuppressionAndStackTraces() {
        class Quiet extends RuntimeException {
            Quiet(Throwable cause) { super("quiet", cause, false, false); }
        }
        class Silent extends Throwable {
            Silent() { super("silent", null, false, false); }
        }
        Throwable silent = new Silent();
        Throwable quiet = new Quiet(silent);
        assertSame(silent, quiet.getCause());
        for (Throwable error : List.of(silent, quiet)) {
            error.addSuppressed(new Exception());
            assertEquals(0, error.getSuppressed().length);
            assertSame(error, error.fillInStackTrace());
            assertEquals(0, error.getStackTrace().length);
        }
        var frame = new StackTraceElement("Example", "run", "Example.java", 42);
        assertEquals(frame.hashCode(), new StackTraceElement("Example", "run", "Example.java", 42).hashCode());
    }

    @Test
    void packageLookupUsesTheDefiningLoader() {
        Package current = getClass().getPackage();
        ClassLoader loader = getClass().getClassLoader();
        assertTrue(Arrays.asList(loader.getDefinedPackages()).contains(current));
        assertTrue(Arrays.asList(Package.getPackages()).contains(current));
        assertEquals(current.getName().hashCode(), current.hashCode());
        assertFalse(current.isAnnotationPresent(Deprecated.class));
        assertNull(current.getAnnotation(Deprecated.class));
        assertNull(current.getDeclaredAnnotation(Deprecated.class));
        assertEquals(0, current.getAnnotationsByType(Deprecated.class).length);
        assertEquals(0, current.getDeclaredAnnotationsByType(Deprecated.class).length);
        assertNull(getClass().getModule().getAnnotation(Deprecated.class));
    }

    @Test
    void platformAndVirtualBuildersControlInheritedValues() throws Exception {
        InheritableThreadLocal<String> local = new InheritableThreadLocal<>();
        local.set("parent");
        try {
            var platform = Thread.ofPlatform().name("worker-", 3).daemon(true).inheritInheritableThreadLocals(true);
            var virtual = Thread.ofVirtual().name("task-", 4).inheritInheritableThreadLocals(false);
            AtomicReference<String> first = new AtomicReference<>();
            AtomicReference<String> second = new AtomicReference<>("not started");
            Thread worker = platform.start(() -> first.set(local.get()));
            Thread task = virtual.start(() -> second.set(local.get()));
            worker.join(5000, 0);
            task.join(5000, 0);
            assertFalse(worker.isAlive());
            assertFalse(task.isAlive());
            assertTrue(worker.isDaemon());
            assertEquals("worker-3", worker.getName());
            assertEquals("task-4", task.getName());
            assertEquals("parent", first.get());
            assertNull(second.get());
        } finally {
            local.remove();
        }
    }

    @Test
    void unstartedThreadsHaveTheAssignedGroupAndName() {
        var parent = new ThreadGroup("parent");
        var child = new ThreadGroup(parent, "child");
        assertSame(parent, child.getParent());
        assertTrue(parent.parentOf(child));
        assertEquals(parent.getMaxPriority(), child.getMaxPriority());
        assertTrue(child.toString().contains("child"));
        for (Thread thread : List.of(new Thread(child, "test"), new Thread(child, () -> {}, "test", 0),
                new Thread(child, () -> {}, "test", 0, false))) {
            assertSame(child, thread.getThreadGroup());
            assertEquals("test", thread.getName());
            assertEquals(Thread.State.NEW, thread.getState());
        }
        assertEquals(0, parent.enumerate(new Thread[8], true));
    }
}
