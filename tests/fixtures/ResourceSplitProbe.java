import java.io.IOException;
import java.io.UncheckedIOException;
import java.net.URL;
import java.util.Enumeration;
import java.util.NoSuchElementException;
import java.util.Spliterator;
import java.util.stream.Stream;

public class ResourceSplitProbe extends ClassLoader {
    int calls;
    int reads;
    boolean fail;

    @Override
    public Enumeration<URL> getResources(String name) throws IOException {
        calls++;
        if (fail) throw new IOException("lookup");
        int size = Integer.parseInt(name);
        return new Enumeration<URL>() {
            int index;
            public boolean hasMoreElements() { return index < size; }
            public URL nextElement() {
                if (!hasMoreElements()) throw new NoSuchElementException();
                reads++;
                try {
                    return new URL("file:/item-" + index++);
                } catch (IOException e) {
                    throw new AssertionError(e);
                }
            }
        };
    }

    void state(String step) {
        System.out.println(step + " " + calls + "/" + reads);
    }

    void check(boolean parallel, boolean wrapped) {
        Stream<URL> stream = resources("1031");
        if (parallel) stream = stream.parallel();
        if (wrapped) stream = stream.map(u -> u);
        Spliterator<URL> tail = stream.spliterator();
        state("view");
        if (wrapped && !parallel) {
            if (tail.trySplit() != null) throw new AssertionError();
            state("sequential split");
        }
        System.out.println(tail.characteristics());
        state("flags");
        Spliterator<URL> head = tail.trySplit();
        state("split");
        int[] next = {0};
        java.util.function.Consumer<URL> accept = url -> {
            if (!url.getPath().equals("/item-" + next[0]++)) throw new AssertionError(url);
        };
        if (head != null) {
            System.out.println(head.characteristics() + "/" + head.estimateSize()
                + "/" + head.getExactSizeIfKnown());
            head.forEachRemaining(accept);
        }
        tail.forEachRemaining(accept);
        if (next[0] != 1031) throw new AssertionError(next[0]);
        state("end");
    }

    void failure(boolean wrapped) {
        Stream<URL> stream = resources("3").parallel();
        if (wrapped) stream = stream.filter(u -> true);
        Spliterator<URL> tail = stream.spliterator();
        fail = true;
        try {
            System.out.println("flags " + tail.characteristics());
        } catch (UncheckedIOException e) {
            System.out.println("flags " + e.getCause().getMessage());
        }
        state("failed");
        fail = false;
        try {
            Spliterator<URL> first = tail.trySplit();
            System.out.println(first == null ? "no split" : first.estimateSize());
        } catch (RuntimeException e) {
            System.out.println(e.getClass().getSimpleName());
        }
        state("retry");
    }

    public static void main(String[] args) {
        for (boolean wrapped : new boolean[]{false, true}) {
            new ResourceSplitProbe().check(false, wrapped);
            new ResourceSplitProbe().check(true, wrapped);
            new ResourceSplitProbe().failure(wrapped);
        }
    }
}
