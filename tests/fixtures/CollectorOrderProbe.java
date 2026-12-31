import java.util.Collections;
import java.util.Set;
import java.util.function.*;
import java.util.stream.*;

public class CollectorOrderProbe implements Collector<String, StringBuilder, String> {
    final StringBuilder trace = new StringBuilder();
    boolean fail;
    boolean failSupplier;
    Set<Characteristics> flags = Collections.emptySet();

    public Supplier<StringBuilder> supplier() {
        trace.append('S');
        return () -> {
            trace.append('s');
            if (failSupplier) throw new IllegalStateException();
            return new StringBuilder();
        };
    }

    public BiConsumer<StringBuilder, String> accumulator() {
        trace.append('A');
        return (b, value) -> {
            trace.append('a').append(value);
            b.append(value);
            if ("!".equals(value)) throw new IllegalStateException();
        };
    }

    public BinaryOperator<StringBuilder> combiner() {
        trace.append('C');
        if (fail) throw new IllegalArgumentException();
        return (a, b) -> { throw new AssertionError("sequential combine"); };
    }

    public Set<Characteristics> characteristics() {
        trace.append('H');
        return flags;
    }

    public Function<StringBuilder, String> finisher() {
        trace.append('F');
        return b -> {
            trace.append('f');
            return b.toString();
        };
    }

    static void parallel(boolean ordered, boolean concurrent, boolean unordered) {
        CollectorOrderProbe c = new CollectorOrderProbe();
        if (concurrent) {
            c.flags = unordered
                ? java.util.EnumSet.of(Characteristics.CONCURRENT, Characteristics.UNORDERED)
                : Collections.singleton(Characteristics.CONCURRENT);
        }
        Stream<String> source = Stream.of("p").parallel();
        if (!ordered) source = source.unordered();
        System.out.println(source.collect(c) + "/" + c.trace);
    }

    public static void main(String[] args) {
        parallel(true, false, false);
        parallel(true, true, false);
        parallel(false, true, false);
        parallel(true, true, true);
        CollectorOrderProbe concurrent = new CollectorOrderProbe();
        concurrent.flags = java.util.EnumSet.of(Characteristics.CONCURRENT, Characteristics.UNORDERED);
        concurrent.fail = true;
        concurrent.failSupplier = true;
        Stream<String> retry = Stream.of("r").parallel();
        try {
            retry.collect(concurrent);
        } catch (RuntimeException e) {
            System.out.println(e.getClass().getSimpleName() + "/" + concurrent.trace);
        }
        concurrent.fail = concurrent.failSupplier = false;
        System.out.println(retry.collect(concurrent) + "/" + concurrent.trace);
        CollectorOrderProbe lazy = new CollectorOrderProbe();
        lazy.flags = Collections.singleton(Characteristics.CONCURRENT);
        Stream<String> boxed = StreamSupport.intStream(() -> {
            lazy.trace.append('I');
            return IntStream.of(7).spliterator();
        }, java.util.Spliterator.ORDERED | java.util.Spliterator.SIZED
            | java.util.Spliterator.SUBSIZED | java.util.Spliterator.IMMUTABLE, true)
            .unordered().boxed().map(Object::toString);
        System.out.println(boxed.collect(lazy) + "/" + lazy.trace);
        CollectorOrderProbe collector = new CollectorOrderProbe();
        Stream<String> stream = Stream.of("x", "y");
        collector.fail = true;
        try {
            stream.collect(collector);
        } catch (IllegalArgumentException e) {
            collector.trace.append('/');
        }
        collector.fail = false;
        System.out.println(stream.collect(collector));
        System.out.println(collector.trace);
        System.out.println(Stream.of("a", "b").collect(Collectors.toList()).size());
    }
}
