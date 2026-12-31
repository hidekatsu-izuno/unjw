// SPDX-License-Identifier: Apache-2.0
package others;

import java.nio.*;
import java.nio.channels.FileChannel;
import java.nio.file.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;
import static org.junit.jupiter.api.Assertions.*;

class BufferViewTest {
    @Test void duplicateKeepsMarkButSliceStartsWithIndependentCursor() {
        byte[] data = {10, 11, 12, 13, 14, 15};
        Buffer source = ByteBuffer.wrap(data);
        source.limit(5).position(2).mark().position(3);
        Buffer duplicate = source.duplicate();
        Buffer tail = source.slice();
        Buffer window = source.slice(1, 3);
        assertEquals(2, duplicate.reset().position());
        assertEquals(3, source.position());
        assertEquals(0, tail.position());
        assertEquals(2, tail.remaining());
        assertTrue(tail.hasArray());
        assertFalse(tail.isDirect());
        assertEquals(3, tail.arrayOffset());
        assertEquals(1, window.arrayOffset());
        ((ByteBuffer) window).put(2, (byte) 42);
        assertEquals(42, ((ByteBuffer) tail).get(0));
        assertThrows(InvalidMarkException.class, tail::reset);
        source.rewind();
        assertEquals(5, source.limit());
        assertThrows(InvalidMarkException.class, source::reset);
        source.clear();
        assertEquals(6, source.limit());
        assertEquals(5, duplicate.limit());
    }

    @ParameterizedTest @ValueSource(booleans = {false, true})
    void relativeAndAbsoluteNumbersShareTheSameBackingBytes(boolean direct) {
        ByteBuffer bytes = (direct ? ByteBuffer.allocateDirect(30) : ByteBuffer.allocate(30))
                .order(ByteOrder.LITTLE_ENDIAN);
        bytes.putChar('日').putLong(0x1122334455667788L).putDouble(-1.25);
        bytes.putFloat(18, 0.5f);
        bytes.putDouble(22, Math.PI);
        assertEquals(18, bytes.position());
        assertEquals(0x88, Byte.toUnsignedInt(bytes.get(2)));
        bytes.rewind();
        assertEquals('日', bytes.getChar());
        assertEquals(0x1122334455667788L, bytes.getLong());
        assertEquals(-1.25, bytes.getDouble());
        assertEquals(0.5f, bytes.getFloat());
        assertEquals(Math.PI, bytes.getDouble());
        assertThrows(BufferUnderflowException.class, bytes::getChar);
        assertEquals(30, bytes.position());
    }

    @ParameterizedTest @ValueSource(booleans = {false, true})
    void typedViewsRetainByteOrderAndCompactOnlyUnreadValues(boolean direct) {
        ByteBuffer bytes = (direct ? ByteBuffer.allocateDirect(32) : ByteBuffer.allocate(32))
                .order(ByteOrder.LITTLE_ENDIAN);
        DoubleBuffer values = bytes.asDoubleBuffer();
        assertEquals(direct, values.isDirect());
        assertEquals(ByteOrder.LITTLE_ENDIAN, values.order());
        values.put(1.5).put(2.5).put(3.5).flip();
        assertEquals(1.5, values.get());
        var slice = values.slice();
        assertEquals(2.5, slice.get());
        assertEquals(1, values.position());
        values.compact();
        assertEquals(2, values.position());
        assertEquals(2.5, bytes.getDouble(0));
        assertEquals(3.5, bytes.getDouble(8));
        assertEquals(0, bytes.position());
        FloatBuffer floats = bytes.asFloatBuffer();
        assertEquals(direct, floats.isDirect());
        assertEquals(ByteOrder.LITTLE_ENDIAN, floats.order());
        floats.put(0.125f).flip();
        assertEquals(0.125f, floats.get());
        bytes.asLongBuffer().put(42L);
        assertEquals(42L, bytes.getLong());
    }

    @Test void characterRangeIsRelativeToCurrentPosition() {
        var source = CharBuffer.wrap("0123456");
        source.position(2).limit(6);
        char[] target = "....".toCharArray();
        source.getChars(1, 3, target, 1);
        assertArrayEquals(".34.".toCharArray(), target);
        assertEquals(2, source.position());
        assertThrows(IndexOutOfBoundsException.class, () -> source.getChars(2, 5, target, 0));
    }

    @Test void mappedWindowCanBeFlushedAndCompactedInPlace(@TempDir Path root) throws Exception {
        Path path = Files.write(root.resolve("mapped"), new byte[]{1, 2, 3, 4, 5, 6});
        try (var file = FileChannel.open(path, StandardOpenOption.READ, StandardOpenOption.WRITE)) {
            var mode = FileChannel.MapMode.READ_WRITE;
            assertEquals("READ_WRITE", mode.toString());
            MappedByteBuffer map = file.map(mode, 0, 6);
            map.position(1).mark().position(4).reset();
            assertEquals(1, map.position());
            var window = map.slice(2, 3);
            window.put(0, (byte) 9);
            window.force(0, 1);
            assertEquals(9, Files.readAllBytes(path)[2]);
            map.limit(5).rewind();
            assertEquals(0, map.position());
            map.position(2).compact();
            assertEquals(3, map.position());
            map.clear().force(0, 3);
            assertEquals(6, map.remaining());
            assertThrows(InvalidMarkException.class, map::reset);
            assertThrows(IndexOutOfBoundsException.class, () -> map.force(5, 2));
        }
        assertArrayEquals(new byte[]{9, 4, 5, 4, 5, 6}, Files.readAllBytes(path));
    }
}
