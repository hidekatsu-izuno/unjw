import java.util.AbstractMap;
import java.util.AbstractSet;
import java.util.Collection;
import java.util.Iterator;
import java.util.Map;
import java.util.NoSuchElementException;
import java.util.Set;

public class CoreLibrarySetProbe extends AbstractMap<Long, Long> {
    // Represent the entries i -> i for 0 <= i < end without allocating the range.
    static final class Entries extends AbstractSet<Map.Entry<Long, Long>> {
        final long end;

        Entries(long end) { this.end = end; }

        public int size() { return (int) Math.min(end, Integer.MAX_VALUE); }

        public boolean containsAll(Collection<?> other) {
            if (other instanceof Entries) return end >= ((Entries) other).end;
            return super.containsAll(other);
        }

        public Iterator<Map.Entry<Long, Long>> iterator() {
            return new Iterator<Map.Entry<Long, Long>>() {
                long i;
                public boolean hasNext() { return i < end; }
                public Map.Entry<Long, Long> next() {
                    if (!hasNext()) throw new NoSuchElementException();
                    long value = i++;
                    return new SimpleImmutableEntry<>(value, value);
                }
            };
        }
    }

    private final Entries entries;
    CoreLibrarySetProbe(long end) { entries = new Entries(end); }
    public Set<Map.Entry<Long, Long>> entrySet() { return entries; }

    static void check(long n, long m) {
        Map<Long, Long> a = new CoreLibrarySetProbe(n);
        Map<Long, Long> b = new CoreLibrarySetProbe(m);
        if (a.entrySet().equals(b.entrySet()) != (n == m)
                || b.entrySet().equals(a.entrySet()) != (n == m)
                || a.equals(b) != (n == m) || b.equals(a) != (n == m))
            throw new AssertionError(n + " vs " + m);
    }

    public static void main(String[] args) {
        long max = Integer.MAX_VALUE;
        check(2, 2);
        check(2, 3);
        check(max, max + 1);
        check(max + 1, max + 2);
        check(max + 1, max + 1);
        System.out.println("JDK-6576056 PASS");
    }
}
