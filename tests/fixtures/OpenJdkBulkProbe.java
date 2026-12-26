import java.util.*;
import java.util.concurrent.ThreadLocalRandom;

public class OpenJdkBulkProbe {
    static int failures;

    static void check(int id, boolean ok) {
        System.out.println("JDK-" + id + (ok ? " PASS" : " FAIL"));
        if (!ok) failures++;
    }

    static boolean unsized(Spliterator<?> s) {
        return (s.characteristics() & (Spliterator.SIZED | Spliterator.SUBSIZED)) == 0
                && s.getExactSizeIfKnown() == -1;
    }

    public static void main(String[] args) {
        Random r = new Random(1);
        check(8358143, unsized(r.ints().spliterator()) && unsized(r.longs(-2, 3).spliterator())
                && unsized(new SplittableRandom(1).doubles().spliterator())
                && unsized(ThreadLocalRandom.current().ints(1, 5).spliterator())
                && r.doubles(4).spliterator().getExactSizeIfKnown() == 4
                && r.ints(1, 2).limit(3).sum() == 3);

        Set<String> names = new TreeSet<>(String.CASE_INSENSITIVE_ORDER);
        names.addAll(Arrays.asList("a", "b"));
        check(6394757, !names.removeAll(Collections.singletonList("A"))
                && !names.removeAll(Arrays.asList("A", "C")) && names.size() == 2
                && names.removeAll(Collections.singletonList("a")) && names.size() == 1);
        Set<Integer> numbers = new TreeSet<>(Arrays.asList(1, 2, 3));
        check(6250140, !numbers.removeAll(Collections.singletonList(null))
                && numbers.removeAll(Arrays.asList(null, 1)) && numbers.size() == 2);

        Map<String, Integer> hash = new HashMap<>();
        hash.put("a", 0);
        hash.put("A", 0);
        Map<String, Integer> tree = new TreeMap<>(String.CASE_INSENSITIVE_ORDER);
        tree.put("a", 0);
        tree.put("x", 0);
        Map<String, Integer> other = new HashMap<>();
        other.put("x", null);
        Map<String, Integer> copy = new HashMap<>(other);
        check(8244572, !hash.equals(tree) && tree.equals(hash) == tree.entrySet().equals(hash.entrySet())
                && other.equals(copy) && !other.equals(Collections.singletonMap("y", null)));

        Map<String, Integer> identity = new IdentityHashMap<>();
        String key = new String("a");
        identity.put(key, null);
        identity.put(null, 1);
        Set<String> keys = identity.keySet();
        check(6588783, !keys.removeAll(Collections.singletonList(new String("a")))
                && keys.removeAll(Arrays.asList(key, key)) && keys.size() == 1
                && keys.removeAll(keys) && identity.isEmpty() && !keys.removeAll(keys));
        if (failures != 0) throw new AssertionError(failures);
    }
}
