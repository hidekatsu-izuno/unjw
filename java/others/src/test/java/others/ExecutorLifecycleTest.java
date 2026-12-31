// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicBoolean;
import org.junit.jupiter.api.Test;
import static java.util.concurrent.TimeUnit.*;
import static org.junit.jupiter.api.Assertions.*;

class ExecutorLifecycleTest {
    private static class SingleWorker extends ThreadPoolExecutor {
        final List<Runnable> started = new CopyOnWriteArrayList<>();
        final AtomicBoolean stopped = new AtomicBoolean();
        @SuppressWarnings("removal")
        void invokeLegacyCleanup() { super.finalize(); }
        SingleWorker() {
            super(1, 1, 0, SECONDS, new ArrayBlockingQueue<>(1), new DiscardOldestPolicy());
        }
        @Override protected void beforeExecute(Thread worker, Runnable task) {
            super.beforeExecute(worker, task);
            started.add(task);
        }
        @Override protected void terminated() {
            super.terminated();
            stopped.set(true);
        }
    }

    @Test void fullQueueDiscardsOldestPendingTaskAndKeepsRunningTask() throws Exception {
        var entered = new CountDownLatch(1);
        var release = new CountDownLatch(1);
        var history = new CopyOnWriteArrayList<String>();
        var pool = new SingleWorker();
        pool.invokeLegacyCleanup();
        assertFalse(pool.isShutdown());
        Runnable first = () -> {
            entered.countDown();
            try {
                if (release.await(5, SECONDS)) history.add("first");
            } catch (InterruptedException interrupted) {
                Thread.currentThread().interrupt();
            }
        };
        Runnable stale = () -> history.add("stale");
        Runnable latest = () -> history.add("latest");
        try (pool) {
            try {
                pool.execute(first);
                assertTrue(entered.await(5, SECONDS));
                pool.execute(stale);
                pool.execute(latest);
                assertSame(latest, pool.getQueue().peek());
                assertTrue(pool.toString().contains("queued tasks = 1"));
            } finally {
                release.countDown();
            }
        }
        assertTrue(pool.stopped.get());
        assertEquals(List.of(first, latest), pool.started);
        assertEquals(List.of("first", "latest"), history);
        new ThreadPoolExecutor.DiscardOldestPolicy().rejectedExecution(stale, pool);
        RejectedExecutionHandler reject = new ThreadPoolExecutor.AbortPolicy();
        assertThrows(RejectedExecutionException.class, () -> reject.rejectedExecution(stale, pool));
        assertTrue(pool.getQueue().isEmpty());
    }

    private record Expired(int number) implements Delayed {
        public long getDelay(TimeUnit unit) { return -1; }
        public int compareTo(Delayed other) { return Integer.compare(number, ((Expired) other).number); }
    }

    @Test void unboundedDelayQueueOrdersAvailableElementsEvenWithZeroTimeout() {
        var queue = new DelayQueue<Expired>();
        assertTrue(queue.offer(new Expired(2), 0, NANOSECONDS));
        assertTrue(queue.offer(new Expired(1), 0, NANOSECONDS));
        assertEquals(new Expired(1), queue.poll());
        assertEquals(new Expired(2), queue.poll());
        var handoff = new SynchronousQueue<Integer>();
        assertFalse(handoff.offer(1));
        assertFalse(handoff.remove(1));
    }

    @Test void uninterruptibleBulkAcquisitionPreservesInterruptFlag() {
        var permits = new Semaphore(3);
        Thread.currentThread().interrupt();
        try {
            permits.acquireUninterruptibly(2);
            assertTrue(Thread.currentThread().isInterrupted());
            assertEquals(1, permits.availablePermits());
        } finally {
            Thread.interrupted();
        }
    }

    @Test void blockerIsSkippedIfAlreadyReleasable() throws Exception {
        var calls = new ArrayList<String>();
        ForkJoinPool.ManagedBlocker delegate = new ForkJoinPool.ManagedBlocker() {
            public boolean isReleasable() { return calls.contains("block"); }
            public boolean block() { calls.add("block"); return true; }
        };
        ForkJoinPool.ManagedBlocker logging = new ForkJoinPool.ManagedBlocker() {
            public boolean isReleasable() {
                calls.add("check");
                return delegate.isReleasable();
            }
            public boolean block() throws InterruptedException { return delegate.block(); }
        };
        ForkJoinPool.managedBlock(logging);
        ForkJoinPool.managedBlock(logging);
        assertEquals(List.of("check", "block", "check"), calls);
    }

    private static class Phases extends Phaser {
        final List<Integer> counts = new ArrayList<>();
        Phases() { super(2); }
        protected boolean onAdvance(int phase, int registered) {
            counts.add(registered);
            return super.onAdvance(phase, registered);
        }
    }

    @Test void phaserTerminatesOnlyAfterLastDeregistration() {
        var phases = new Phases();
        assertEquals(0, phases.arrive());
        assertTrue(phases.counts.isEmpty());
        assertEquals(0, phases.arriveAndDeregister());
        assertEquals(1, phases.getPhase());
        assertFalse(phases.isTerminated());
        phases.arriveAndDeregister();
        assertTrue(phases.isTerminated());
        assertEquals(List.of(1, 0), phases.counts);
    }
}
