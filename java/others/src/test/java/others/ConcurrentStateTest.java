// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;
import java.util.concurrent.*;
import org.junit.jupiter.api.Test;
import static java.util.concurrent.TimeUnit.*;
import static org.junit.jupiter.api.Assertions.*;

class ConcurrentStateTest {
    @Test
    void capacityLimitsApplyAtBothEnds() throws InterruptedException {
        BlockingDeque<Integer> deque = new LinkedBlockingDeque<>(2);
        deque.putLast(1);
        assertTrue(deque.offerFirst(2, 0, MILLISECONDS));
        assertFalse(deque.offerFirst(3, 0, MILLISECONDS));
        assertEquals(1, deque.takeLast());
        assertEquals(2, deque.takeFirst());
        assertNull(deque.pollLast(0, MILLISECONDS));
    }

    @Test
    void completionQueueOnlyExposesFinishedTasks() throws Exception {
        ExecutorService pool = Executors.newSingleThreadExecutor();
        try {
            var service = new ExecutorCompletionService<String>(pool);
            assertNull(service.poll());
            Future<String> first = service.submit(() -> "first");
            Future<String> second = service.submit(() -> {}, "second");
            assertSame(first, service.poll(5, SECONDS));
            assertEquals("first", first.get(5, SECONDS));
            assertEquals("second", second.get(5, SECONDS));
            assertSame(second, service.take());
            assertNull(service.poll(0, SECONDS));
        } finally {
            pool.close();
        }
        assertTrue(pool.isTerminated());
    }

    @Test
    void recoverySeesOriginalCauseAndSuccessSkipsFallback() throws Exception {
        Exception problem = new IllegalStateException("failure");
        CompletableFuture<String> future = CompletableFuture.failedFuture(problem);
        assertEquals("failure", future.exceptionallyAsync(Throwable::getMessage).get(5, SECONDS));
        assertEquals("failure", future.exceptionallyCompose(
                error -> CompletableFuture.completedFuture(error.getMessage())).get(5, SECONDS));
        assertSame(problem, future.handleAsync((result, error) -> error).get(5, SECONDS));
        var recovered = future.exceptionallyComposeAsync(error -> CompletableFuture.completedFuture("ok"));
        assertEquals("ok", recovered.whenCompleteAsync((result, error) -> {
            assertEquals("ok", result);
            assertNull(error);
        }).get(5, SECONDS));
        assertEquals("ok", recovered.exceptionallyAsync(error -> fail("unexpected fallback")).get(5, SECONDS));
    }

    @Test
    void boundedViewsUpdateTheUnderlyingMap() {
        var map = new ConcurrentSkipListMap<Integer, String>(Comparator.reverseOrder());
        map.putAll(Map.of(1, "a", 2, "b", 3, "c"));
        assertEquals(Map.entry(3, "c"), map.firstEntry());
        assertEquals(Map.entry(1, "a"), map.lastEntry());
        ConcurrentNavigableMap<Integer, String> view = map;
        assertEquals(List.of(3, 2), List.copyOf(view.headMap(2, true).navigableKeySet()));
        var middle = view.subMap(3, false, 1, false);
        assertEquals(Map.of(2, "b"), middle);
        assertThrows(IllegalArgumentException.class, () -> middle.put(1, "bad"));
        middle.clear();
        assertFalse(map.containsKey(2));
        var sorted = new ConcurrentSkipListSet<>(List.of(1, 3, 2));
        assertEquals(3, sorted.descendingIterator().next());
        var keys = ConcurrentHashMap.<String>newKeySet();
        keys.add("value");
        assertTrue(keys.contains("value"));
        assertTrue(keys.remove("value"));
        assertFalse(keys.remove("value"));
    }

    @Test
    void timedOffersAndRemovalsAreVisibleDuringTraversal() throws InterruptedException {
        var deque = new LinkedBlockingDeque<Integer>(2);
        assertTrue(deque.offer(1, 0, MILLISECONDS));
        assertTrue(deque.contains(1));
        assertTrue(deque.remove(Integer.valueOf(1)));
        var queue = new LinkedBlockingQueue<Integer>(1);
        assertTrue(queue.offer(3, 0, MILLISECONDS));
        assertFalse(queue.offer(4, 0, MILLISECONDS));
        List<Integer> visited = new ArrayList<>();
        queue.forEach(visited::add);
        assertEquals(List.of(3), visited);
        assertTrue(queue.remove(3));
        var transfer = new LinkedTransferQueue<Integer>();
        assertTrue(transfer.offer(4, 0, MILLISECONDS));
        assertTrue(transfer.contains(4));
        assertTrue(transfer.remove(4));
    }

    @Test
    void arrayBlockingQueueRemovesMatchingValues() {
        var queue = new ArrayBlockingQueue<Integer>(4);
        queue.addAll(List.of(2, 1, 4, 3));
        assertTrue(queue.removeIf(n -> n % 2 == 0));
        List<Integer> retained = new ArrayList<>();
        queue.forEach(retained::add);
        assertEquals(List.of(1, 3), retained.stream().sorted().toList());
        assertFalse(queue.removeIf(n -> n % 2 == 0));
    }

    @Test
    void concurrentLinkedDequeRemovesMatchingValues() {
        var queue = new ConcurrentLinkedDeque<Integer>();
        queue.addAll(List.of(2, 1, 4, 3));
        assertTrue(queue.removeIf(n -> n % 2 == 0));
        List<Integer> retained = new ArrayList<>();
        queue.forEach(retained::add);
        assertEquals(List.of(1, 3), retained.stream().sorted().toList());
        assertFalse(queue.removeIf(n -> n % 2 == 0));
    }

    @Test
    void concurrentLinkedQueueRemovesMatchingValues() {
        var queue = new ConcurrentLinkedQueue<Integer>();
        queue.addAll(List.of(2, 1, 4, 3));
        assertTrue(queue.removeIf(n -> n % 2 == 0));
        List<Integer> retained = new ArrayList<>();
        queue.forEach(retained::add);
        assertEquals(List.of(1, 3), retained.stream().sorted().toList());
        assertFalse(queue.removeIf(n -> n % 2 == 0));
    }

    @Test
    void linkedBlockingDequeRemovesMatchingValues() {
        var queue = new LinkedBlockingDeque<Integer>();
        queue.addAll(List.of(2, 1, 4, 3));
        assertTrue(queue.removeIf(n -> n % 2 == 0));
        List<Integer> retained = new ArrayList<>();
        queue.forEach(retained::add);
        assertEquals(List.of(1, 3), retained.stream().sorted().toList());
        assertFalse(queue.removeIf(n -> n % 2 == 0));
    }

    @Test
    void linkedTransferQueueRemovesMatchingValues() {
        var queue = new LinkedTransferQueue<Integer>();
        queue.addAll(List.of(2, 1, 4, 3));
        assertTrue(queue.removeIf(n -> n % 2 == 0));
        List<Integer> retained = new ArrayList<>();
        queue.forEach(retained::add);
        assertEquals(List.of(1, 3), retained.stream().sorted().toList());
        assertFalse(queue.removeIf(n -> n % 2 == 0));
    }

    @Test
    void priorityBlockingQueueRemovesMatchingValues() {
        var queue = new PriorityBlockingQueue<Integer>();
        queue.addAll(List.of(2, 1, 4, 3));
        assertTrue(queue.removeIf(n -> n % 2 == 0));
        List<Integer> retained = new ArrayList<>();
        queue.forEach(retained::add);
        assertEquals(List.of(1, 3), retained.stream().sorted().toList());
        assertFalse(queue.removeIf(n -> n % 2 == 0));
    }
}
