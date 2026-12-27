import java.util.*;
import java.util.stream.*;

public class OpenJdkCheckedGroupingProbe {
    static Map<String, String> checked(Map<String, String> base) {
        return Collections.checkedMap(base, String.class, String.class);
    }

    static <A> void combine(Collector<String, A, Map<String, String>> collector) {
        A a = collector.supplier().get();
        A b = collector.supplier().get();
        collector.accumulator().accept(a, "a");
        collector.accumulator().accept(b, "A");
        Map<String, String> result = collector.finisher().apply(collector.combiner().apply(a, b));
        if (result.size() != 1 || !"aA".equals(result.get("A"))) throw new AssertionError(result);
    }

    @SuppressWarnings({"rawtypes", "unchecked"})
    public static void main(String[] args) {
        Map<String, String> target = checked(new HashMap<>());
        Map<String, String> result = Stream.of("a", "b", "a").collect(Collectors.groupingBy(
                x -> x, () -> target, Collectors.collectingAndThen(Collectors.toList(), x -> x.get(0))));
        if (result != target || result.size() != 2 || !"a".equals(result.get("a")))
            throw new AssertionError(result);
        try {
            ((Map) result).put("x", 1);
            throw new AssertionError("unchecked result");
        } catch (ClassCastException expected) {}
        combine(Collectors.groupingBy(x -> x, () -> checked(new TreeMap<>(String.CASE_INSENSITIVE_ORDER)),
                Collectors.joining()));
        Map<String, String> identity = Stream.of(new String("a"), new String("a")).collect(
                Collectors.groupingBy(x -> x, () -> checked(new IdentityHashMap<>()), Collectors.joining()));
        if (identity.size() != 2) throw new AssertionError("identity");
        Map<String, String> ordered = Stream.of("z", "a", "z").collect(
                Collectors.groupingBy(x -> x, () -> checked(new LinkedHashMap<>()), Collectors.joining()));
        if (!"z".equals(ordered.keySet().iterator().next()) || !"zz".equals(ordered.get("z")))
            throw new AssertionError(ordered);
        System.out.println("JDK-8207956 PASS");
    }
}
