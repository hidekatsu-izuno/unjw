import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.NoSuchElementException;
import java.util.SortedMap;
import java.util.SortedSet;
import java.util.TreeMap;
import java.util.TreeSet;
import java.util.Vector;

public class OpenJdkSequencedProbe {
    // The inherited List defaults can drop the lock between size() and get/remove().
    static class CheckedVector extends Vector<Integer> {
        private void checkLock() {
            if (!Thread.holdsLock(this)) throw new AssertionError("Vector monitor");
        }
        public int size() { checkLock(); return super.size(); }
        public Integer get(int i) { checkLock(); return super.get(i); }
        public Integer remove(int i) { checkLock(); return super.remove(i); }
    }

    static class CheckedMap extends TreeMap<Integer, Integer> {
        Object mutex;
        int calls;
        private void checkLock() {
            if (!Thread.holdsLock(mutex)) throw new AssertionError("map monitor");
            calls++;
        }
        public Map.Entry<Integer, Integer> firstEntry() { checkLock(); return super.firstEntry(); }
        public Map.Entry<Integer, Integer> lastEntry() { checkLock(); return super.lastEntry(); }
        public Map.Entry<Integer, Integer> pollFirstEntry() { checkLock(); return super.pollFirstEntry(); }
        public Map.Entry<Integer, Integer> pollLastEntry() { checkLock(); return super.pollLastEntry(); }
    }

    public static void main(String[] args) {
        SortedSet<Integer> base = Collections.synchronizedSortedSet(new TreeSet<>(List.of(1, 2, 3)));
        SortedSet<Integer> reversed = base.reversed();
        if (reversed.add(2) || !reversed.add(4) || reversed.add(4) || base.size() != 4)
            throw new AssertionError("duplicate insertion");

        Vector<Integer> vector = new CheckedVector();
        vector.add(1);
        vector.add(2);
        if (vector.getFirst() != 1 || vector.getLast() != 2 ||
                vector.removeFirst() != 1 || vector.removeLast() != 2)
            throw new AssertionError("vector ends");
        try {
            vector.removeLast();
            throw new AssertionError("empty vector");
        } catch (NoSuchElementException expected) {
            if (Thread.holdsLock(vector)) throw new AssertionError("monitor not released");
        }

        CheckedMap backing = new CheckedMap();
        SortedMap<Integer, Integer> map = Collections.synchronizedSortedMap(backing);
        backing.mutex = map;
        map.put(1, 10);
        map.put(2, 20);
        if (map.firstEntry().getKey() != 1 || map.lastEntry().getKey() != 2 ||
                map.pollFirstEntry().getValue() != 10 || map.pollLastEntry().getValue() != 20 ||
                backing.calls != 4 || !map.isEmpty())
            throw new AssertionError("map ends");
    }
}
