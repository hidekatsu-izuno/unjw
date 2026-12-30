import java.util.*;
import java.util.stream.*;

public class MappedConcatProbe {
    static Stream<Integer> source(Collection<Integer> c, int mask) {
        Stream<Integer> s = (mask & 1) == 0 ? c.stream() : c.parallelStream();
        return (mask & 2) == 0 ? s : s.unordered();
    }

    static void check(BaseStream<?, ?> result) {
        boolean parallel = result.isParallel();
        Spliterator<?> s = result.spliterator();
        int flags = Spliterator.DISTINCT | Spliterator.SORTED | Spliterator.ORDERED;
        Stream<?> values = StreamSupport.stream(s, false);
        if (!s.hasCharacteristics(Spliterator.ORDERED)) values = values.sorted();
        System.out.println(parallel + "/" + (s.characteristics() & flags)
                + "/" + values.collect(Collectors.toList()));
    }

    static void checkMode(Stream<Integer> source, BaseStream<?, ?> mapped) {
        if (mapped.isParallel() || mapped.parallel() != mapped || !source.isParallel())
            throw new AssertionError("parallel");
        if (mapped.sequential() != mapped || source.isParallel())
            throw new AssertionError("sequential");
        source.parallel();
        mapped.spliterator();
        if (!mapped.isParallel()) throw new AssertionError("lost mode after spliterator");
        mapped.sequential();
        if (mapped.isParallel() || source.isParallel()) throw new AssertionError("shared mode");
        mapped.close();
    }

    public static void main(String[] args) {
        Stream<Integer> ints = Stream.of(1), longs = Stream.of(2), doubles = Stream.of(3);
        checkMode(ints, ints.mapToInt(Integer::intValue));
        checkMode(longs, longs.mapToLong(Integer::longValue));
        checkMode(doubles, doubles.mapToDouble(Integer::doubleValue));
        Collection<Integer> a = Arrays.asList(5, 3, 4, 1, 1);
        for (Collection<Integer> b : Arrays.asList(a, new LinkedHashSet<>(a), new TreeSet<>(a), new LinkedList<Integer>())) {
            for (int mask = 0; mask < 16; mask++) {
                int right = mask >> 2;
                check(LongStream.concat(source(a, mask).mapToLong(Integer::longValue),
                        source(b, right).mapToLong(Integer::longValue)));
                check(Stream.concat(source(a, mask), source(b, right)));
                check(IntStream.concat(source(a, mask).mapToInt(Integer::intValue),
                        source(b, right).mapToInt(Integer::intValue)));
                check(DoubleStream.concat(source(a, mask).mapToDouble(Integer::doubleValue),
                        source(b, right).mapToDouble(Integer::doubleValue)));
            }
        }
    }
}
