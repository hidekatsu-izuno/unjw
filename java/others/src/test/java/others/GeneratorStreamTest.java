// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import java.util.random.*;
import java.util.random.RandomGenerator.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class GeneratorStreamTest {
    @Test void seededPrimitiveStreamsMatchSuccessiveScalarCalls() {
        RandomGenerator source = new SplittableRandom(42);
        RandomGenerator reference = new SplittableRandom(42);
        source.ints().limit(16).forEachOrdered(value -> assertEquals(reference.nextInt(), value));
        source.longs().limit(16).forEachOrdered(value -> assertEquals(reference.nextLong(), value));
        source.doubles().limit(16).forEachOrdered(value -> assertEquals(reference.nextDouble(), value));
        assertArrayEquals(new double[]{reference.nextDouble(), reference.nextDouble()},
                source.doubles(2).toArray());
        var bounded = source.doubles(-0.5, 0.25).limit(32).toArray();
        for (double x : bounded) assertTrue(x >= -0.5 && x < 0.25);
        assertArrayEquals(new long[]{7, 7, 7}, source.longs(3, 7, 8).toArray());
        assertThrows(IllegalArgumentException.class, () -> source.doubles(-1));
        assertThrows(IllegalArgumentException.class, () -> source.longs(1, 8, 8));
    }

    @Test void splitGeneratorStreamUsesTheRequestedNumberOfIndependentChildren() {
        SplittableGenerator source = new SplittableRandom(77);
        var children = source.rngs(4).toList();
        var reference = new SplittableRandom(77).splits(4).toList();
        assertEquals(4, children.size());
        assertEquals(4, new HashSet<>(children).size());
        for (int i = 0; i < 4; i++)
            assertEquals(reference.get(i).nextLong(), children.get(i).nextLong());
        assertThrows(IllegalArgumentException.class, () -> source.rngs(-1));
    }

    // A counter makes the distance and copy semantics of the default stream methods observable.
    static class Counter implements ArbitrarilyJumpableGenerator {
        long position;
        Counter(long start) { position = start; }
        public long nextLong() { return position++; }
        public double jumpDistance() { return 8; }
        public double leapDistance() { return 64; }
        public Counter copy() { return new Counter(position); }
        public void jumpPowerOfTwo(int n) { jump(Math.scalb(1.0, n)); }
        public void jump(double distance) { position += (long) distance; }
    }

    @Test void jumpsYieldCopiesBeforeAdvancingTheOriginal() {
        ArbitrarilyJumpableGenerator generator = new Counter(4);
        var snapshot = generator.copy();
        generator.jump(3);
        generator.jump();
        generator.leap();
        assertEquals(4, snapshot.nextLong());
        JumpableGenerator source = generator;
        var copies = source.jumps().limit(3).toList();
        assertEquals(List.of(79L, 87L, 95L), copies.stream().map(RandomGenerator::nextLong).toList());
        assertEquals(103, source.nextLong());
        assertEquals(80, copies.getFirst().nextLong());
    }
}
