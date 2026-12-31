// SPDX-License-Identifier: Apache-2.0

package others;

import java.time.DayOfWeek;
import java.util.*;
import java.util.function.Consumer;
import java.util.function.DoubleConsumer;
import java.util.stream.*;
import org.junit.jupiter.api.Test;
import static java.time.DayOfWeek.*;
import static org.junit.jupiter.api.Assertions.*;

class CollectionBehaviorTest {
    @Test
    void immutableSetOverloadsRejectDuplicatesAtTheEnd() {
        assertEquals(6, Set.of(1, 2, 3, 4, 5, 6).size());
        assertEquals(7, Set.of(1, 2, 3, 4, 5, 6, 7).size());
        assertEquals(9, Set.of(1, 2, 3, 4, 5, 6, 7, 8, 9).size());
        assertEquals(10, Set.of(1, 2, 3, 4, 5, 6, 7, 8, 9, 10).size());
        assertThrows(IllegalArgumentException.class, () -> Set.of(1, 2, 3, 4, 5, 1));
        assertThrows(IllegalArgumentException.class, () -> Set.of(1, 2, 3, 4, 5, 6, 1));
        assertThrows(IllegalArgumentException.class, () -> Set.of(1, 2, 3, 4, 5, 6, 7, 8, 1));
        assertThrows(IllegalArgumentException.class, () -> Set.of(1, 2, 3, 4, 5, 6, 7, 8, 9, 1));
    }

    @Test
    void enumCopiesAndOrderedSetsPreserveEncounterOrder() {
        EnumSet<DayOfWeek> work = EnumSet.of(MONDAY, TUESDAY, WEDNESDAY, THURSDAY, FRIDAY);
        EnumSet<DayOfWeek> copy = EnumSet.copyOf(work);
        work.clear();
        assertEquals(5, copy.size());
        assertEquals(EnumSet.allOf(DayOfWeek.class),
                EnumSet.of(MONDAY, TUESDAY, WEDNESDAY, THURSDAY, FRIDAY, SATURDAY, SUNDAY));
        var ordered = new LinkedHashSet<DayOfWeek>(1);
        assertTrue(Collections.addAll(ordered, FRIDAY, MONDAY, FRIDAY, THURSDAY));
        assertEquals(FRIDAY, ordered.getFirst());
        assertEquals(THURSDAY, ordered.getLast());
        assertEquals(FRIDAY, ordered.removeFirst());
        assertEquals(THURSDAY, ordered.removeLast());
        assertEquals(Set.of(MONDAY), ordered);
        Set<DayOfWeek> shared = Collections.synchronizedSet(ordered);
        shared.clear();
        assertThrows(NoSuchElementException.class, ordered::getFirst);
    }

    @Test
    void entrySnapshotsStayIndependentOfMutation() {
        var entry = new AbstractMap.SimpleEntry<>("key", 7);
        var snapshot = new AbstractMap.SimpleImmutableEntry<>(entry);
        var copy = Map.Entry.copyOf(entry);
        assertEquals("key", entry.getKey());
        assertEquals(7, entry.getValue());
        assertTrue(entry.equals(snapshot));
        assertEquals("key".hashCode() ^ 7, entry.hashCode());
        assertEquals("key=7", entry.toString());
        assertEquals(entry.hashCode(), snapshot.hashCode());
        assertEquals("key", snapshot.getKey());
        assertEquals(7, snapshot.getValue());
        assertEquals("key=7", snapshot.toString());
        entry.setValue(9);
        assertFalse(entry.equals(copy));
        assertEquals(snapshot, copy);
        assertThrows(UnsupportedOperationException.class, () -> copy.setValue(0));
    }

    @Test
    void optionalOperationsStayLazyOnTheUnselectedBranch() {
        Optional<String> value = Optional.of("42");
        List<String> seen = new ArrayList<>();
        value.ifPresent(seen::add);
        value.ifPresentOrElse(seen::add, () -> fail("present"));
        Optional.<String>empty().ifPresentOrElse(x -> fail("empty"), () -> seen.add("empty"));
        assertEquals(List.of("42", "42", "empty"), seen);
        assertEquals(Optional.empty(), value.filter(String::isEmpty));
        assertEquals(Optional.of(42), value.flatMap(s -> Optional.of(Integer.valueOf(s))));
        assertSame(value, value.or(() -> fail("unnecessary fallback")));
        assertEquals(List.of("42"), value.stream().toList());
        assertEquals("42", value.orElseGet(() -> fail("unnecessary fallback")));
        assertThrows(NoSuchElementException.class,
                () -> Optional.empty().orElseThrow(NoSuchElementException::new));
        assertEquals("42".hashCode(), value.hashCode());
        assertEquals("OptionalInt[3]", OptionalInt.of(3).toString());
        assertEquals("OptionalLong[4]", OptionalLong.of(4).toString());
        assertEquals("OptionalDouble[-0.0]", OptionalDouble.of(-0.0).toString());
    }

