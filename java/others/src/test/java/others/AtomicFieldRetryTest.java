// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import java.util.concurrent.atomic.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class AtomicFieldRetryTest {
    static class Row {
        volatile int count;
        volatile long total;
        volatile String name = "before";
    }

    static final AtomicIntegerFieldUpdater<Row> COUNT = AtomicIntegerFieldUpdater.newUpdater(Row.class, "count");
    static final AtomicLongFieldUpdater<Row> TOTAL = AtomicLongFieldUpdater.newUpdater(Row.class, "total");
    static final AtomicReferenceFieldUpdater<Row, String> NAME =
            AtomicReferenceFieldUpdater.newUpdater(Row.class, String.class, "name");

    static class IntegerUpdate extends AtomicIntegerFieldUpdater<Row> {
        IntegerUpdate() { super(); }
        public int get(Row row) { return row.count; }
        public void set(Row row, int value) { row.count = value; }
        public void lazySet(Row row, int value) { set(row, value); }
        public boolean compareAndSet(Row row, int expected, int value) {
            return COUNT.compareAndSet(row, expected, value);
        }
        public boolean weakCompareAndSet(Row row, int expected, int value) {
            return compareAndSet(row, expected, value);
        }
    }

    static class LongUpdate extends AtomicLongFieldUpdater<Row> {
        LongUpdate() { super(); }
        public long get(Row row) { return row.total; }
        public void set(Row row, long value) { row.total = value; }
        public void lazySet(Row row, long value) { set(row, value); }
        public boolean compareAndSet(Row row, long expected, long value) {
            return TOTAL.compareAndSet(row, expected, value);
        }
        public boolean weakCompareAndSet(Row row, long expected, long value) {
            return compareAndSet(row, expected, value);
        }
    }

    static class ReferenceUpdate extends AtomicReferenceFieldUpdater<Row, String> {
        ReferenceUpdate() { super(); }
        public String get(Row row) { return row.name; }
        public void set(Row row, String value) { row.name = value; }
        public void lazySet(Row row, String value) { set(row, value); }
        public boolean compareAndSet(Row row, String expected, String value) {
            return NAME.compareAndSet(row, expected, value);
        }
        public boolean weakCompareAndSet(Row row, String expected, String value) {
            return compareAndSet(row, expected, value);
        }
    }

    // Interleave a competing write on the first evaluation, without relying on thread timing.
    @Test void inheritedUpdatesRetryWithTheValueThatWonTheRace() {
        var row = new Row();
        var seen = new ArrayList<Integer>();
        int previous = new IntegerUpdate().getAndUpdate(row, n -> {
            if (seen.isEmpty()) COUNT.set(row, 7);
            seen.add(n);
            return n + 2;
        });
        assertEquals(List.of(0, 7), seen);
        assertEquals(7, previous);
        assertEquals(9, row.count);

        long total = new LongUpdate().accumulateAndGet(row, 50, (a, b) -> {
            if (a == 0) TOTAL.set(row, 1L << 40);
            return a + b;
        });
        assertEquals((1L << 40) + 50, total);
        assertEquals(total, row.total);

        String initial = row.name;
        String replacement = new String(initial);
        var old = new ReferenceUpdate().getAndUpdate(row, s -> {
            if (s == initial) NAME.set(row, replacement);
            return s + "!";
        });
        assertSame(replacement, old);
        assertEquals("before!", row.name);
    }
}
