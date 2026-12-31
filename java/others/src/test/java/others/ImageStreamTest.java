// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;
import java.io.*;
import javax.imageio.stream.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class ImageStreamTest {

    @Test
    void readBooleanCase29107() throws Exception {
        try (ImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(false, stream.readBoolean());
        }
    }

    @Test
    void readUnsignedByteCase29109() throws Exception {
        try (ImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(0, stream.readUnsignedByte());
        }
    }

    @Test
    void readShortCase29110() throws Exception {
        try (ImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals((short) 2, stream.readShort());
        }
    }

    @Test
    void readCharCase29112() throws Exception {
        try (ImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals((char) 2, stream.readChar());
        }
    }

    @Test
    void readUnsignedIntCase29114() throws Exception {
        try (ImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(147778L, stream.readUnsignedInt());
        }
    }

    @Test
    void readFullyCase29120() throws Exception {
        try (ImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var buffer = new byte[]{(byte) 2, (byte) 2, (byte) 2};
            stream.readFully(buffer, 1, 1);
            assertEquals("[[2, 0, 2]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void readFullyCase29121() throws Exception {
        try (ImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var buffer = new byte[]{(byte) 2, (byte) 2, (byte) 2};
            stream.readFully(buffer);
            assertEquals("[[0, 2, 65]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void readFullyCase29122() throws Exception {
        try (ImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var buffer = new short[]{(short) 2, (short) 2, (short) 2};
            stream.readFully(buffer, 1, 1);
            assertEquals("[[2, 2, 2]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void readFullyCase29123() throws Exception {
        try (ImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var buffer = new char[]{'A', 'A', 'A'};
            stream.readFully(buffer, 1, 1);
            assertEquals("[[A, \u0002, A]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void readFullyCase29125() throws Exception {
        try (ImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var buffer = new long[]{2L, 2L, 2L};
            stream.readFully(buffer, 1, 1);
            assertEquals("[[2, 634701727663366, 2]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void readFullyCase29126() throws Exception {
        try (ImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var buffer = new float[]{2.5f, 2.5f, 2.5f};
            stream.readFully(buffer, 1, 1);
            assertEquals("[[2.5, 2.07081E-40, 2.5]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void readFullyCase29127() throws Exception {
        try (ImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var buffer = new double[]{2.5d, 2.5d, 2.5d};
            stream.readFully(buffer, 1, 1);
            assertEquals("[[2.5, 3.13584318994556E-309, 2.5]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void flushBeforeCase29139() throws Exception {
        try (ImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertThrows(java.lang.IndexOutOfBoundsException.class, () -> { stream.flushBefore(2L); });
        }
    }

    @Test
    void setByteOrderCase29153() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            stream.setByteOrder(java.nio.ByteOrder.LITTLE_ENDIAN);
            assertEquals((short) 512, stream.readShort());
        }
    }

    @Test
    void getByteOrderCase29154() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals("BIG_ENDIAN", stream.getByteOrder().toString());
        }
    }

    @Test
    void readCase29155() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(0, stream.read());
        }
    }

    @Test
    void readCase29156() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var buffer = new byte[]{(byte) 2, (byte) 2, (byte) 2};
            stream.read(buffer);
            assertEquals("[[0, 2, 65]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void readCase29157() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var buffer = new byte[]{(byte) 2, (byte) 2, (byte) 2};
            stream.read(buffer, 1, 1);
            assertEquals("[[2, 0, 2]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void readBytesCase29158() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var record = new IIOByteBuffer(null, 0, 0);
            stream.readBytes(record, 2);
            assertEquals(2, record.getLength());
        }
    }

    @Test
    void readBooleanCase29159() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(false, stream.readBoolean());
        }
    }

    @Test
    void readByteCase29160() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals((byte) 0, stream.readByte());
        }
    }

    @Test
    void readUnsignedByteCase29161() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(0, stream.readUnsignedByte());
        }
    }

    @Test
    void readShortCase29162() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals((short) 2, stream.readShort());
        }
    }

    @Test
    void readUnsignedShortCase29163() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(2, stream.readUnsignedShort());
        }
    }

    @Test
    void readCharCase29164() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals((char) 2, stream.readChar());
        }
    }

    @Test
    void readIntCase29165() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(147778, stream.readInt());
        }
    }

    @Test
    void readUnsignedIntCase29166() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(147778L, stream.readUnsignedInt());
        }
    }

    @Test
    void readLongCase29167() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(634701727663366L, stream.readLong());
        }
    }

    @Test
    void readFloatCase29168() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(2.07081E-40f, stream.readFloat());
        }
    }

    @Test
    void readDoubleCase29169() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(3.13584318994556E-309d, stream.readDouble());
        }
    }

    @Test
    void readLineCase29170() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals("\u0000\u0002AB\u0003\u0004\u0005\u0006\u0007\u0008\t", stream.readLine());
        }
    }

    @Test
    void readUTFCase29171() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals("AB", stream.readUTF());
        }
    }

    @Test
    void readFullyCase29172() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var buffer = new byte[]{(byte) 2, (byte) 2, (byte) 2};
            stream.readFully(buffer, 1, 1);
            assertEquals("[[2, 0, 2]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void readFullyCase29174() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var buffer = new short[]{(short) 2, (short) 2, (short) 2};
            stream.readFully(buffer, 1, 1);
            assertEquals("[[2, 2, 2]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void readFullyCase29175() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var buffer = new char[]{'A', 'A', 'A'};
            stream.readFully(buffer, 1, 1);
            assertEquals("[[A, \u0002, A]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void readFullyCase29176() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var buffer = new int[]{1, 1, 1};
            stream.readFully(buffer, 1, 1);
            assertEquals("[[1, 147778, 1]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void readFullyCase29177() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var buffer = new long[]{2L, 2L, 2L};
            stream.readFully(buffer, 1, 1);
            assertEquals("[[2, 634701727663366, 2]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void readFullyCase29178() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var buffer = new float[]{2.5f, 2.5f, 2.5f};
            stream.readFully(buffer, 1, 1);
            assertEquals("[[2.5, 2.07081E-40, 2.5]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void readFullyCase29179() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var buffer = new double[]{2.5d, 2.5d, 2.5d};
            stream.readFully(buffer, 1, 1);
            assertEquals("[[2.5, 3.13584318994556E-309, 2.5]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void readBitCase29183() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(0, stream.readBit());
        }
    }

    @Test
    void readBitsCase29184() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(0L, stream.readBits(1));
        }
    }

    @Test
    void lengthCase29185() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(-1L, stream.length());
        }
    }

    @Test
    void skipBytesCase29186() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(1, stream.skipBytes(1));
        }
    }

    @Test
    void skipBytesCase29187() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(2L, stream.skipBytes(2L));
        }
    }

    @Test
    void isCachedCase29194() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(true, stream.isCached());
        }
    }

    @Test
    void isCachedMemoryCase29195() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(true, stream.isCachedMemory());
        }
    }

    @Test
    void isCachedFileCase29196() throws Exception {
        try (ImageInputStreamImpl stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(false, stream.isCachedFile());
        }
    }

    @Test
    void writeCase29200() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.write(1); stream.flush();
            assertEquals("[[1]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeCase29202() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.write(new byte[]{(byte) 2, (byte) 2, (byte) 2}, 1, 1); stream.flush();
            assertEquals("[[2]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeBooleanCase29203() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeBoolean(true); stream.flush();
            assertEquals("[[1]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeCharCase29206() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeChar(1); stream.flush();
            assertEquals("[[0, 1]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeCharsCase29212() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeChars("sample"); stream.flush();
            assertEquals("[[0, 115, 0, 97, 0, 109, 0, 112, 0, 108, 0, 101]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeShortsCase29214() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeShorts(new short[]{(short) 2, (short) 2, (short) 2}, 1, 1); stream.flush();
            assertEquals("[[0, 2]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeCharsCase29215() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeChars(new char[]{'A', 'A', 'A'}, 1, 1); stream.flush();
            assertEquals("[[0, 65]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeLongsCase29217() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeLongs(new long[]{2L, 2L, 2L}, 1, 1); stream.flush();
            assertEquals("[[0, 0, 0, 0, 0, 0, 0, 2]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeFloatsCase29218() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeFloats(new float[]{2.5f, 2.5f, 2.5f}, 1, 1); stream.flush();
            assertEquals("[[64, 32, 0, 0]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeDoublesCase29219() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeDoubles(new double[]{2.5d, 2.5d, 2.5d}, 1, 1); stream.flush();
            assertEquals("[[64, 4, 0, 0, 0, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeCase29225() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.write(1); stream.flush();
            assertEquals("[[1]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeCase29227() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.write(new byte[]{(byte) 2, (byte) 2, (byte) 2}, 1, 1); stream.flush();
            assertEquals("[[2]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeBooleanCase29228() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeBoolean(true); stream.flush();
            assertEquals("[[1]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeByteCase29229() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeByte(1); stream.flush();
            assertEquals("[[1]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeShortCase29230() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeShort(1); stream.flush();
            assertEquals("[[0, 1]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeCharCase29231() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeChar(1); stream.flush();
            assertEquals("[[0, 1]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeIntCase29232() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeInt(1); stream.flush();
            assertEquals("[[0, 0, 0, 1]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeLongCase29233() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeLong(2L); stream.flush();
            assertEquals("[[0, 0, 0, 0, 0, 0, 0, 2]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeFloatCase29234() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeFloat(2.5f); stream.flush();
            assertEquals("[[64, 32, 0, 0]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeDoubleCase29235() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeDouble(2.5d); stream.flush();
            assertEquals("[[64, 4, 0, 0, 0, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeBytesCase29236() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeBytes("sample"); stream.flush();
            assertEquals("[[115, 97, 109, 112, 108, 101]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeCharsCase29237() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeChars("sample"); stream.flush();
            assertEquals("[[0, 115, 0, 97, 0, 109, 0, 112, 0, 108, 0, 101]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeUTFCase29238() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeUTF("sample"); stream.flush();
            assertEquals("[[0, 6, 115, 97, 109, 112, 108, 101]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeShortsCase29239() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeShorts(new short[]{(short) 2, (short) 2, (short) 2}, 1, 1); stream.flush();
            assertEquals("[[0, 2]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeCharsCase29240() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeChars(new char[]{'A', 'A', 'A'}, 1, 1); stream.flush();
            assertEquals("[[0, 65]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeIntsCase29241() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeInts(new int[]{1, 1, 1}, 1, 1); stream.flush();
            assertEquals("[[0, 0, 0, 1]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeLongsCase29242() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeLongs(new long[]{2L, 2L, 2L}, 1, 1); stream.flush();
            assertEquals("[[0, 0, 0, 0, 0, 0, 0, 2]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeFloatsCase29243() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeFloats(new float[]{2.5f, 2.5f, 2.5f}, 1, 1); stream.flush();
            assertEquals("[[64, 32, 0, 0]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeDoublesCase29244() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (ImageOutputStreamImpl stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.writeDoubles(new double[]{2.5d, 2.5d, 2.5d}, 1, 1); stream.flush();
            assertEquals("[[64, 4, 0, 0, 0, 0, 0, 0]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void readCase29250() throws Exception {
        try (MemoryCacheImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(0, stream.read());
        }
    }

    @Test
    void readCase29251() throws Exception {
        try (MemoryCacheImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            var buffer = new byte[]{(byte) 2, (byte) 2, (byte) 2};
            stream.read(buffer, 1, 1);
            assertEquals("[[2, 0, 2]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void flushBeforeCase29252() throws Exception {
        try (MemoryCacheImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertThrows(java.lang.IndexOutOfBoundsException.class, () -> { stream.flushBefore(2L); });
        }
    }

    @Test
    void isCachedCase29253() throws Exception {
        try (MemoryCacheImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(true, stream.isCached());
        }
    }

    @Test
    void isCachedFileCase29254() throws Exception {
        try (MemoryCacheImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(false, stream.isCachedFile());
        }
    }

    @Test
    void isCachedMemoryCase29255() throws Exception {
        try (MemoryCacheImageInputStream stream = new MemoryCacheImageInputStream(new ByteArrayInputStream(
                new byte[]{0, 2, 65, 66, 3, 4, 5, 6, 7, 8, 9, 10}))) {
            assertEquals(true, stream.isCachedMemory());
        }
    }

    @Test
    void readCase29260() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (MemoryCacheImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            assertEquals(-1, stream.read());
        }
    }

    @Test
    void readCase29261() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (MemoryCacheImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            var buffer = new byte[]{(byte) 2, (byte) 2, (byte) 2};
            stream.read(buffer, 1, 1);
            assertEquals("[[2, 2, 2]]", java.util.Arrays.deepToString(new Object[]{buffer}));
        }
    }

    @Test
    void writeCase29262() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (MemoryCacheImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.write(1); stream.flush();
            assertEquals("[[1]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void writeCase29263() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (MemoryCacheImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            stream.write(new byte[]{(byte) 2, (byte) 2, (byte) 2}, 1, 1); stream.flush();
            assertEquals("[[2]]", java.util.Arrays.deepToString(new Object[]{bytes.toByteArray()}));
        }
    }

    @Test
    void isCachedCase29265() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (MemoryCacheImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            assertEquals(true, stream.isCached());
        }
    }

    @Test
    void isCachedFileCase29266() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (MemoryCacheImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            assertEquals(false, stream.isCachedFile());
        }
    }

    @Test
    void isCachedMemoryCase29267() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (MemoryCacheImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            assertEquals(true, stream.isCachedMemory());
        }
    }

    @Test
    void flushBeforeCase29269() throws Exception {
        var bytes = new ByteArrayOutputStream();
        try (MemoryCacheImageOutputStream stream = new MemoryCacheImageOutputStream(bytes)) {
            assertThrows(java.lang.IndexOutOfBoundsException.class, () -> { stream.flushBefore(2L); });
        }
    }
}