    @Test
    void floatingPointOrderAndRangeSearch() {
        double[] values = {Double.NaN, 1, 0.0, -0.0, Double.NEGATIVE_INFINITY};
        Arrays.sort(values);
        assertArrayEquals(new double[]{Double.NEGATIVE_INFINITY, -0.0, 0.0, 1, Double.NaN}, values);
        String[] names = {"x", "a", "c", "z"};
        assertEquals(-3, Arrays.binarySearch(names, 1, 3, "b"));
        assertEquals(List.of("a", "c"), Arrays.stream(names, 1, 3).toList());
        assertEquals(3, Arrays.stream(new long[]{1, 2}).sum());
        Comparator<String> length = Comparator.comparingLong(String::length);
        assertTrue(length.compare("a", "bb") < 0);
        Comparator<String> reversed = Collections.reverseOrder(length);
        assertTrue(reversed.compare("a", "bb") > 0);
        Comparator<String> insensitive = Comparator.comparing(String::strip, String.CASE_INSENSITIVE_ORDER);
        assertEquals(0, insensitive.compare("  A", "a"));
    }

    @Test
    void arrayAndVectorCursorsObserveStructuralChanges() {
        ArrayList<String> items = new ArrayList<>(List.of("one", "two"));
        items.ensureCapacity(64);
        items.addLast("three");
        Collections.swap(items, 0, 2);
        assertEquals("three", items.listIterator(1).previous());
        AbstractList<String> list = items;
        list.add(1, "two");
        assertEquals(1, list.indexOf("two"));
        assertEquals(2, list.lastIndexOf("two"));
        assertEquals("two", list.set(2, "next"));
        assertEquals("next", list.remove(2));
        assertTrue(list.addAll(0, List.of("first")));
        assertEquals("first", list.listIterator().next());
        Vector<String> vector = new Vector<>(list);
        var cursor = vector.listIterator();
        vector.add(0, "front");
        assertThrows(ConcurrentModificationException.class, cursor::next);
        vector.removeElementAt(0);
        assertEquals(list, vector);
        vector.removeAllElements();
        assertTrue(vector.isEmpty());
    }

    @Test
    void dequeAndPriorityQueueRemoval() {
        ArrayDeque<Integer> items = new ArrayDeque<>(List.of(3, 1, 2));
        List<Integer> visited = new ArrayList<>();
        items.forEach(visited::add);
        assertEquals(List.of(3, 1, 2), visited);
        Deque<Integer> deque = items;
        assertEquals(3, deque.remove());
        PriorityQueue<Integer> queue = new PriorityQueue<>(visited);
        assertTrue(queue.remove(Integer.valueOf(1)));
        assertEquals(2, queue.peek());
        AbstractQueue<Integer> abstractQueue = queue;
        abstractQueue.clear();
        assertTrue(queue.isEmpty());
    }

    @Test
    void primitiveTraversalResumesAfterFirstItem() {
        var ints = IntStream.of(1, 2).iterator();
        assertEquals(Integer.valueOf(1), ints.next());
        List<Number> output = new ArrayList<>();
        var doubles = DoubleStream.of(1.5, 2.5).iterator();
        doubles.forEachRemaining((DoubleConsumer) output::add);
        Spliterator.OfInt intValues = IntStream.of(3, 4).spliterator();
        intValues.forEachRemaining((Consumer<Integer>) output::add);
        Spliterator.OfDouble doubleValues = DoubleStream.of(5.5).spliterator();
        doubleValues.forEachRemaining((Consumer<Double>) output::add);
        Spliterator.OfLong longValues = LongStream.of(6, 7).spliterator();
        assertTrue(longValues.tryAdvance((Consumer<Long>) output::add));
        longValues.forEachRemaining((Consumer<Long>) output::add);
        assertEquals(List.of(1.5, 2.5, 3, 4, 5.5, 6L, 7L), output);
        assertEquals(7, Spliterators.spliterator(output, Spliterator.ORDERED).getExactSizeIfKnown());
        assertEquals(7, Spliterators.spliterator(output.iterator(), 7, 0).estimateSize());
        assertTrue(new HashSet<>(output).spliterator().hasCharacteristics(Spliterator.DISTINCT));
    }

    @Test
    void mapCapacityAndIdentityRules() {
        assertThrows(IllegalArgumentException.class, () -> HashMap.newHashMap(-1));
        assertThrows(IllegalArgumentException.class, () -> WeakHashMap.newWeakHashMap(-1));
        var identity = new IdentityHashMap<String, Object>(2);
        String key = new String("key");
        Object value = new Object();
        identity.put(key, value);
        assertEquals(System.identityHashCode(key) ^ System.identityHashCode(value), identity.hashCode());
        var keys = new ArrayList<String>();
        identity.forEach((k, v) -> keys.add(k));
        assertSame(key, keys.getFirst());
        AbstractMap<String, Object> map = identity;
        assertFalse(map.containsKey(new String("key")));
        assertTrue(map.containsValue(value));
        assertEquals(1, map.entrySet().size());
    }
}
