/*
 * Copyright (c) 2012, 2013, Oracle and/or its affiliates. All rights reserved.
 * DO NOT ALTER OR REMOVE COPYRIGHT NOTICES OR THIS FILE HEADER.
 *
 * This code is free software; you can redistribute it and/or modify it
 * under the terms of the GNU General Public License version 2 only, as
 * published by the Free Software Foundation.
 *
 * This code is distributed in the hope that it will be useful, but WITHOUT
 * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
 * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License
 * version 2 for more details (a copy is included in the LICENSE file that
 * accompanied this code).
 *
 * You should have received a copy of the GNU General Public License version
 * 2 along with this work; if not, write to the Free Software Foundation,
 * Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301 USA.
 *
 * Please contact Oracle, 500 Oracle Parkway, Redwood Shores, CA 94065 USA
 * or visit www.oracle.com if you need additional information or have any
 * questions.
 */
package org.openjdk.tests.java.util.stream;



import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.util.Arrays;
import java.util.List;
import java.util.Random;
import java.util.Spliterator;
import java.util.TreeSet;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.IntConsumer;
import java.util.stream.Collectors;
import java.util.stream.IntStream;


/**
 * @test
 * @bug 8153293
 */

public class IntPrimitiveOpsTests {

    @org.junit.jupiter.api.Test
    public void testSum() {
        long sum = IntStream.range(1, 10).filter(i -> i % 2 == 0).sum();
        ValueAssertions.assertValueEquals(sum, 20);
    }

    @org.junit.jupiter.api.Test
    public void testMap() {
        long sum = IntStream.range(1, 10).filter(i -> i % 2 == 0).map(i -> i * 2).sum();
        ValueAssertions.assertValueEquals(sum, 40);
    }

    @org.junit.jupiter.api.Test
    public void testParSum() {
        long sum = IntStream.range(1, 10).parallel().filter(i -> i % 2 == 0).sum();
        ValueAssertions.assertValueEquals(sum, 20);
    }

    @org.junit.jupiter.api.Test
    public void testTee() {
        int[] teeSum = new int[1];
        long sum = IntStream.range(1, 10).filter(i -> i % 2 == 0).peek(i -> { teeSum[0] = teeSum[0] + i; }).sum();
        ValueAssertions.assertValueEquals(teeSum[0], sum);
    }

    @org.junit.jupiter.api.Test
    public void testForEach() {
        int[] sum = new int[1];
        IntStream.range(1, 10).filter(i -> i % 2 == 0).forEach(i -> { sum[0] = sum[0] + i; });
        ValueAssertions.assertValueEquals(sum[0], 20);
    }

    @org.junit.jupiter.api.Test
    public void testParForEach() {
        AtomicInteger ai = new AtomicInteger(0);
        IntStream.range(1, 10).parallel().filter(i -> i % 2 == 0).forEach(ai::addAndGet);
        ValueAssertions.assertValueEquals(ai.get(), 20);
    }

    @org.junit.jupiter.api.Test
    public void testBox() {
        List<Integer> l = IntStream.range(1, 10).parallel().boxed().collect(Collectors.toList());
        int sum = l.stream().reduce(0, (a, b) -> a + b);
        ValueAssertions.assertValueEquals(sum, 45);
    }

    @org.junit.jupiter.api.Test
    public void testUnBox() {
        long sum = Arrays.asList(1, 2, 3, 4, 5).stream().mapToInt(i -> (int) i).sum();
        ValueAssertions.assertValueEquals(sum, 15);
    }

    @org.junit.jupiter.api.Test
    public void testFlags() {
        Assertions.assertTrue(IntStream.range(1, 10).boxed().spliterator()
                      .hasCharacteristics(Spliterator.SORTED | Spliterator.DISTINCT));
        Assertions.assertFalse(IntStream.of(1, 10).boxed().spliterator()
                      .hasCharacteristics(Spliterator.SORTED));
        Assertions.assertFalse(IntStream.of(1, 10).boxed().spliterator()
                      .hasCharacteristics(Spliterator.DISTINCT));

        Assertions.assertTrue(IntStream.range(1, 10).asLongStream().spliterator()
                      .hasCharacteristics(Spliterator.SORTED | Spliterator.DISTINCT));
        Assertions.assertFalse(IntStream.of(1, 10).asLongStream().spliterator()
                      .hasCharacteristics(Spliterator.SORTED));
        Assertions.assertFalse(IntStream.of(1, 10).asLongStream().spliterator()
                      .hasCharacteristics(Spliterator.DISTINCT));

        Assertions.assertTrue(IntStream.range(1, 10).asDoubleStream().spliterator()
                      .hasCharacteristics(Spliterator.SORTED | Spliterator.DISTINCT));
        Assertions.assertFalse(IntStream.of(1, 10).asDoubleStream().spliterator()
                      .hasCharacteristics(Spliterator.SORTED));
        Assertions.assertFalse(IntStream.of(1, 10).asDoubleStream().spliterator()
                      .hasCharacteristics(Spliterator.DISTINCT));
    }

