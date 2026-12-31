import java.util.Arrays;
import java.util.Spliterator;
import java.util.function.Consumer;
import java.util.function.LongConsumer;
import java.util.stream.Stream;
import java.util.stream.StreamSupport;

public class SuppliedStreamProbe {
    static class Empty implements Spliterator<String> {
        public boolean tryAdvance(Consumer<? super String> action) { return false; }
        public long getExactSizeIfKnown() { System.out.println("exact"); return 0; }
        public long estimateSize() { return 0; }
        public int characteristics() { return SIZED; }
        public Spliterator<String> trySplit() { return null; }
        public String toString() { return "custom"; }
    }

    static class EmptyLong implements Spliterator.OfLong {
        public boolean tryAdvance(LongConsumer action) { return false; }
        public long getExactSizeIfKnown() { System.out.println("exact long"); return 0; }
        public long estimateSize() { return 0; }
        public int characteristics() { return SIZED; }
        public Spliterator.OfLong trySplit() { return null; }
        public String toString() { return "custom long"; }
    }

    static int calls;
    static Stream<String> source(boolean parallel) {
        return StreamSupport.stream(() -> {
            calls++;
            return Arrays.asList("A", "B", "C", "D").spliterator();
        }, Spliterator.ORDERED | Spliterator.SIZED | Spliterator.SUBSIZED, parallel);
    }
    public static void main(String[] args) {
        Spliterator<String> empty = StreamSupport.stream(Empty::new, Spliterator.SIZED, false).spliterator();
        System.out.println(empty.getExactSizeIfKnown());
        System.out.println(empty.toString());
        Spliterator.OfLong longs = StreamSupport.longStream(EmptyLong::new, Spliterator.SIZED, false).spliterator();
        System.out.println(longs.getExactSizeIfKnown());
        System.out.println(longs.toString());
        Spliterator<String> wrapped = source(false).map(s -> s).spliterator();
        System.out.println(wrapped.trySplit() == null);
        System.out.println(calls);
        System.out.println(wrapped.characteristics());
        System.out.println(calls);
        System.out.println(wrapped.estimateSize());
        System.out.println(calls);
        source(false).close();
        System.out.println(calls);
        Stream<String> stream = source(true);
        System.out.println(stream.isParallel());
        Spliterator<String> split = stream.spliterator();
        System.out.println(calls);
        System.out.println(split.characteristics());
        System.out.println(calls);
        System.out.println(split.getExactSizeIfKnown());
        Spliterator<String> first = split.trySplit();
        first.forEachRemaining(System.out::println);
        split.forEachRemaining(System.out::println);
        System.out.println(calls);
        System.out.println(source(false).count());
        System.out.println(calls);
        System.out.println(source(false).limit(0).count());
        System.out.println(calls);
        try {
            StreamSupport.stream(null, 0, false);
        } catch (NullPointerException e) {
            System.out.println("null");
        }
    }
}
