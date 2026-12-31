import java.util.Random;
import java.util.Spliterator;

public class RandomActionProbe {
    public static void main(String[] args) {
        Random r = new Random(9);
        Spliterator.OfInt ints = r.ints(5).spliterator();
        try {
            ints.tryAdvance((int n) -> {
                System.out.println(n + "/" + ints.estimateSize());
                throw new IllegalStateException();
            });
        } catch (IllegalStateException expected) {
            System.out.println(ints.estimateSize());
        }
        ints.tryAdvance((int n) -> System.out.println(n + "/" + ints.estimateSize()));
        ints.forEachRemaining((int n) -> System.out.println(n + "/" + ints.estimateSize()));
        System.out.println(ints.estimateSize());
        Spliterator.OfLong longs = r.longs(3).spliterator();
        try {
            longs.forEachRemaining((long n) -> {
                System.out.println(n + "/" + longs.estimateSize());
                throw new IllegalStateException();
            });
        } catch (IllegalStateException expected) {
            System.out.println(longs.estimateSize());
        }
        System.out.println(longs.trySplit() == null);
        Spliterator.OfDouble doubles = r.doubles(3).spliterator();
        doubles.tryAdvance((double n) -> System.out.println(Double.doubleToLongBits(n)));
        doubles.forEachRemaining((double n) -> System.out.println(doubles.estimateSize()));
        System.out.println(r.nextInt());
    }
}