    @org.junit.jupiter.api.Test
    public void testToArray() {
        {
            int[] array =  IntStream.range(1, 10).map(i -> i * 2).toArray();
            ValueAssertions.assertValueEquals(array, new int[]{2, 4, 6, 8, 10, 12, 14, 16, 18});
        }

        {
            int[] array =  IntStream.range(1, 10).parallel().map(i -> i * 2).toArray();
            ValueAssertions.assertValueEquals(array, new int[]{2, 4, 6, 8, 10, 12, 14, 16, 18});
        }
    }

    @org.junit.jupiter.api.Test
    public void testSort() {
        Random r = new Random();

        int[] content = IntStream.generate(() -> r.nextInt(100)).limit(10).toArray();
        int[] sortedContent = content.clone();
        Arrays.sort(sortedContent);

        {
            int[] array =  Arrays.stream(content).sorted().toArray();
            ValueAssertions.assertValueEquals(array, sortedContent);
        }

        {
            int[] array =  Arrays.stream(content).parallel().sorted().toArray();
            ValueAssertions.assertValueEquals(array, sortedContent);
        }
    }

    @org.junit.jupiter.api.Test
    public void testSortDistinct() {
        {
            int[] range = IntStream.range(0, 10).toArray();

            ValueAssertions.assertValueEquals(IntStream.range(0, 10).sorted().distinct().toArray(), range);
            ValueAssertions.assertValueEquals(IntStream.range(0, 10).parallel().sorted().distinct().toArray(), range);

            int[] data = {5, 3, 1, 1, 5, 3, 9, 2, 9, 1, 0, 8};
            int[] expected = {0, 1, 2, 3, 5, 8, 9};
            ValueAssertions.assertValueEquals(IntStream.of(data).sorted().distinct().toArray(), expected);
            ValueAssertions.assertValueEquals(IntStream.of(data).parallel().sorted().distinct().toArray(), expected);
        }

        {
            int[] input = new Random().ints(100, -10, 10).map(x -> x+Integer.MAX_VALUE).toArray();
            TreeSet<Long> longs = new TreeSet<>();
            for(int i : input) longs.add((long)i);
            long[] expectedLongs = longs.stream().mapToLong(Long::longValue).toArray();
            ValueAssertions.assertValueEquals(IntStream.of(input).sorted().asLongStream().sorted().distinct().toArray(),
                         expectedLongs);

            TreeSet<Double> doubles = new TreeSet<>();
            for(int i : input) doubles.add((double)i);
            double[] expectedDoubles = doubles.stream().mapToDouble(Double::doubleValue).toArray();
            ValueAssertions.assertValueEquals(IntStream.of(input).sorted().distinct().asDoubleStream()
                         .sorted().distinct().toArray(), expectedDoubles);
        }
    }

    @org.junit.jupiter.api.Test
    public void testSortSort() {
        Random r = new Random();

        int[] content = IntStream.generate(() -> r.nextInt(100)).limit(10).toArray();
        int[] sortedContent = content.clone();
        Arrays.sort(sortedContent);

        {
            int[] array =  Arrays.stream(content).sorted().sorted().toArray();
            ValueAssertions.assertValueEquals(array, sortedContent);
        }

        {
            int[] array =  Arrays.stream(content).parallel().sorted().sorted().toArray();
            ValueAssertions.assertValueEquals(array, sortedContent);
        }
    }

    @org.junit.jupiter.api.Test
    public void testSequential() {

        int[] expected = IntStream.range(1, 1000).toArray();

        class AssertingConsumer implements IntConsumer {
            private final int[] array;
            int offset;

            AssertingConsumer(int[] array) {
                this.array = array;
            }

            @Override
            public void accept(int value) {
                ValueAssertions.assertValueEquals(array[offset++], value);
            }

            public int getCount() { return offset; }
        }

        {
            AssertingConsumer consumer = new AssertingConsumer(expected);
            IntStream.range(1, 1000).sequential().forEach(consumer);
            ValueAssertions.assertValueEquals(expected.length, consumer.getCount());
        }

        {
            AssertingConsumer consumer = new AssertingConsumer(expected);
            IntStream.range(1, 1000).parallel().sequential().forEach(consumer);
            ValueAssertions.assertValueEquals(expected.length, consumer.getCount());
        }
    }

    @org.junit.jupiter.api.Test
    public void testLimit() {
        int[] expected = IntStream.range(1, 10).toArray();

        {
            int[] actual = IntStream.iterate(1, i -> i + 1).limit(9).toArray();
            Assertions.assertTrue(Arrays.equals(expected, actual));
        }

        {
            int[] actual = IntStream.range(1, 100).parallel().limit(9).toArray();
            Assertions.assertTrue(Arrays.equals(expected, actual));
        }
    }

}
