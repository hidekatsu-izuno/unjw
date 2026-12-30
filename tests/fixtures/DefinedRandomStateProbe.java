import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.SplittableRandom;
import java.util.random.RandomGenerator;
import java.util.random.RandomGeneratorFactory;

public class DefinedRandomStateProbe extends ClassLoader {
    public static class Reader {
        public static RandomGenerator[] create() {
            var values = new ArrayList<>(List.of(1, 2, 3, 4));
            Collections.shuffle(values);
            Collections.sort(values);
            System.out.println(values);
            return new RandomGenerator[] {
                new SplittableRandom(),
                RandomGenerator.of("L64X128MixRandom"),
                RandomGenerator.of("Xoshiro256PlusPlus"),
                new SplittableRandom(43),
                RandomGeneratorFactory.of("L64X128MixRandom").create(43),
                RandomGeneratorFactory.of("Xoshiro256PlusPlus").create(43)
            };
        }
    }

    private RandomGenerator[] read() throws Exception {
        try (var stream = getResourceAsStream("Reader.bin")) {
            byte[] bytes = stream.readAllBytes();
            var type = defineClass("DefinedRandomStateProbe$Reader", bytes, 0, bytes.length);
            return (RandomGenerator[]) type.getMethod("create").invoke(null);
        }
    }

    public static void main(String[] args) throws Exception {
        var first = new DefinedRandomStateProbe().read();
        var values = new ArrayList<>(List.of(1, 2, 3, 4));
        Collections.shuffle(values);
        Collections.sort(values);
        System.out.println(values);
        var main = new RandomGenerator[] {
            new SplittableRandom(),
            RandomGenerator.of("L64X128MixRandom"),
            RandomGenerator.of("Xoshiro256PlusPlus"),
            new SplittableRandom(43),
            RandomGeneratorFactory.of("L64X128MixRandom").create(43),
            RandomGeneratorFactory.of("Xoshiro256PlusPlus").create(43)
        };
        var second = new DefinedRandomStateProbe().read();
        for (int i = 0; i < main.length; i++) {
            if (main[i] == first[i] || first[i] == second[i]) throw new AssertionError(i);
            long a = first[i].nextLong();
            long b = main[i].nextLong();
            long c = second[i].nextLong();
            if (i >= 3) {
                if (a != b || b != c) throw new AssertionError(i);
                System.out.println(a);
            }
        }
    }
}
