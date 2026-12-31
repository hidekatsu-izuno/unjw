// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.util.*;
import java.util.concurrent.*;
import java.util.function.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class CollectionStateTest {
    @Test void combiningPrecomputedAndLiveSamplesPreservesExtremes() {
        var first = new DoubleSummaryStatistics(2, -1, 5, 4);
        var second = new DoubleSummaryStatistics();
        second.accept(8.5);
        second.accept(1.5);
        first.combine(second);
        assertEquals(4, first.getCount());
        assertEquals(-1, first.getMin());
        assertEquals(8.5, first.getMax());
        assertEquals(3.5, first.getAverage());
        assertEquals(2, second.getCount());
        assertTrue(first.toString().contains("count=4"));
        assertThrows(IllegalArgumentException.class, () -> new DoubleSummaryStatistics(1, 5, 1, 5));
        assertThrows(IllegalArgumentException.class, () -> new DoubleSummaryStatistics(1, 0, 1, Double.NaN));
        assertTrue(new IntSummaryStatistics(1, 3, 3, 3).toString().contains("sum=3"));
        assertTrue(new LongSummaryStatistics(1, 5, 5, 5).toString().contains("sum=5"));
    }

    @Test void tableEnumerationsSharePositionWithIteratorView() {
        var table = new Hashtable<String, Integer>(Map.of("a", 1, "b", 2));
        var keys = table.keys();
        String first = keys.nextElement();
        var remaining = keys.asIterator();
        assertEquals(Set.of("a", "b"), Set.of(first, remaining.next()));
        assertFalse(keys.hasMoreElements());
        assertThrows(NoSuchElementException.class, remaining::next);
        assertEquals(Set.of(1, 2), new HashSet<>(Collections.list(table.elements())));
        var copy = new HashMap<String, Integer>();
        table.forEach(copy::put);
        assertEquals(copy, table);
        assertEquals(copy.hashCode(), table.hashCode());
    }

    @Test @SuppressWarnings("deprecation")
    void propertySnapshotsStayIndependentAndRoundTripNonAsciiText() throws Exception {
        var properties = new Properties(1);
        properties.setProperty("lang", "日本語");
        properties.setProperty("key:value", "a=b");
        var snapshot = (Properties) properties.clone();
        assertEquals(properties.hashCode(), snapshot.hashCode());
        properties.remove("lang");
        assertEquals("日本語", snapshot.getProperty("lang"));
        assertEquals(Set.of("lang", "key:value"), new HashSet<>(Collections.list(snapshot.keys())));
        assertEquals(Set.of("日本語", "a=b"), new HashSet<>(Collections.list(snapshot.elements())));
        var entries = new HashMap<>();
        snapshot.forEach(entries::put);
        assertEquals(snapshot, entries);
        var data = new ByteArrayOutputStream();
        snapshot.save(data, "sample");
        var restored = new Properties();
        restored.load(new ByteArrayInputStream(data.toByteArray()));
        assertEquals(snapshot, restored);
        data.reset();
        try (var out = new PrintStream(data)) {
            restored.list(out);
        }
        assertTrue(data.toString().contains("key:value=a=b"));
    }

    private static class Labels extends ListResourceBundle {
        protected Object[][] getContents() { return new Object[][]{{"unit", "kg"}, {"count", 3}}; }
        Set<String> localKeys() { return super.handleKeySet(); }
    }

    private static class Overrides extends PropertyResourceBundle {
        Overrides(ResourceBundle parent) throws IOException {
            super(new StringReader("unit=g\n"));
            setParent(parent);
        }
        Set<String> localKeys() { return super.handleKeySet(); }
    }

    @Test void inheritedBundleKeysAppearOnceAndCanBeOverridden() throws Exception {
        var parent = new Labels();
        var local = new Overrides(parent);
        assertEquals("kg", parent.handleGetObject("unit"));
        assertEquals(Set.of("unit", "count"), parent.localKeys());
        assertEquals(Set.of("unit"), local.localKeys());
        assertNull(local.handleGetObject("count"));
        assertEquals(3, local.getObject("count"));
        assertEquals("g", local.getString("unit"));
        var keys = Collections.list(local.getKeys());
        assertEquals(2, keys.size());
        assertEquals(parent.localKeys(), Set.copyOf(keys));
    }

    @Test void primitiveSpliteratorsReportRemainingSizeAfterSplitting() {
        var sequence = new Spliterators.AbstractLongSpliterator(3, Spliterator.SIZED | Spliterator.ORDERED) {
            long index;
            public boolean tryAdvance(LongConsumer sink) {
                if (index == 3) return false;
                sink.accept(++index);
                return true;
            }
        };
        assertEquals(3, sequence.estimateSize());
        assertTrue((sequence.characteristics() & Spliterator.SUBSIZED) != 0);
        var prefix = sequence.trySplit();
        assertEquals(3, prefix.estimateSize());
        assertEquals(0, sequence.estimateSize());
        assertNull(sequence.trySplit());
        var values = new ArrayList<Long>();
        prefix.forEachRemaining((long value) -> values.add(value));
        assertEquals(List.of(1L, 2L, 3L), values);
        var ints = new Spliterators.AbstractIntSpliterator(0, Spliterator.SIZED) {
            public boolean tryAdvance(IntConsumer action) { return false; }
        };
        var doubles = new Spliterators.AbstractDoubleSpliterator(0, Spliterator.SIZED) {
            public boolean tryAdvance(DoubleConsumer action) { return false; }
        };
        assertEquals(0, ints.estimateSize());
        assertEquals(0, doubles.estimateSize());
        assertEquals(Spliterator.SIZED | Spliterator.SUBSIZED, ints.characteristics());
        assertEquals(ints.characteristics(), doubles.characteristics());
    }

    @Test void boundedSplitStreamMatchesPrefixForTheSameSeed() {
        var expected = new SplittableRandom(41).splits().limit(5).mapToLong(r -> r.nextLong()).toArray();
        var bounded = new SplittableRandom(41).splits(5).mapToLong(r -> r.nextLong()).toArray();
        assertArrayEquals(expected, bounded);
        assertThrows(IllegalArgumentException.class, () -> new SplittableRandom(41).splits(-1));
        var generated = new SplittableRandom(9).splits(new SplittableRandom(41))
                .limit(5).mapToLong(r -> r.nextLong()).toArray();
        assertArrayEquals(expected, generated);
    }

    @Test void repeatingTimerCanCancelItselfAndRejectRescheduling() throws Exception {
        var fired = new CompletableFuture<Long>();
        var task = new TimerTask() {
            public void run() {
                cancel();
                fired.complete(scheduledExecutionTime());
            }
        };
        var timer = new Timer();
        try {
            var start = new Date();
            timer.schedule(task, start, 60_000);
            assertTrue(fired.get(5, TimeUnit.SECONDS) >= start.getTime());
            assertThrows(IllegalStateException.class, () -> timer.schedule(task, start, 100));
        } finally {
            timer.cancel();
        }
    }
}
