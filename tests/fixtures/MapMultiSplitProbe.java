import java.util.Spliterator;
import java.util.stream.*;

public class MapMultiSplitProbe {
    static void partition(Spliterator<?> tail) {
        Spliterator<?> head = tail.trySplit();
        if (head == null) throw new AssertionError("missing mapMulti split");
        StringBuilder first = new StringBuilder();
        StringBuilder last = new StringBuilder();
        head.tryAdvance(n -> first.append(n).append(','));
        tail.tryAdvance(n -> last.append(n).append(','));
        head.forEachRemaining(n -> first.append(n).append(','));
        tail.forEachRemaining(n -> last.append(n).append(','));
        System.out.println(first.append('/').append(last));
    }

    static void parallel() {
        partition(Stream.of(1, 2, 3, 4).parallel().<Integer>mapMulti((n, out) -> {
            out.accept(n);
            out.accept(-n);
        }).spliterator());
        partition(Stream.of(1, 2, 3, 4).parallel().mapMultiToInt((n, out) -> out.accept(n)).spliterator());
        partition(Stream.of(1, 2, 3, 4).parallel().mapMultiToLong((n, out) -> out.accept(n)).spliterator());
        partition(Stream.of(1, 2, 3, 4).parallel().mapMultiToDouble((n, out) -> out.accept(n)).spliterator());
        partition(IntStream.range(1, 5).parallel().mapMulti((n, out) -> {
            out.accept(n);
            out.accept(-n);
        }).spliterator());
        partition(LongStream.range(1, 5).parallel().mapMulti((n, out) -> {
            out.accept(n);
            out.accept(-n);
        }).spliterator());
        partition(DoubleStream.of(1, 2, 3, 4).parallel().mapMulti((n, out) -> {
            out.accept(n);
            out.accept(-n);
        }).spliterator());
    }

    public static void main(String[] args) {
        parallel();
        StringBuilder trace = new StringBuilder();
        Spliterator<String> ref = Stream.of("a", "b").<String>mapMulti((s, out) -> {
            trace.append('[');
            out.accept(s);
            out.accept(s + s);
            trace.append(']');
        }).peek(s -> trace.append('/').append(s)).spliterator();
        System.out.println(ref.estimateSize() + "/" + ref.getExactSizeIfKnown());
        System.out.println(ref.trySplit() == null);
        ref.tryAdvance(s -> trace.append('+').append(s));
        System.out.println(trace + "/" + ref.estimateSize());
        ref.forEachRemaining(s -> trace.append('+').append(s));
        System.out.println(ref.tryAdvance(s -> trace.append('!')));
        System.out.println(trace);

        Spliterator.OfInt ints = IntStream.of(1, 2).mapMulti((n, out) -> {
            trace.append('(');
            out.accept(n);
            out.accept(-n);
            trace.append(')');
        }).limit(3).spliterator();
        ints.tryAdvance((int n) -> trace.append(n));
        ints.forEachRemaining((int n) -> trace.append(n));
        System.out.println(trace);

        Spliterator.OfLong longs = LongStream.of(1, 2).mapMulti((n, out) -> {
            try {
                out.accept(-n);
            } catch (IllegalArgumentException e) {
                trace.append('!');
                out.accept(n);
            }
        }).spliterator();
        longs.forEachRemaining((long n) -> {
            if (n < 0) throw new IllegalArgumentException();
            trace.append(n);
        });
        System.out.println(longs.tryAdvance((long n) -> trace.append('?')));
        System.out.println(trace);

        Spliterator.OfDouble doubles = DoubleStream.of(0.5, 1.5).mapMulti((n, out) -> {
            trace.append('{');
            out.accept(n);
            out.accept(-n);
            trace.append('}');
        }).spliterator();
        doubles.tryAdvance((double n) -> trace.append(n));
        doubles.forEachRemaining((double n) -> trace.append(n));
        System.out.println(trace);
    }
}
