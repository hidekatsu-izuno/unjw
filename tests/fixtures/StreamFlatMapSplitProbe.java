import java.util.Spliterator;
import java.util.stream.*;

public class StreamFlatMapSplitProbe {
    static int opened;
    static int closed;

    static Stream<Integer> source() {
        return Stream.of(1, 2, 3, 4, 5, 6, 7, 8).parallel();
    }

    static Stream<Integer> child(int n) {
        if (n == 2) return null;
        opened++;
        Stream<Integer> result = n == 3 ? Stream.empty() : Stream.of(n, -n);
        return result.onClose(() -> closed++);
    }

    static void drain(Spliterator<?> part, StringBuilder text) {
        if (part == null) throw new AssertionError("missing split");
        System.out.print(part.estimateSize() + "/" + part.getExactSizeIfKnown()
            + "/" + part.characteristics() + " ");
        part.tryAdvance(n -> text.append(n).append(','));
        part.forEachRemaining(n -> text.append(n).append(','));
    }

    static void check(Spliterator<?> tail) {
        Spliterator<?> middle = tail.trySplit();
        if (middle == null) throw new AssertionError("did not split the input");
        Spliterator<?> head = middle.trySplit();
        if (opened != 0) throw new AssertionError("eager flatMap");
        StringBuilder a = new StringBuilder(), b = new StringBuilder(), c = new StringBuilder();
        drain(tail, c);
        drain(head, a);
        drain(middle, b);
        System.out.println(a.append(b).append(c));
    }

    public static void main(String[] args) {
        check(source().flatMapToInt(n -> IntStream.of(n, -n)).spliterator());
        check(source().flatMapToLong(n -> LongStream.of(n, n * 10000000000L)).spliterator());
        check(source().flatMapToDouble(n -> DoubleStream.of(n, n + 0.5)).spliterator());
        check(IntStream.rangeClosed(1, 8).parallel().flatMap(n -> IntStream.of(n, -n)).spliterator());
        check(LongStream.range(0, 8).parallel().flatMap(n -> LongStream.of(n, -n)).spliterator());
        check(DoubleStream.of(1, 2, 3, 4, 5, 6, 7, 8).parallel()
            .flatMap(n -> DoubleStream.of(n, -n)).spliterator());
        check(source().flatMap(StreamFlatMapSplitProbe::child).map(n -> n * 3).spliterator());
        System.out.println(opened + "/" + closed);
        if (opened != 7 || closed != opened) throw new AssertionError("nested close");
        Spliterator<Integer> partial = source().flatMap(n -> Stream.of(n, -n)).spliterator();
        partial.tryAdvance(System.out::println);
        Spliterator<Integer> first = partial.trySplit();
        if (first != null) first.forEachRemaining(n -> System.out.print(n + ","));
        System.out.print("/");
        partial.forEachRemaining(n -> System.out.print(n + ","));
        System.out.println();
        System.out.println(source().sequential().flatMap(Stream::of).spliterator().trySplit() == null);
    }
}
