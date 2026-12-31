// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.foreign.*;
import java.lang.invoke.*;
import java.nio.ByteOrder;
import org.junit.jupiter.api.Test;
import static java.lang.foreign.ValueLayout.*;
import static org.junit.jupiter.api.Assertions.*;

class SegmentAccessTest {
    @Test void packedFieldsKeepTheirOffsetsAndByteOrderAfterDroppingNames() {
        var bytes = new byte[9];
        var segment = MemorySegment.ofArray(bytes);
        var flag = JAVA_BOOLEAN.withName("present").withByteAlignment(1).withOrder(ByteOrder.BIG_ENDIAN);
        var symbol = JAVA_CHAR.withName("code").withByteAlignment(1).withOrder(ByteOrder.LITTLE_ENDIAN);
        var count = JAVA_SHORT_UNALIGNED.withName("count").withOrder(ByteOrder.BIG_ENDIAN);
        segment.setAtIndex(flag, 0, true);
        segment.set(symbol, 1, '\u1234');
        segment.set(count, 4, (short) 0x789a);
        assertArrayEquals(new byte[]{1, 0x34, 0x12, 0, 0x78, (byte) 0x9a, 0, 0, 0}, bytes);
        assertTrue(segment.get(flag.withoutName(), 0));
        assertEquals('\u1234', segment.get(symbol.withoutName(), 1));
        assertEquals((short) 0x789a, segment.getAtIndex(count.withoutName(), 2));
        segment.setAtIndex(flag, 0, false);
        assertEquals(0, bytes[0]);
        assertThrows(IndexOutOfBoundsException.class, () -> segment.set(count, 8, (short) 7));
    }

    @Test void packedFloatingPointWritesHaveTheExpectedBitPatterns() {
        var data = MemorySegment.ofArray(new byte[13]);
        var ratio = JAVA_FLOAT.withName("ratio").withByteAlignment(1);
        var offset = JAVA_DOUBLE.withName("offset").withByteAlignment(1);
        data.set(JAVA_BYTE.withName("tag").withoutName(), 0, (byte) 0x7f);
        data.set(ratio.withoutName(), 1, 1.5f);
        data.set(offset.withoutName(), 5, -0.0);
        assertEquals(0x7f, data.get(JAVA_BYTE, 0));
        assertEquals(Float.floatToRawIntBits(1.5f), data.get(JAVA_INT_UNALIGNED, 1));
        assertEquals(Long.MIN_VALUE, data.get(JAVA_LONG_UNALIGNED.withName("bits").withoutName(), 5));
        assertThrows(IllegalArgumentException.class, () -> JAVA_DOUBLE.withByteAlignment(3));
    }

    private static int combine(int left, int right) { return left * 10 + right; }

    @Test void upcallPreservesArgumentOrderAndExpiresWithTheArena() throws Throwable {
        var target = MethodHandles.lookup().findStatic(SegmentAccessTest.class, "combine",
                MethodType.methodType(int.class, int.class, int.class));
        var linker = Linker.nativeLinker();
        var descriptor = FunctionDescriptor.of(JAVA_INT, JAVA_INT, JAVA_INT);
        MemorySegment stub;
        try (var arena = Arena.ofConfined()) {
            stub = linker.upcallStub(target, descriptor, arena);
            var invoke = linker.downcallHandle(stub, descriptor);
            assertEquals(73, (int) invoke.invokeExact(7, 3));
            assertEquals(-12, (int) invoke.invokeExact(-1, -2));
            assertThrows(IllegalArgumentException.class, () -> linker.upcallStub(target,
                    FunctionDescriptor.ofVoid(JAVA_INT), arena));
        }
        assertFalse(stub.scope().isAlive());
    }
}
