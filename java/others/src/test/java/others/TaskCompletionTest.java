// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.List;
import java.util.concurrent.*;
import java.util.concurrent.locks.ReentrantReadWriteLock;
import org.junit.jupiter.api.Test;
import static java.util.concurrent.TimeUnit.SECONDS;
import static org.junit.jupiter.api.Assertions.*;

class TaskCompletionTest {
    private static final class Outcome extends FutureTask<Integer> {
        int callbacks;
        Outcome() { super(() -> 99); }
        @Override protected void done() {
            super.done();
            callbacks++;
        }
        void finish(int result) { super.set(result); }
        void fail(Throwable cause) { super.setException(cause); }
    }

    @Test void firstCompletionWinsEvenIfRunLater() throws Exception {
        Outcome task = new Outcome();
        task.finish(17);
        task.fail(new IllegalArgumentException());
        RunnableFuture<Integer> runnable = task;
        runnable.run();
        assertEquals(17, task.get(1, SECONDS));
        assertEquals(1, task.callbacks);
        assertFalse(task.cancel(false));
    }

    @Test void exceptionalResultPreservesCauseAndRunsCallbackOnce() {
        Outcome task = new Outcome();
        var failure = new IllegalStateException("stopped");
        task.fail(failure);
        task.finish(3);
        assertSame(failure, assertThrows(ExecutionException.class, task::get).getCause());
        assertSame(failure, task.exceptionNow());
        assertEquals(1, task.callbacks);
    }

    private static class Pool extends ForkJoinPool {
        Pool() { super(1); }
        <T> RunnableFuture<T> wrap(Callable<T> task) { return super.newTaskFor(task); }
        <T> RunnableFuture<T> wrap(Runnable task, T result) { return super.newTaskFor(task, result); }
    }

    @Test void lazySubmissionRunsWhenWorkerStarts() throws Exception {
        try (var pool = new Pool()) {
            var task = ForkJoinTask.adapt(() -> Thread.currentThread());
            assertSame(task, pool.lazySubmit(task));
            pool.submit(() -> {}).get(5, SECONDS);
            var worker = assertInstanceOf(ForkJoinWorkerThread.class, task.get(5, SECONDS));
            assertSame(pool, worker.getPool());
            assertTrue(worker.getPoolIndex() >= 0);
            assertTrue(pool.getRunningThreadCount() >= 0);
            assertEquals(8, pool.invokeAny(List.<Callable<Integer>>of(
                    () -> { throw new IllegalStateException(); }, () -> 8), 5, SECONDS));
        }
    }

    @Test void adaptedTasksKeepCallableAndRunnableResultsSeparate() throws Exception {
        try (var pool = new Pool()) {
            var text = new StringBuilder();
            var writer = pool.wrap(() -> text.append('a'), 7);
            var reader = pool.wrap(text::toString);
            writer.run();
            reader.run();
            assertEquals(7, writer.get(1, SECONDS));
            assertEquals("a", reader.get(1, SECONDS));
        }
    }

    private static class Scheduler extends ScheduledThreadPoolExecutor {
        int repeated;
        int single;
        Scheduler() { super(1, Executors.defaultThreadFactory(), new AbortPolicy()); }
        @Override protected <V> RunnableScheduledFuture<V> decorateTask(
                Runnable command, RunnableScheduledFuture<V> task) {
            var wrapped = super.decorateTask(command, task);
            if (wrapped.isPeriodic()) repeated++;
            return wrapped;
        }
        @Override protected <V> RunnableScheduledFuture<V> decorateTask(
                Callable<V> command, RunnableScheduledFuture<V> task) {
            var wrapped = super.decorateTask(command, task);
            if (!wrapped.isPeriodic()) single++;
            return wrapped;
        }
    }

    @Test void periodicAndSingleJobsUseDifferentDecorationHooks() throws Exception {
        try (var scheduler = new Scheduler()) {
            var periodic = scheduler.scheduleAtFixedRate(() -> {}, 60, 60, SECONDS);
            assertTrue(periodic.cancel(false));
            assertEquals(5, scheduler.schedule(() -> 5, 0, SECONDS).get(5, SECONDS));
            assertEquals(1, scheduler.repeated);
            assertEquals(1, scheduler.single);
        }
    }

    @Test void rejectedWorkGoesToConfiguredHandler() {
        var rejected = new ConcurrentLinkedDeque<Runnable>();
        RejectedExecutionHandler handler = (job, pool) -> rejected.add(job);
        try (var scheduler = new ScheduledThreadPoolExecutor(1, handler)) {
            scheduler.shutdown();
            var task = scheduler.schedule(() -> {}, 0, SECONDS);
            assertTrue(rejected.contains(task));
            assertEquals(1, rejected.size());
            task.cancel(false);
        }
    }

    private static final class Lock extends ReentrantReadWriteLock {
        Thread owner() { return super.getOwner(); }
        boolean idle() { return super.getQueuedThreads().isEmpty(); }
    }

    @Test void writeOwnerCanDowngradeButReaderCannotUpgrade() throws Exception {
        var lock = new Lock();
        var write = lock.writeLock();
        var read = lock.readLock();
        assertTrue(write.tryLock(1, SECONDS));
        try {
            assertSame(Thread.currentThread(), lock.owner());
            assertTrue(read.tryLock(1, SECONDS));
        } finally {
            write.unlock();
        }
        try {
            assertNull(lock.owner());
            assertFalse(write.tryLock(0, SECONDS));
            assertThrows(UnsupportedOperationException.class, read::newCondition);
        } finally {
            read.unlock();
        }
        assertTrue(lock.idle());
    }
}
