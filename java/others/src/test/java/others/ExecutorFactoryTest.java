// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;
import org.junit.jupiter.api.Test;

import static java.util.concurrent.TimeUnit.*;
import static org.junit.jupiter.api.Assertions.*;

class ExecutorFactoryTest {
    @Test
    void scheduledPoolUsesFactoryAndRejectsWorkAfterShutdown() throws Exception {
        AtomicInteger created = new AtomicInteger();
        ThreadFactory factory = task -> new Thread(task, "scheduled-" + created.incrementAndGet());
        ScheduledExecutorService pool = Executors.newScheduledThreadPool(1, factory);
        try {
            Future<String> name = pool.submit(() -> Thread.currentThread().getName());
            assertEquals("scheduled-1", name.get(10, SECONDS));
            ScheduledFuture<?> later = pool.schedule(() -> {}, 1, DAYS);
            assertSame(later, InvocationEvidence.observed(ScheduledFuture.class, later));
            assertTrue(later.getDelay(HOURS) > 0);
            assertTrue(later.cancel(false));
            assertThrows(CancellationException.class, later::get);
            assertEquals(1, created.get());
        } finally {
            pool.shutdownNow();
        }
        assertTrue(pool.awaitTermination(10, SECONDS));
        assertThrows(RejectedExecutionException.class, () -> pool.execute(() -> {}));
    }

    @Test
    void invalidPoolConfigurationFailsBeforeStartingThreads() {
        assertThrows(IllegalArgumentException.class,
                () -> Executors.newScheduledThreadPool(-1, Executors.defaultThreadFactory()));
        assertThrows(NullPointerException.class, () -> Executors.newScheduledThreadPool(1, null));
    }

    @Test
    void workStealingPoolCompletesSubmittedTask() throws Exception {
        ExecutorService pool = Executors.newWorkStealingPool();
        try {
            assertEquals(42, pool.submit(() -> 6 * 7).get(10, SECONDS).intValue());
        } finally {
            pool.shutdownNow();
        }
        assertTrue(pool.awaitTermination(10, SECONDS));
    }

    @Test
    void timeUnitNamesAreCaseSensitive() {
        assertSame(MICROSECONDS, TimeUnit.valueOf("MICROSECONDS"));
        assertThrows(IllegalArgumentException.class, () -> TimeUnit.valueOf("seconds"));
    }
}
