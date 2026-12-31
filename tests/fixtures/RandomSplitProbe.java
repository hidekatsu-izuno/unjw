import java.util.Random;
import java.util.Spliterator;
import java.util.SplittableRandom;
import java.util.concurrent.ThreadLocalRandom;
import java.util.function.IntConsumer;

public class RandomSplitProbe {
    static void show(Spliterator<?> s) {
        System.out.println(s.characteristics() + "/" + s.estimateSize() + "/" + s.getExactSizeIfKnown());
    }

    static void split(Spliterator.OfInt tail) {
        show(tail);
        Spliterator.OfInt head = tail.trySplit();
        show(head);
        show(tail);
        head.tryAdvance((int n) -> {});
        tail.tryAdvance((int n) -> {});
        show(head);
        show(tail);
    }

    static void draws(Spliterator.OfInt tail) {
        Spliterator.OfInt head = tail.trySplit();
        IntConsumer print = value -> System.out.println(value);
        tail.tryAdvance(print);
        head.forEachRemaining(print);
        tail.forEachRemaining(print);
        show(head);
        show(tail);
    }

    public static void main(String[] args) {
        Random r = new Random(42);
        SplittableRandom s = new SplittableRandom(42);
        ThreadLocalRandom t = ThreadLocalRandom.current();
        split(r.ints(17).spliterator());
        split(s.ints(17, -7, 20).spliterator());
        split(t.ints(17).spliterator());
        split(r.ints(Long.MAX_VALUE).spliterator());
        show(r.longs(2).spliterator());
        show(s.doubles(2).spliterator());
        show(t.doubles(2, -1, 1).spliterator());
        draws(r.ints(9, 0, 100).parallel().spliterator());
        draws(s.ints(9, 0, 100).parallel().spliterator());
        Spliterator.OfLong left = s.longs(11, -20, 50).spliterator().trySplit();
        left.trySplit().forEachRemaining((long n) -> System.out.println(n));
        left.forEachRemaining((long n) -> System.out.println(n));
        s.doubles(4).spliterator().trySplit().forEachRemaining(
            (double n) -> System.out.println(Double.doubleToLongBits(n)));
        Spliterator.OfInt unlimited = s.ints(-8, 14).spliterator();
        unlimited.trySplit().tryAdvance((int n) -> System.out.println(n));
        unlimited.tryAdvance((int n) -> System.out.println(n));
        System.out.println(r.nextInt());
        System.out.println(s.nextInt());
    }
}
