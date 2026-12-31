import java.util.Map;
import java.util.Set;
import java.util.stream.Collector;
import java.util.stream.Stream;

import static java.util.stream.Collector.Characteristics.*;
import static java.util.stream.Collectors.*;

public class TeeingProbe {
    static StringBuilder trace = new StringBuilder();

    static Collector<String, StringBuilder, String> traced(String id) {
        return Collector.of(
            () -> { trace.append("s" + id); return new StringBuilder(); },
            (builder, value) -> { trace.append(id + value); builder.append(value); },
            (left, right) -> {
                trace.append("c" + id);
                return new StringBuilder().append(left).append("+").append(right);
            },
            builder -> { trace.append("f" + id); return id + builder.toString(); },
            CONCURRENT, UNORDERED);
    }

    static <A> void combine(Collector<String, A, String> collector) {
        A left = collector.supplier().get();
        A right = collector.supplier().get();
        collector.accumulator().accept(left, "a");
        collector.accumulator().accept(right, "b");
        A result = collector.combiner().apply(left, right);
        collector.accumulator().accept(result, "c");
        System.out.println(collector.finisher().apply(result));
        System.out.println(trace);
    }

    static <A> void split(Collector<String, A, String> collector) {
        java.util.Spliterator<String> tail = Stream.of("a", "bb", "c", "dd", "e")
            .parallel().filter(s -> !s.equals("c")).spliterator();
        java.util.Spliterator<String> head = tail.trySplit();
        A left = collector.supplier().get();
        A right = collector.supplier().get();
        java.util.function.BiConsumer<A, String> add = collector.accumulator();
        head.forEachRemaining(s -> add.accept(left, s));
        tail.forEachRemaining(s -> add.accept(right, s));
        System.out.println(collector.finisher().apply(collector.combiner().apply(left, right)));
    }

    static void flags(Collector<?, ?, ?> c) {
        Set<Collector.Characteristics> flags = c.characteristics();
        System.out.println(flags.contains(UNORDERED) + "/" + flags.contains(CONCURRENT) + "/" + flags.contains(IDENTITY_FINISH));
        try {
            flags.add(IDENTITY_FINISH);
            throw new AssertionError("mutable characteristics");
        } catch (UnsupportedOperationException expected) {
            System.out.println("immutable");
        }
    }

    static void reject(Runnable action) {
        try {
            action.run();
            throw new AssertionError("accepted null");
        } catch (NullPointerException expected) {
            System.out.println(expected.getMessage());
        }
    }

    public static void main(String[] args) {
        Collector<String, ?, String> pair = teeing(traced("L"), traced("R"), (l, r) -> {
            trace.append('M');
            return l + "/" + r;
        });
        combine(pair);
        flags(pair);
        flags(teeing(traced("x"), toSet(), (a, b) -> a));
        flags(teeing(toList(), toList(), (a, b) -> a));
        Collector<String, ?, String> summary = teeing(counting(), joining(","), (count, text) -> count + ":" + text);
        System.out.println(Stream.<String>empty().collect(summary));
        System.out.println(Stream.of("a", "bc").collect(summary));
        Map<Integer, String> groups = Stream.of("a", "b", "cd").collect(groupingBy(String::length, summary));
        System.out.println(groups.get(1) + "/" + groups.get(2));
        String nested = Stream.of("a", "bc").collect(teeing(summary, summingInt(String::length), (s, n) -> s + "/" + n));
        System.out.println(nested);
        split(summary);
        Collector<String, ?, String> maps = teeing(
            toConcurrentMap(String::length, s -> 1, Integer::sum),
            toConcurrentMap(String::length, String::length, Integer::sum),
            (counts, totals) -> counts.get(1) + "/" + counts.get(2) + ":" + totals.get(2));
        flags(maps);
        split(maps);
        System.out.println(Stream.of("a", "bb", "dd", "e").parallel().collect(maps));
        reject(() -> teeing(null, toList(), (a, b) -> a));
        reject(() -> teeing(toList(), null, (a, b) -> b));
        reject(() -> teeing(toList(), toList(), null));
    }
}
