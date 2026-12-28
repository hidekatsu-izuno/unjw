/*
 * Copyright (c) 2019, 2025, Oracle and/or its affiliates. All rights reserved.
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

/*
 * @test
 * @requires vm.bits == 64
 * @modules java.base/sun.nio.ch
 * @run testng/othervm -Xmx4G -XX:MaxDirectMemorySize=1M --enable-native-access=ALL-UNNAMED TestSegments
 */

import org.junit.jupiter.api.Assertions;
import openjdk.ValueAssertions;
import java.lang.foreign.*;




import java.lang.invoke.VarHandle;
import java.nio.ByteBuffer;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicReference;
import java.util.function.IntFunction;
import java.util.function.Supplier;

import static java.lang.foreign.ValueLayout.JAVA_BYTE;
import static java.lang.foreign.ValueLayout.JAVA_INT;

@org.junit.jupiter.api.TestInstance(org.junit.jupiter.api.TestInstance.Lifecycle.PER_CLASS)
public class TestSegments {

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("sizesAndAlignments")
    public void testBadAllocateAlign(long size, long align) {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            Arena.ofAuto().allocate(size, align);
        });
    }

    @org.junit.jupiter.api.Test
    public void testZeroLengthNativeSegment() {
        try (Arena arena = Arena.ofConfined()) {
            var segment = arena.allocate(0, 1);
            ValueAssertions.assertValueEquals(segment.byteSize(), 0);
            if (segment.address() == 0) {
                Assertions.fail("Segment address is zero");
            }
            if (segment.address() == arena.allocate(0, 1).address()) {
                Assertions.fail("Segment address was not distinct");
            }
            MemoryLayout seq = MemoryLayout.sequenceLayout(0, JAVA_INT);
            segment = arena.allocate(seq);
            ValueAssertions.assertValueEquals(segment.byteSize(), 0);
            ValueAssertions.assertValueEquals(segment.address() % seq.byteAlignment(), 0);
            segment = arena.allocate(0, 4);
            ValueAssertions.assertValueEquals(segment.byteSize(), 0);
            ValueAssertions.assertValueEquals(segment.address() % 4, 0);
            MemorySegment rawAddress = MemorySegment.ofAddress(segment.address());
            ValueAssertions.assertValueEquals(rawAddress.byteSize(), 0);
            ValueAssertions.assertValueEquals(rawAddress.address() % 4, 0);
        }
    }

    @org.junit.jupiter.api.Test
    public void testZeroLengthNativeSegmentHyperAligned() {
        long byteAlignment = 1024;
        try (Arena arena = Arena.ofConfined()) {
            var segment = arena.allocate(0, byteAlignment);
            ValueAssertions.assertValueEquals(segment.byteSize(), 0);
            if (segment.address() == 0) {
                Assertions.fail("Segment address is zero");
            }
            Assertions.assertTrue(segment.maxByteAlignment() >= byteAlignment);
        }
    }


    @org.junit.jupiter.api.Test
    public void testAllocateTooBig() {
        Throwable thrown = Assertions.assertThrows(Throwable.class, () -> {
            Arena.ofAuto().allocate(Long.MAX_VALUE, 1);
        });
        Assertions.assertTrue(OutOfMemoryError.class.isInstance(thrown) || IllegalArgumentException.class.isInstance(thrown));
    }

    @org.junit.jupiter.api.Test
    public void testNativeAllocationTooBig() {
        Assertions.assertThrows(OutOfMemoryError.class, () -> {
            Arena scope = Arena.ofAuto();
            MemorySegment segment = scope.allocate(1024L * 1024 * 8 * 2, 1); // 2M
        });
    }

    @org.junit.jupiter.api.Test
    public void testNativeSegmentIsZeroed() {
        VarHandle byteHandle = ValueLayout.JAVA_BYTE.varHandle();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segment = arena.allocate(1000, 1);
            for (long i = 0 ; i < segment.byteSize() ; i++) {
                ValueAssertions.assertValueEquals(0, (byte)byteHandle.get(segment, i));
            }
        }
    }

    @org.junit.jupiter.api.Test
    public void testSlices() {
        VarHandle byteHandle = ValueLayout.JAVA_BYTE.varHandle();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segment = arena.allocate(10, 1);
            //init
            for (byte i = 0 ; i < segment.byteSize() ; i++) {
                byteHandle.set(segment, (long)i, i);
            }
            for (int offset = 0 ; offset < 10 ; offset++) {
                MemorySegment slice = segment.asSlice(offset);
                for (long i = offset ; i < 10 ; i++) {
                    ValueAssertions.assertValueEquals(
                            byteHandle.get(segment, i),
                            byteHandle.get(slice, i - offset)
                    );
                }
            }
        }
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("segmentFactories")
    public void testDerivedScopes(Supplier<MemorySegment> segmentSupplier) {
        MemorySegment segment = segmentSupplier.get();
        ValueAssertions.assertValueEquals(segment.scope(), segment.scope());
        // one level
        ValueAssertions.assertValueEquals(segment.asSlice(0).scope(), segment.scope());
        ValueAssertions.assertValueEquals(segment.asReadOnly().scope(), segment.scope());
        // two levels
        ValueAssertions.assertValueEquals(segment.asSlice(0).asReadOnly().scope(), segment.scope());
        ValueAssertions.assertValueEquals(segment.asReadOnly().asSlice(0).scope(), segment.scope());
        // check fresh every time
        MemorySegment another = segmentSupplier.get();
        ValueAssertions.assertValueNotEquals(segment.scope(), another.scope());
    }

    @org.junit.jupiter.api.Test
    public void testEqualsOffHeap() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segment = arena.allocate(100, 1);
            ValueAssertions.assertValueEquals(segment, segment.asReadOnly());
            ValueAssertions.assertValueEquals(segment, segment.asSlice(0, 100));
            ValueAssertions.assertValueNotEquals(segment, segment.asSlice(10, 90));
            ValueAssertions.assertValueEquals(segment, segment.asSlice(0, 90));
            ValueAssertions.assertValueEquals(segment, MemorySegment.ofAddress(segment.address()));
            MemorySegment segment2 = arena.allocate(100, 1);
            ValueAssertions.assertValueNotEquals(segment, segment2);
        }
    }

    @org.junit.jupiter.api.Test
    public void testEqualsOnHeap() {
        MemorySegment segment = MemorySegment.ofArray(new byte[100]);
        ValueAssertions.assertValueEquals(segment, segment.asReadOnly());
        ValueAssertions.assertValueEquals(segment, segment.asSlice(0, 100));
        ValueAssertions.assertValueNotEquals(segment, segment.asSlice(10, 90));
        ValueAssertions.assertValueEquals(segment, segment.asSlice(0, 90));
        MemorySegment segment2 = MemorySegment.ofArray(new byte[100]);
        ValueAssertions.assertValueNotEquals(segment, segment2);
    }

    @org.junit.jupiter.api.Test
    public void testHashCodeOffHeap() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segment = arena.allocate(100, 1);
            ValueAssertions.assertValueEquals(segment.hashCode(), segment.asReadOnly().hashCode());
            ValueAssertions.assertValueEquals(segment.hashCode(), segment.asSlice(0, 100).hashCode());
            ValueAssertions.assertValueEquals(segment.hashCode(), segment.asSlice(0, 90).hashCode());
            ValueAssertions.assertValueEquals(segment.hashCode(), MemorySegment.ofAddress(segment.address()).hashCode());
        }
    }

    @org.junit.jupiter.api.Test
    public void testHashCodeOnHeap() {
        MemorySegment segment = MemorySegment.ofArray(new byte[100]);
        ValueAssertions.assertValueEquals(segment.hashCode(), segment.asReadOnly().hashCode());
        ValueAssertions.assertValueEquals(segment.hashCode(), segment.asSlice(0, 100).hashCode());
        ValueAssertions.assertValueEquals(segment.hashCode(), segment.asSlice(0, 90).hashCode());
    }

    @org.junit.jupiter.api.Test
    public void testSmallSegmentMax() {
        Assertions.assertThrows(IndexOutOfBoundsException.class, () -> {
            long offset = (long)Integer.MAX_VALUE + (long)Integer.MAX_VALUE + 2L + 6L; // overflows to 6 when cast to int
            Arena scope = Arena.ofAuto();
            MemorySegment memorySegment = scope.allocate(10, 1);
            memorySegment.get(JAVA_INT, offset);
        });
    }

    @org.junit.jupiter.api.Test
    public void testSmallSegmentMin() {
        Assertions.assertThrows(IndexOutOfBoundsException.class, () -> {
            long offset = ((long)Integer.MIN_VALUE * 2L) + 6L; // underflows to 6 when cast to int
            Arena scope = Arena.ofAuto();
            MemorySegment memorySegment = scope.allocate(10L, 1);
            memorySegment.get(JAVA_INT, offset);
        });
    }

    @org.junit.jupiter.api.Test
    public void testSegmentOOBMessage() {
        try {
            var segment = Arena.global().allocate(10, 1);
            segment.getAtIndex(ValueLayout.JAVA_INT, 2);
        } catch (IndexOutOfBoundsException ex) {
            Assertions.assertTrue(ex.getMessage().contains("Out of bound access"));
            Assertions.assertTrue(ex.getMessage().contains("offset = 8"));
            Assertions.assertTrue(ex.getMessage().contains("length = 4"));
        }
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("segmentFactories")
    public void testAccessModesOfFactories(Supplier<MemorySegment> segmentSupplier) {
        MemorySegment segment = segmentSupplier.get();
        Assertions.assertFalse(segment.isReadOnly());
    }

    
    public Object[][] scopes() {
        return new Object[][] {
                { Arena.ofAuto(), false },
                { Arena.global(), false },
                { Arena.ofConfined(), true },
                { Arena.ofShared(), false }
        };
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("scopes")
    public void testIsAccessibleBy(Arena arena, boolean isConfined) {
        MemorySegment segment = MemorySegment.NULL.reinterpret(arena, null);
        Assertions.assertTrue(segment.isAccessibleBy(Thread.currentThread()));
        Assertions.assertTrue(segment.isAccessibleBy(new Thread()) != isConfined);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("segmentFactories")
    public void testToString(Supplier<MemorySegment> segmentSupplier) {
        var segment = segmentSupplier.get();
        String s = segment.toString();
        Assertions.assertTrue(s.startsWith("MemorySegment{"));
        Assertions.assertTrue(s.contains("address: 0x"));
        Assertions.assertTrue(s.contains("byteSize: "));
        if (segment.heapBase().isPresent()) {
            Assertions.assertTrue(s.contains("heapBase: ["));
            Assertions.assertFalse(s.contains("native"));
        } else {
            Assertions.assertFalse(s.contains("heapBase: "));
            Assertions.assertTrue(s.contains("native"));
        }
        Assertions.assertFalse(s.contains("Optional"));
    }

    
    public Object[][] segmentFactories() {
        List<Supplier<MemorySegment>> l = List.of(
                () -> MemorySegment.ofArray(new byte[] { 0x00, 0x01, 0x02, 0x03 }),
                () -> MemorySegment.ofArray(new char[] {'a', 'b', 'c', 'd' }),
                () -> MemorySegment.ofArray(new double[] { 1d, 2d, 3d, 4d} ),
                () -> MemorySegment.ofArray(new float[] { 1.0f, 2.0f, 3.0f, 4.0f }),
                () -> MemorySegment.ofArray(new int[] { 1, 2, 3, 4 }),
                () -> MemorySegment.ofArray(new long[] { 1L, 2L, 3L, 4L } ),
                () -> MemorySegment.ofArray(new short[] { 1, 2, 3, 4 } ),
                () -> Arena.ofAuto().allocate(4L, 1),
                () -> Arena.ofAuto().allocate(4L, 8),
                () -> Arena.ofAuto().allocate(JAVA_INT),
                () -> Arena.ofAuto().allocate(4L, 1),
                () -> Arena.ofAuto().allocate(4L, 8),
                () -> Arena.ofAuto().allocate(JAVA_INT)

        );
        return l.stream().map(s -> new Object[] { s }).toArray(Object[][]::new);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("segmentFactories")
    public void testFill(Supplier<MemorySegment> segmentSupplier) {
        VarHandle byteHandle = ValueLayout.JAVA_BYTE.varHandle();

        for (byte value : new byte[] {(byte) 0xFF, (byte) 0x00, (byte) 0x45}) {
            MemorySegment segment = segmentSupplier.get();
            segment.fill(value);
            for (long l = 0; l < segment.byteSize(); l++) {
                ValueAssertions.assertValueEquals((byte) byteHandle.get(segment, l), value);
            }

            // fill a slice
            var sliceSegment = segment.asSlice(1, segment.byteSize() - 2).fill((byte) ~value);
            for (long l = 0; l < sliceSegment.byteSize(); l++) {
                ValueAssertions.assertValueEquals((byte) byteHandle.get(sliceSegment, l), ~value);
            }
            // assert enclosing slice
            ValueAssertions.assertValueEquals((byte) byteHandle.get(segment, 0L), value);
            for (long l = 1; l < segment.byteSize() - 2; l++) {
                ValueAssertions.assertValueEquals((byte) byteHandle.get(segment, l), (byte) ~value);
            }
            ValueAssertions.assertValueEquals((byte) byteHandle.get(segment, segment.byteSize() - 1L), value);
        }
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("segmentFactories")
    public void testHeapBase(Supplier<MemorySegment> segmentSupplier) {
        MemorySegment segment = segmentSupplier.get();
        ValueAssertions.assertValueEquals(segment.isNative(), !segment.heapBase().isPresent());
        segment = segment.asReadOnly();
        Assertions.assertTrue(segment.heapBase().isEmpty());
    }

    @org.junit.jupiter.api.Test
    public void testScopeConfinedArena() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment segment = arena.allocate(100);
            ValueAssertions.assertValueEquals(segment.scope(), arena.scope());
        }
    }

    @org.junit.jupiter.api.Test
    public void testScopeSharedArena() {
        try (Arena arena = Arena.ofShared()) {
            MemorySegment segment = arena.allocate(100);
            ValueAssertions.assertValueEquals(segment.scope(), arena.scope());
        }
    }

    @org.junit.jupiter.api.Test
    public void testScopeAutoArena() {
        Arena arena = Arena.ofAuto();
        MemorySegment segment = arena.allocate(100);
        ValueAssertions.assertValueEquals(segment.scope(), arena.scope());
    }

    @org.junit.jupiter.api.Test
    public void testScopeGlobalArena() {
        Arena arena = Arena.global();
        MemorySegment segment = arena.allocate(100);
        ValueAssertions.assertValueEquals(segment.scope(), arena.scope());
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("segmentFactories")
    public void testFillIllegalAccessMode(Supplier<MemorySegment> segmentSupplier) {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            MemorySegment segment = segmentSupplier.get();
            segment.asReadOnly().fill((byte) 0xFF);
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("segmentFactories")
    public void testFromStringIllegalAccessMode(Supplier<MemorySegment> segmentSupplier) {
        Assertions.assertThrows(IllegalArgumentException.class, () -> {
            MemorySegment segment = segmentSupplier.get();
            segment.asReadOnly().setString(0, "a");
        });
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("segmentFactories")
    public void testFillThread(Supplier<MemorySegment> segmentSupplier) throws Exception {
        MemorySegment segment = segmentSupplier.get();
        AtomicReference<RuntimeException> exception = new AtomicReference<>();
        Runnable action = () -> {
            try {
                segment.fill((byte) 0xBA);
            } catch (RuntimeException e) {
                exception.set(e);
            }
        };
        Thread thread = new Thread(action);
        thread.start();
        thread.join();

        if (!segment.isAccessibleBy(Thread.currentThread())) {
            RuntimeException e = exception.get();
            throw e;
        } else {
            Assertions.assertNull(exception.get());
        }
    }

    @org.junit.jupiter.api.Test
    public void testFillEmpty() {
        MemorySegment.ofArray(new byte[] { }).fill((byte) 0xFF);
        MemorySegment.ofArray(new byte[2]).asSlice(0, 0).fill((byte) 0xFF);
        MemorySegment.ofBuffer(ByteBuffer.allocateDirect(0)).fill((byte) 0xFF);
    }

    @org.junit.jupiter.params.ParameterizedTest
    @org.junit.jupiter.params.provider.MethodSource("heapFactories")
    public void testVirtualizedBaseAddress(IntFunction<MemorySegment> heapSegmentFactory, int factor) {
        MemorySegment segment = heapSegmentFactory.apply(10);
        ValueAssertions.assertValueEquals(segment.address(), 0); // base address should be zero (no leaking of impl details)
        MemorySegment end = segment.asSlice(segment.byteSize(), 0);
        ValueAssertions.assertValueEquals(end.address(), segment.byteSize()); // end address should be equal to segment byte size
    }

    @org.junit.jupiter.api.Test
    void testReinterpret() {
        AtomicInteger counter = new AtomicInteger();
        try (Arena arena = Arena.ofConfined()){
            // check size
            ValueAssertions.assertValueEquals(MemorySegment.ofAddress(42).reinterpret(100).byteSize(), 100);
            ValueAssertions.assertValueEquals(MemorySegment.ofAddress(42).reinterpret(100, Arena.ofAuto(), null).byteSize(), 100);
            // check scope and cleanup
            ValueAssertions.assertValueEquals(MemorySegment.ofAddress(42).reinterpret(100, arena, s -> counter.incrementAndGet()).scope(), arena.scope());
            ValueAssertions.assertValueEquals(MemorySegment.ofAddress(42).reinterpret(arena, _ -> counter.incrementAndGet()).scope(), arena.scope());
            // check read-only state
            Assertions.assertFalse(MemorySegment.ofAddress(42).reinterpret(100).isReadOnly());
            Assertions.assertTrue(MemorySegment.ofAddress(42).asReadOnly().reinterpret(100).isReadOnly());
            Assertions.assertTrue(MemorySegment.ofAddress(42).asReadOnly().reinterpret(100, Arena.ofAuto(), null).isReadOnly());
            Assertions.assertTrue(MemorySegment.ofAddress(42).asReadOnly().reinterpret(arena, _ -> counter.incrementAndGet()).isReadOnly());
        }
        ValueAssertions.assertValueEquals(counter.get(), 3);
    }

    @org.junit.jupiter.api.Test
    void testReinterpretArenaClose() {
        MemorySegment segment;
        try (Arena arena = Arena.ofConfined()){
            try (Arena otherArena = Arena.ofConfined()) {
                segment = arena.allocate(100);
                segment = segment.reinterpret(otherArena, null);
            }
            final MemorySegment sOther = segment;
            Assertions.assertThrows(IllegalStateException.class, () -> sOther.get(JAVA_BYTE, 0));
            segment = segment.reinterpret(arena, null);
            final MemorySegment sOriginal = segment;
            sOriginal.get(JAVA_BYTE, 0);
        }
        final MemorySegment closed = segment;
        Assertions.assertThrows(IllegalStateException.class, () -> closed.get(JAVA_BYTE, 0));
    }

    @org.junit.jupiter.api.Test
    void testThrowInCleanup() {
        AtomicInteger counter = new AtomicInteger();
        RuntimeException thrown = null;
        Set<String> expected = new HashSet<>();
        try (Arena arena = Arena.ofConfined()) {
            for (int i = 0 ; i < 10 ; i++) {
                String msg = "exception#" + i;
                expected.add(msg);
                MemorySegment.ofAddress(42).reinterpret(arena, seg -> {
                    throw new IllegalArgumentException(msg);
                });
            }
            for (int i = 10 ; i < 20 ; i++) {
                String msg = "exception#" + i;
                expected.add(msg);
                MemorySegment.ofAddress(42).reinterpret(100, arena, seg -> {
                    throw new IllegalArgumentException(msg);
                });
            }
            MemorySegment.ofAddress(42).reinterpret(arena, seg -> counter.incrementAndGet());
        } catch (RuntimeException ex) {
            thrown = ex;
        }
        Assertions.assertNotNull(thrown);
        ValueAssertions.assertValueEquals(counter.get(), 1);
        ValueAssertions.assertValueEquals(thrown.getSuppressed().length, 19);
        Throwable[] errors = new IllegalArgumentException[20];
        Assertions.assertTrue(thrown instanceof IllegalArgumentException);
        errors[0] = thrown;
        for (int i = 0 ; i < 19 ; i++) {
            Assertions.assertTrue(thrown.getSuppressed()[i] instanceof IllegalArgumentException);
            errors[i + 1] = thrown.getSuppressed()[i];
        }
        for (Throwable t : errors) {
            Assertions.assertTrue(expected.remove(t.getMessage()));
        }
        Assertions.assertTrue(expected.isEmpty());
    }

    @org.junit.jupiter.api.Test
    void testThrowInCleanupSame() {
        AtomicInteger counter = new AtomicInteger();
        Throwable thrown = null;
        IllegalArgumentException iae = new IllegalArgumentException();
        try (Arena arena = Arena.ofConfined()) {
            for (int i = 0 ; i < 10 ; i++) {
                MemorySegment.ofAddress(42).reinterpret(arena, seg -> {
                    throw iae;
                });
            }
            for (int i = 10 ; i < 20 ; i++) {
                MemorySegment.ofAddress(42).reinterpret(100, arena, seg -> {
                    throw iae;
                });
            }
            MemorySegment.ofAddress(42).reinterpret(arena, seg -> counter.incrementAndGet());
        } catch (RuntimeException ex) {
            thrown = ex;
        }
        ValueAssertions.assertValueEquals(thrown, iae);
        ValueAssertions.assertValueEquals(counter.get(), 1);
        ValueAssertions.assertValueEquals(thrown.getSuppressed().length, 0);
    }

    
    public Object[][] sizesAndAlignments() {
        return new Object[][] {
                { -1, 8 },
                { 1, 15 },
                { 1, -15 }
        };
    }

    
    public Object[][] heapFactories() {
        return new Object[][] {
                { (IntFunction<MemorySegment>) size -> MemorySegment.ofArray(new byte[size]), 1 },
                { (IntFunction<MemorySegment>) size -> MemorySegment.ofArray(new char[size]), 2 },
                { (IntFunction<MemorySegment>) size -> MemorySegment.ofArray(new short[size]), 2 },
                { (IntFunction<MemorySegment>) size -> MemorySegment.ofArray(new int[size]), 4 },
                { (IntFunction<MemorySegment>) size -> MemorySegment.ofArray(new float[size]), 4 },
                { (IntFunction<MemorySegment>) size -> MemorySegment.ofArray(new long[size]), 8 },
                { (IntFunction<MemorySegment>) size -> MemorySegment.ofArray(new double[size]), 8 }
        };
    }
}
