// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.locks.AbstractOwnableSynchronizer;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class TaskDispatchTest {
    static class Inline extends AbstractExecutorService {
        private boolean stopped;
        Inline() { super(); }
        public void execute(Runnable task) {
            if (stopped) throw new RejectedExecutionException();
            task.run();
        }
        public void shutdown() { stopped = true; }
        public List<Runnable> shutdownNow() { shutdown(); return List.of(); }
        public boolean isShutdown() { return stopped; }
        public boolean isTerminated() { return stopped; }
        public boolean awaitTermination(long wait, TimeUnit unit) { return stopped; }
    }

    static class Owner extends AbstractOwnableSynchronizer {
        Owner() { super(); }
        Thread current() { return getExclusiveOwnerThread(); }
        void run(Runnable command) {
            if (current() != null) throw new IllegalStateException();
            setExclusiveOwnerThread(Thread.currentThread());
            try { command.run(); }
            finally { setExclusiveOwnerThread(null); }
        }
    }

    @Test void failedTaskReleasesOwnershipAndDoesNotStopExecutor() throws Exception {
        var lock = new Owner();
        var executor = new Inline();
        try (executor) {
            var task = executor.submit(() -> lock.run(() -> {
                assertSame(Thread.currentThread(), lock.current());
                lock.run(() -> fail("nested entry"));
            }));
            assertInstanceOf(IllegalStateException.class, assertThrows(ExecutionException.class, task::get).getCause());
            assertNull(lock.current());
            assertEquals(7, executor.submit(() -> 7).get());
        }
        assertThrows(RejectedExecutionException.class, () -> executor.submit(() -> 1));
    }

    static class Deferred extends ForkJoinTask<Object> {
        private Object result;
        Deferred() { super(); }
        protected void setRawResult(Object value) { InvocationEvidence.callback(); result = value; }
        public Object getRawResult() { return result; }
        protected boolean exec() {
            InvocationEvidence.callback();
            complete("ready");
            return false;
        }
    }

    static class ConsumerTask extends RecursiveTask<Object> {
        final Deferred dependency = new Deferred();
        ConsumerTask() { super(); }
        protected Object compute() {
            InvocationEvidence.callback();
            return dependency.invoke();
        }
    }

    @Test void explicitCompletionBeforeExecReturnsPublishesResultToEnclosingTask() {
        var task = new ConsumerTask();
        assertNull(task.dependency.getRawResult());
        assertEquals("ready", task.invoke());
        assertTrue(task.dependency.isCompletedNormally());
        assertEquals("ready", task.dependency.join());
        task.dependency.complete("updated");
        assertEquals("updated", task.dependency.join());
        assertEquals("ready", task.join());
    }

    static class AsyncFailure extends CompletionException {
        AsyncFailure() { super(); }
        AsyncFailure(String message) { super(message); }
    }
    static class BlockingFailure extends ExecutionException {
        BlockingFailure() { super(); }
        BlockingFailure(String message) { super(message); }
    }

    @Test void delayedCausesArePreservedAndCanOnlyBeAssignedOnce() {
        for (var failure : List.of(new AsyncFailure(), new BlockingFailure())) {
            assertNull(failure.getMessage());
            var cause = new IllegalArgumentException();
            failure.initCause(cause);
            assertSame(cause, failure.getCause());
            assertThrows(IllegalStateException.class, () -> failure.initCause(null));
        }
        var failure = new AsyncFailure("async");
        var blocked = new BlockingFailure("blocking");
        failure.initCause(blocked);
        var future = CompletableFuture.failedFuture(failure);
        assertSame(failure, assertThrows(CompletionException.class, future::join));
        var wrapped = assertThrows(ExecutionException.class, future::get);
        assertSame(blocked, wrapped.getCause());
        assertEquals("blocking", blocked.getMessage());
        assertEquals("async", failure.getMessage());
    }

    @Test void bitExtractionHonorsRequestedWidth() throws Exception {
        var next = ThreadLocalRandom.class.getDeclaredMethod("next", int.class);
        next.setAccessible(true);
        for (int bits : new int[]{1, 8, 16, 31}) {
            for (int i = 0; i < 32; i++) {
                int value = (int) next.invoke(ThreadLocalRandom.current(), bits);
                assertTrue(value >= 0 && value < (1L << bits));
            }
        }
        InvocationEvidence.record(next);
    }
}
