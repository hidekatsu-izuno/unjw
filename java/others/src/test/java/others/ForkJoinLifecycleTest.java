// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.locks.ReentrantReadWriteLock;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class ForkJoinLifecycleTest {
    private static class Sum extends RecursiveTask<Integer> {
        final int[] values;
        Sum(int... values) { super(); this.values = values; }
        protected Integer compute() { return Arrays.stream(values).sum(); }
        boolean step() { return super.exec(); }
        void seed(int value) { super.setRawResult(value); }
    }

    private static class Increment extends RecursiveAction {
        int count;
        Increment() { super(); }
        protected void compute() { InvocationEvidence.callback(); count++; }
        boolean step() { return super.exec(); }
        void clear() { super.setRawResult(null); }
    }

    @Test void execComputesRawResultsButOnlySubmissionMarksTasksDone() {
        var sum = new Sum(2, 5, 9);
        sum.seed(-1);
        assertEquals(-1, sum.getRawResult());
        assertTrue(sum.step());
        assertEquals(16, sum.getRawResult());
        assertFalse(sum.isDone());
        sum.values[0] = 4;
        assertEquals(18, sum.invoke());
        assertTrue(sum.isCompletedNormally());

        var action = new Increment();
        assertTrue(action.step());
        assertEquals(1, action.count);
        action.clear();
        assertNull(action.getRawResult());
        assertFalse(action.isDone());
        assertNull(action.invoke());
        assertEquals(2, action.count);
        assertTrue(action.isCompletedNormally());
    }

    private static class Counter extends CountedCompleter<Void> {
        int calls;
        int completions;
        Throwable failure;
        Counter() { super(); }
        public void compute() { calls++; tryComplete(); }
        public void onCompletion(CountedCompleter<?> caller) {
            super.onCompletion(caller);
            completions++;
        }
        public boolean onExceptionalCompletion(Throwable error, CountedCompleter<?> caller) {
            failure = error;
            return super.onExceptionalCompletion(error, caller);
        }
        boolean step() { return super.exec(); }
        void resetResult() { super.setRawResult(null); }
    }

    @Test void pendingCountDefersCompletionUntilTheLastSignal() {
        var counter = new Counter();
        counter.setPendingCount(1);
        counter.resetResult();
        assertFalse(counter.step());
        assertFalse(counter.isDone());
        assertEquals(0, counter.getPendingCount());
        assertEquals(0, counter.completions);
        CountedCompleter<Void> task = counter;
        task.compute();
        assertEquals(2, counter.calls);
        assertEquals(1, counter.completions);
        assertTrue(task.isCompletedNormally());
        assertNull(task.getRawResult());
        var failed = new Counter();
        var cause = new IllegalArgumentException("empty batch");
        failed.completeExceptionally(cause);
        assertSame(cause, failed.failure);
        assertTrue(failed.isCompletedAbnormally());
        assertEquals(0, failed.completions);
    }

    @Test void asynchronousStagesAreQueuedBeforeTheirCompletionSignal() {
        var queue = new ArrayDeque<Runnable>();
        var source = new CompletableFuture<String>();
        var result = source.thenApplyAsync(String::length, queue::add);
        assertTrue(queue.isEmpty());
        source.complete("ready");
        assertFalse(result.isDone());
        var deferred = queue.remove();
        assertSame(deferred, InvocationEvidence.observed(CompletableFuture.AsynchronousCompletionTask.class, deferred));
        deferred.run();
        assertEquals(5, result.join());
        assertTrue(queue.isEmpty());
    }

    private static class Reader extends ReentrantReadWriteLock.ReadLock {
        Reader(ReentrantReadWriteLock lock) { super(lock); }
    }
    private static class Writer extends ReentrantReadWriteLock.WriteLock {
        Writer(ReentrantReadWriteLock lock) { super(lock); }
    }

    @Test void derivedLockViewsShareReadAndWriteOwnership() {
        var lock = new ReentrantReadWriteLock();
        var read = new Reader(lock);
        var write = new Writer(lock);
        write.lock();
        try {
            assertTrue(lock.isWriteLockedByCurrentThread());
            read.lock();
        } finally {
            write.unlock();
        }
        try {
            assertEquals(1, lock.getReadHoldCount());
            assertFalse(write.tryLock());
        } finally {
            read.unlock();
        }
        assertTrue(write.tryLock());
        write.unlock();
    }

    @Test void taskRunsOnTheWorkerSuppliedByThePoolFactory() throws Exception {
        var starts = new AtomicInteger();
        class Worker extends ForkJoinWorkerThread {
            Worker(ForkJoinPool group) { super(group); }
            public void run() { starts.incrementAndGet(); super.run(); }
        }
        ForkJoinPool.ForkJoinWorkerThreadFactory factory = Worker::new;
        try (var pool = new ForkJoinPool(1, group -> factory.newThread(group), null, false)) {
            var worker = pool.submit(Thread::currentThread).get(5, TimeUnit.SECONDS);
            assertSame(pool, assertInstanceOf(Worker.class, worker).getPool());
            assertEquals(1, starts.get());
        }
    }
}
