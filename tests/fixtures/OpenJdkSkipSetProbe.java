import java.util.*;
import java.util.concurrent.ConcurrentSkipListSet;

public class OpenJdkSkipSetProbe {
    public static void main(String[] args) {
        ConcurrentSkipListSet<String> insensitive =
                new ConcurrentSkipListSet<>(String.CASE_INSENSITIVE_ORDER);
        insensitive.addAll(Arrays.asList("A", "B", "C"));
        if (insensitive.removeAll(Collections.singletonList("a")) || insensitive.size() != 3)
            throw new AssertionError("receiver comparator used");
        if (!insensitive.descendingSet().removeAll(Arrays.asList(null, "B", "c"))
                || !Arrays.equals(insensitive.toArray(), new Object[]{"A", "C"}))
            throw new AssertionError("descending view");

        ConcurrentSkipListSet<String> natural =
                new ConcurrentSkipListSet<>(Arrays.asList("a", "b", "c"));
        if (!natural.removeAll(insensitive) || !natural.equals(Collections.singleton("b")))
            throw new AssertionError("argument comparator ignored");
        if (!natural.removeAll(natural) || !natural.isEmpty())
            throw new AssertionError("self");
        try {
            natural.removeAll(null);
            throw new AssertionError("null collection");
        } catch (NullPointerException expected) {}
        System.out.println("JDK-8218945 PASS");
    }
}
