import java.util.Collections;
import java.util.Iterator;
import java.util.List;
import java.util.TreeSet;

public class OpenJdkSortedRangeProbe {
    static void invalidRemove(Iterator<Integer> it) {
        try {
            it.remove();
            throw new AssertionError("remove without next");
        } catch (IllegalStateException expected) {
        }
    }

    public static void main(String[] args) {
        var set = Collections.synchronizedSortedSet(new TreeSet<>(List.of(1, 2, 3, 4)));
        var range = set.reversed().headSet(2);
        range.clear();
        if (!set.equals(new TreeSet<>(List.of(1, 2)))) throw new AssertionError(set);
        set.addAll(List.of(3, 4, 5, 6));
        var it = range.iterator();
        invalidRemove(it);
        if (it.next() != 6 || !it.hasNext()) throw new AssertionError();
        it.remove();
        invalidRemove(it);
        if (set.contains(6) || it.next() != 5) throw new AssertionError();
        range.removeIf(i -> i == 4);
        range.retainAll(List.of(3));
        if (!set.equals(new TreeSet<>(List.of(1, 2, 3)))) throw new AssertionError(set);
    }
}
