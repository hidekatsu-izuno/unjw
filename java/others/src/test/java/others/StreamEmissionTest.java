// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import java.util.stream.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class StreamEmissionTest {
    @Test void nullableInputAndGreedyGathererRespectTheDownstreamLimit() {
        Stream.Builder<String> builder = Stream.builder();
        for (String item : new String[]{"a", null, "b", "c"}) Stream.ofNullable(item).forEach(builder::accept);
        builder.accept("d");
        var visited = new ArrayList<String>();
        Gatherer.Integrator<Void, String, String> prefix = Gatherer.Integrator.ofGreedy((state, value, sink) -> {
            visited.add(value);
            return sink.push("item-" + value);
        });
        var gatherer = Gatherer.of(prefix);
        InvocationEvidence.observed(Gatherer.Integrator.Greedy.class, gatherer.integrator());
        var result = builder.build().gather(gatherer).limit(2).toList();
        assertEquals(List.of("item-a", "item-b"), result);
        assertEquals(List.of("a", "b"), visited);
        assertThrows(IllegalStateException.class, () -> builder.accept("after build"));
    }

    @Test void primitiveExpansionPreservesOrderAndDoesNotBoxThroughObjectStreams() {
        IntStream.IntMapMultiConsumer ints = (value, out) -> {
            for (int i = 0; i < value; i++) out.accept(i);
        };
        var i = IntStream.builder();
        i.accept(2);
        i.accept(0);
        i.accept(3);
        assertArrayEquals(new int[]{0, 1, 0, 1, 2}, i.build().mapMulti((n, out) -> ints.accept(n, out)).toArray());
        assertThrows(IllegalStateException.class, () -> i.accept(1));

        LongStream.LongMapMultiConsumer longs = (value, out) -> {
            out.accept(value);
            out.accept(-value);
        };
        var l = LongStream.builder();
        l.accept(1L << 40);
        assertArrayEquals(new long[]{1L << 40, -(1L << 40)},
                l.build().mapMulti((n, out) -> longs.accept(n, out)).toArray());
        assertThrows(IllegalStateException.class, () -> l.accept(1));

        DoubleStream.DoubleMapMultiConsumer doubles = (value, out) -> {
            if (Double.isFinite(value)) out.accept(value / 2);
        };
        var d = DoubleStream.builder();
        d.accept(-0.0);
        d.accept(Double.NaN);
        d.accept(5.0);
        assertArrayEquals(new double[]{-0.0, 2.5}, d.build().mapMulti((n, out) -> doubles.accept(n, out)).toArray());
        assertThrows(IllegalStateException.class, () -> d.accept(1));
    }
}
