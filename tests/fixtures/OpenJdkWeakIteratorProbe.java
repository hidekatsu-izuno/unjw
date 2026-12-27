import java.util.Iterator;
import java.util.NoSuchElementException;
import java.util.WeakHashMap;

public class OpenJdkWeakIteratorProbe {
    static void exhausted(int view, boolean next) {
        WeakHashMap<String, String> map = new WeakHashMap<>();
        map.put("key", "value");
        Iterator<?> iterator = view == 0 ? map.keySet().iterator()
            : view == 1 ? map.values().iterator() : map.entrySet().iterator();
        iterator.next();
        if (next) {
            try {
                iterator.next();
                throw new AssertionError("JDK-8003417 next past end");
            } catch (NoSuchElementException expected) {}
        } else if (iterator.hasNext()) {
            throw new AssertionError("JDK-8003417 hasNext");
        }
        iterator.remove();
        if (!map.isEmpty()) throw new AssertionError("JDK-8003417 lost last key");
        try {
            iterator.remove();
            throw new AssertionError("JDK-8003417 repeated removal");
        } catch (IllegalStateException expected) {}
    }

    public static void main(String[] args) {
        for (int view = 0; view < 3; view++) {
            exhausted(view, true);
            exhausted(view, false);
        }
    }
}
