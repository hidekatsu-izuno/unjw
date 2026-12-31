// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.IOException;
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ThreadContextBehaviorTest {
    @Test void inheritedValueIsCapturedAtConstructionAndCopiedOnMutation() throws Exception {
        class History extends InheritableThreadLocal<List<String>> {
            protected List<String> initialValue() {
                assertNull(super.initialValue());
                return new ArrayList<>();
            }
            protected List<String> childValue(List<String> parent) {
                return new ArrayList<>(super.childValue(parent));
            }
        }
        var history = new History();
        try {
            history.get().add("initial");
            var result = new FutureTask<>(() -> {
                history.get().add("child");
                return history.get();
            });
            var child = Thread.ofPlatform().unstarted(result);
            history.get().add("parent");
            child.start();
            assertEquals(List.of("initial", "child"), result.get(5, TimeUnit.SECONDS));
            assertEquals(List.of("initial", "parent"), history.get());
        } finally {
            history.remove();
        }
    }

    @Test void checkedExceptionRestoresOuterBinding() throws Exception {
        ScopedValue<String> key = ScopedValue.newInstance();
        ScopedValue.CallableOp<String, IOException> read = () -> {
            if (key.get().equals("inner")) throw new IOException(key.get());
            return key.get();
        };
        var value = ScopedValue.where(key, "outer").call(() -> {
            var failure = assertThrows(IOException.class, () -> ScopedValue.where(key, "inner").call(read));
            assertEquals("inner", failure.getMessage());
            return read.call();
        });
        assertEquals("outer", value);
        assertFalse(key.isBound());
    }

    @Test @SuppressWarnings("removal")
    void uncaughtFailurePropagatesThroughParentGroup() throws Exception {
        var observed = new CompletableFuture<Throwable>();
        var origin = new AtomicReference<Thread>();
        Thread.UncaughtExceptionHandler sink = (source, failure) -> {
            origin.set(source);
            observed.complete(failure);
        };
        var parent = new ThreadGroup("collector") {
            public void uncaughtException(Thread thread, Throwable failure) {
                sink.uncaughtException(thread, failure);
            }
        };
        parent.setDaemon(true);
        var group = new ThreadGroup(parent, "worker") {
            public void uncaughtException(Thread thread, Throwable failure) {
                super.uncaughtException(thread, failure);
            }
        };
        assertTrue(group.isDaemon());
        group.setDaemon(false);
        assertTrue(parent.isDaemon());
        assertFalse(group.isDaemon());
        var failure = new IllegalStateException("worker");
        Thread worker = new Thread(group, () -> { throw failure; });
        worker.start();
        assertSame(failure, observed.get(5, TimeUnit.SECONDS));
        assertSame(worker, origin.get());
    }

    @Test void removingOneClassValueLeavesOtherMappingsIntact() {
        class Index extends ClassValue<Object> {
            int next;
            Index() { super(); }
            protected Object computeValue(Class<?> type) {
                InvocationEvidence.callback();
                return type.getSimpleName() + ++next;
            }
        }
        var index = new Index();
        assertEquals("String1", index.get(String.class));
        assertEquals("Integer2", index.get(Integer.class));
        assertEquals("String1", index.get(String.class));
        index.remove(String.class);
        assertEquals("String3", index.get(String.class));
        assertEquals("Integer2", index.get(Integer.class));
    }

    @Test void enumDescriptionNamesTheDeclaringTypeAndConstant() throws Exception {
        var descriptor = Thread.State.RUNNABLE.describeConstable().orElseThrow();
        assertEquals("EnumDesc[Thread$State.RUNNABLE]", descriptor.toString());
        assertSame(Thread.State.RUNNABLE, descriptor.resolveConstantDesc(java.lang.invoke.MethodHandles.lookup()));
    }
}
