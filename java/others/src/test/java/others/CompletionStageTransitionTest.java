// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.ArrayDeque;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class CompletionStageTransitionTest {
    @Test void cancellationBeforeQueuedContinuationPreventsItsSideEffects() {
        var pending = new ArrayDeque<Runnable>();
        var source = new CompletableFuture<Integer>();
        var calls = new AtomicInteger();
        var child = source.thenApplyAsync(n -> n + calls.incrementAndGet(), pending::add);
        assertTrue(pending.isEmpty());
        assertTrue(source.complete(9));
        assertEquals(1, pending.size());
        assertFalse(child.isDone());
        assertTrue(child.cancel(false));
        pending.remove().run();
        assertEquals(0, calls.get());
        assertTrue(child.isCancelled());
        assertThrows(CancellationException.class, child::join);
        assertEquals(9, source.join().intValue());
    }

    @Test void cancellingParentPropagatesAsAnExceptionalCompletion() {
        var source = new CompletableFuture<String>();
        var dependent = source.thenApply(String::trim);
        assertTrue(source.cancel(true));
        assertFalse(source.complete("too late"));
        assertFalse(dependent.isCancelled());
        assertTrue(dependent.isCompletedExceptionally());
        assertInstanceOf(CancellationException.class,
                assertThrows(CompletionException.class, dependent::join).getCause());
        assertEquals("fallback", dependent.exceptionally(err -> "fallback").join());
    }

    @Test void originalFailureWinsIfWhenCompleteThrows() {
        var source = new CompletableFuture<String>();
        var first = new IllegalArgumentException("source");
        var second = new IllegalStateException("observer");
        var result = source.whenComplete((value, error) -> { throw second; });
        assertTrue(source.completeExceptionally(first));
        var thrown = assertThrows(CompletionException.class, result::join);
        assertSame(first, thrown.getCause());
        assertArrayEquals(new Throwable[]{second}, first.getSuppressed());
    }

    @Test void rejectedContinuationFailsWithoutChangingParent() {
        var source = new CompletableFuture<String>();
        var refused = new RejectedExecutionException("closed");
        var result = source.thenApplyAsync(String::trim, task -> { throw refused; });
        assertTrue(source.complete(" value "));
        assertTrue(result.isCompletedExceptionally());
        assertSame(refused, assertThrows(CompletionException.class, result::join).getCause());
        assertEquals(" value ", source.join());
    }

    @Test void onlyOneCompetingCompletionCanPublishAndTriggerDependents() throws Exception {
        var start = new CountDownLatch(1);
        var source = new CompletableFuture<Integer>();
        var calls = new AtomicInteger();
        var child = source.thenApply(n -> n + calls.incrementAndGet());
        try (var pool = Executors.newFixedThreadPool(2)) {
            var one = pool.submit(() -> { start.await(); return source.complete(1); });
            var two = pool.submit(() -> { start.await(); return source.complete(2); });
            start.countDown();
            boolean first = one.get(10, TimeUnit.SECONDS);
            assertNotEquals(first, two.get(10, TimeUnit.SECONDS).booleanValue());
            assertEquals(first ? 2 : 3, child.get(10, TimeUnit.SECONDS).intValue());
            assertEquals(1, calls.get());
        }
    }
}
