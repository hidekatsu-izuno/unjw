import java.util.AbstractMap;
import java.util.Arrays;
import java.util.Collections;
import java.util.ConcurrentModificationException;
import java.util.IdentityHashMap;
import java.util.Map;
import java.util.Set;
import java.util.Spliterator;
import java.util.TreeSet;

public final class IdentityHashMapProbe {
    private static final class MapWithPrivateEntries extends IdentityHashMap<String, String> {
        @Override
        public Set<Map.Entry<String, String>> entrySet() {
            throw new AssertionError();
        }
    }

    public static void main(String[] args) {
        String first = new String("key");
        String second = new String("key");
        String value = new String("value");
        String equalValue = new String("value");

        IdentityHashMap<String, String> map = new IdentityHashMap<>();
        map.put(first, value);
        map.put(second, equalValue);
        map.put(null, null);
        check(map.size() == 3 && !map.containsKey(new String("key")));
        check(!map.values().contains(new String("value")));
        check(map.entrySet().contains(new AbstractMap.SimpleEntry<>(first, value)));
        check(!map.entrySet().contains(new AbstractMap.SimpleEntry<>(first, equalValue)));

        @SuppressWarnings("unchecked")
        IdentityHashMap<String, String> copy = (IdentityHashMap<String, String>) map.clone();
        check(copy.equals(map) && copy.entrySet() != map.entrySet());
        check(copy.keySet().remove(null) && map.containsKey(null));
        System.out.println(copy.replace(first, equalValue, "updated"));
        System.out.println(copy.remove(second, value));
        MapWithPrivateEntries source = new MapWithPrivateEntries();
        source.put(first, value);
        MapWithPrivateEntries cloned = (MapWithPrivateEntries) source.clone();
        cloned.put(first, equalValue);
        check(source.get(first) == value && cloned.get(first) == equalValue);

        for (Object entry : map.entrySet().toArray()) {
            @SuppressWarnings("unchecked")
            Map.Entry<String, String> snapshot = (Map.Entry<String, String>) entry;
            if (snapshot.getKey() == first) {
                check(snapshot.setValue(null) == value && map.get(first) == value);
            }
        }
        map.entrySet().stream().forEach(entry -> {
            try {
                entry.setValue(null);
                throw new AssertionError();
            } catch (UnsupportedOperationException expected) {
                check(map.get(first) == value);
            }
        });

        Spliterator<String> keys = map.keySet().spliterator();
        Spliterator<String> prefix = keys.trySplit();
        check(prefix != null);
        Set<String> seen = Collections.newSetFromMap(new IdentityHashMap<String, Boolean>());
        prefix.forEachRemaining(key -> check(seen.add(key)));
        keys.forEachRemaining(key -> check(seen.add(key)));
        check(seen.equals(map.keySet()));
        check(Collections.disjoint(seen, Arrays.asList(new String("key"))));
        check(!Collections.disjoint(Arrays.asList(second), seen));

        Spliterator<String> invalidated = map.keySet().spliterator();
        invalidated.estimateSize();
        try {
            invalidated.tryAdvance(key -> map.clear());
            throw new AssertionError();
        } catch (ConcurrentModificationException expected) {
            System.out.println("changed during traversal");
        }

        map.put(first, value);
        map.put(second, equalValue);
        map.put("retained", "other");
        // JDK-6588783: the reference removes equal but distinct keys.
        boolean reference = Boolean.getBoolean("unjw.reference");
        check(map.keySet().removeAll(Collections.singleton(new String("key"))) == reference);
        check(map.size() == (reference ? 1 : 3));
        if (!reference) {
            check(map.keySet().removeAll(Collections.singleton(first)));
            check(!map.containsKey(first) && map.containsKey(second));
            check(map.keySet().removeAll(Collections.singleton(second)));
        }
        check(map.size() == 1 && map.containsKey("retained"));
        map.put(first, value);
        map.put(second, equalValue);
        Set<Map.Entry<String, String>> byKey =
            new TreeSet<>((a, b) -> a.getKey().compareTo(b.getKey()));
        byKey.add(new AbstractMap.SimpleEntry<>(new String("key"), "unused"));
        check(map.entrySet().removeAll(byKey));
        check(map.size() == 1 && map.containsKey("retained"));
    }

    private static void check(boolean condition) {
        if (!condition) {
            throw new AssertionError();
        }
    }
}
