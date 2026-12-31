// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class CollectionSkeletonTest {
    static class Bounded extends AbstractQueue<String> {
        private final Deque<String> entries = new ArrayDeque<>();
        Bounded() { super(); }
        public boolean offer(String item) { return size() < 2 && entries.offer(item); }
        public String poll() { return entries.poll(); }
        public String peek() { return entries.peek(); }
        public int size() { return entries.size(); }
        public Iterator<String> iterator() { return entries.iterator(); }
    }

    @Test void partialQueueInsertionAndStrictRemoval() {
        var queue = new Bounded();
        assertThrows(IllegalStateException.class, () -> queue.addAll(List.of("a", "b", "c")));
        AbstractCollection<String> contents = queue;
        assertEquals(2, contents.size());
        var iterator = contents.iterator();
        assertEquals("a", iterator.next());
        iterator.remove();
        assertEquals("b", queue.element());
        assertEquals("b", queue.remove());
        assertThrows(NoSuchElementException.class, queue::remove);
        assertThrows(IllegalArgumentException.class, () -> queue.addAll(queue));
    }

    static class Sequential extends AbstractSequentialList<String> {
        private final List<String> data = new LinkedList<>();
        Sequential() { super(); }
        public int size() { return data.size(); }
        public ListIterator<String> listIterator(int start) { return data.listIterator(start); }
    }

    @Test void cursorMutationsAreVisibleInReadOnlyView() {
        AbstractSequentialList<String> values = new Sequential();
        values.addAll(List.of("a", "c"));
        class View extends AbstractList<String> {
            View() { super(); }
            public String get(int index) { return values.get(index); }
            public int size() { return values.size(); }
        }
        var view = new View();
        var cursor = values.listIterator(1);
        cursor.add("b");
        assertEquals("c", cursor.next());
        cursor.set("d");
        assertEquals(List.of("a", "b", "d"), view);
        assertThrows(UnsupportedOperationException.class, () -> view.remove(1));
        assertThrows(IndexOutOfBoundsException.class, () -> values.get(3));
        Iterable<String> source = view;
        var split = source.spliterator();
        assertEquals(3, split.getExactSizeIfKnown());
        assertTrue(split.hasCharacteristics(Spliterator.ORDERED));
    }

    static class Entries extends AbstractSet<Map.Entry<String, Integer>> {
        private final List<Map.Entry<String, Integer>> data =
                new ArrayList<>(Map.of("one", 1, "two", 2).entrySet());
        Entries() { super(); }
        public int size() { return data.size(); }
        public Iterator<Map.Entry<String, Integer>> iterator() { return data.iterator(); }
    }

    static class Lookup extends AbstractMap<String, Integer> {
        private final Entries entries = new Entries();
        Lookup() { super(); }
        public Set<Map.Entry<String, Integer>> entrySet() { return entries; }
    }

    @Test void keyAndValueViewsRemoveBackingEntries() {
        var lookup = new Lookup();
        var keys = lookup.keySet();
        var values = lookup.values();
        assertEquals(Set.of("one", "two"), keys);
        assertTrue(values.remove(2));
        assertEquals(Set.of("one"), keys);
        assertEquals(Map.of("one", 1), lookup);
        assertThrows(UnsupportedOperationException.class, () -> lookup.put("three", 3));
        keys.clear();
        assertTrue(values.isEmpty());
    }

    @Test void evictionUsesAccessOrderAndDefaultPolicyRetainsEntries() {
        class Cache extends LinkedHashMap<String, Integer> {
            Cache() { super(4, 0.75f, true); }
            protected boolean removeEldestEntry(Map.Entry<String, Integer> eldest) {
                return super.removeEldestEntry(eldest) || size() > 2;
            }
        }
        var cache = new Cache();
        cache.put("a", 1);
        cache.put("b", 2);
        assertEquals(1, cache.get("a"));
        cache.put("c", 3);
        assertEquals(List.of("a", "c"), List.copyOf(cache.keySet()));
        assertFalse(cache.containsKey("b"));
    }
}
