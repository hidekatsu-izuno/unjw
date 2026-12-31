// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;
import java.nio.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class BufferStateTest {

    @Test
    void buffer7745() throws Exception {
        ByteBuffer buffer = ByteBuffer.allocate(12);
        buffer.put(0, (byte) 65);
        buffer.put(1, (byte) 66);
        buffer.position(1);
        assertEquals(1, buffer.get(1, new byte[]{(byte) 2, (byte) 2, (byte) 2}, 1, 1).position());
    }

    @Test
    void buffer7746() throws Exception {
        ByteBuffer buffer = ByteBuffer.allocate(12);
        buffer.put(0, (byte) 65);
        buffer.put(1, (byte) 66);
        buffer.position(1);
        assertEquals(1, buffer.get(1, new byte[]{(byte) 2, (byte) 2, (byte) 2}).position());
    }

    @Test
    void buffer7748() throws Exception {
        ByteBuffer buffer = ByteBuffer.allocate(12);
        buffer.put(0, (byte) 65);
        buffer.put(1, (byte) 66);
        buffer.position(1);
        assertEquals("[65, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]", java.util.Arrays.toString(buffer.put(1, ByteBuffer.allocate(6), 1, 1).array()));
    }

    @Test
    void buffer7751() throws Exception {
        ByteBuffer buffer = ByteBuffer.allocate(12);
        buffer.put(0, (byte) 65);
        buffer.put(1, (byte) 66);
        buffer.position(1);
        assertEquals("[65, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]", java.util.Arrays.toString(buffer.put(1, new byte[]{(byte) 2, (byte) 2, (byte) 2}, 1, 1).array()));
    }

    @Test
    void buffer7752() throws Exception {
        ByteBuffer buffer = ByteBuffer.allocate(12);
        buffer.put(0, (byte) 65);
        buffer.put(1, (byte) 66);
        buffer.position(1);
        assertEquals("[65, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0]", java.util.Arrays.toString(buffer.put(1, new byte[]{(byte) 2, (byte) 2, (byte) 2}).array()));
    }

    @Test
    void buffer7755() throws Exception {
        ByteBuffer buffer = ByteBuffer.allocate(12);
        buffer.put(0, (byte) 65);
        buffer.put(1, (byte) 66);
        buffer.position(1);
        assertEquals(0, buffer.arrayOffset());
    }

    @Test
    void buffer7762() throws Exception {
        ByteBuffer buffer = ByteBuffer.allocate(12);
        buffer.put(0, (byte) 65);
        buffer.put(1, (byte) 66);
        buffer.position(1);
        assertEquals(0, buffer.rewind().position());
    }

    @Test
    void buffer7765() throws Exception {
        ByteBuffer buffer = ByteBuffer.allocate(12);
        buffer.put(0, (byte) 65);
        buffer.put(1, (byte) 66);
        buffer.position(1);
        assertEquals("java.nio.HeapByteBuffer[pos=1 lim=12 cap=12]", buffer.toString());
    }

    @Test
    void buffer7814() throws Exception {
        CharBuffer buffer = CharBuffer.allocate(12);
        buffer.put(0, (char) 65);
        buffer.put(1, (char) 66);
        buffer.position(1);
        assertEquals(1, CharBuffer.wrap("letters", 1, 1).position());
    }

    @Test
    void buffer7825() throws Exception {
        CharBuffer buffer = CharBuffer.allocate(12);
        buffer.put(0, (char) 65);
        buffer.put(1, (char) 66);
        buffer.position(1);
        assertEquals(4, buffer.get(new char[]{'A', 'A', 'A'}).position());
    }

    @Test
    void buffer7826() throws Exception {
        CharBuffer buffer = CharBuffer.allocate(12);
        buffer.put(0, (char) 65);
        buffer.put(1, (char) 66);
        buffer.position(1);
        assertEquals(1, buffer.get(1, new char[]{'A', 'A', 'A'}, 1, 1).position());
    }

    @Test
    void buffer7827() throws Exception {
        CharBuffer buffer = CharBuffer.allocate(12);
        buffer.put(0, (char) 65);
        buffer.put(1, (char) 66);
        buffer.position(1);
        assertEquals(1, buffer.get(1, new char[]{'A', 'A', 'A'}).position());
    }

    @Test
    void buffer7829() throws Exception {
        CharBuffer buffer = CharBuffer.allocate(12);
        buffer.put(0, (char) 65);
        buffer.put(1, (char) 66);
        buffer.position(1);
        assertEquals("[A, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000]", java.util.Arrays.toString(buffer.put(1, CharBuffer.allocate(6), 1, 1).array()));
    }

    @Test
    void buffer7830() throws Exception {
        CharBuffer buffer = CharBuffer.allocate(12);
        buffer.put(0, (char) 65);
        buffer.put(1, (char) 66);
        buffer.position(1);
        assertEquals("[A, A, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000]", java.util.Arrays.toString(buffer.put(new char[]{'A', 'A', 'A'}, 1, 1).array()));
    }

    @Test
    void buffer7832() throws Exception {
        CharBuffer buffer = CharBuffer.allocate(12);
        buffer.put(0, (char) 65);
        buffer.put(1, (char) 66);
        buffer.position(1);
        assertEquals("[A, A, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000]", java.util.Arrays.toString(buffer.put(1, new char[]{'A', 'A', 'A'}, 1, 1).array()));
    }

    @Test
    void buffer7833() throws Exception {
        CharBuffer buffer = CharBuffer.allocate(12);
        buffer.put(0, (char) 65);
        buffer.put(1, (char) 66);
        buffer.position(1);
        assertEquals("[A, A, A, A, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000]", java.util.Arrays.toString(buffer.put(1, new char[]{'A', 'A', 'A'}).array()));
    }

    @Test
    void buffer7838() throws Exception {
        CharBuffer buffer = CharBuffer.allocate(12);
        buffer.put(0, (char) 65);
        buffer.put(1, (char) 66);
        buffer.position(1);
        assertEquals(0, buffer.arrayOffset());
    }

    @Test
    void buffer7841() throws Exception {
        CharBuffer buffer = CharBuffer.allocate(12);
        buffer.put(0, (char) 65);
        buffer.put(1, (char) 66);
        buffer.position(1);
        assertEquals(1, buffer.mark().position());
    }

    @Test
    void buffer7842() throws Exception {
        CharBuffer buffer = CharBuffer.allocate(12);
        buffer.put(0, (char) 65);
        buffer.put(1, (char) 66);
        buffer.position(1);
        assertThrows(java.nio.InvalidMarkException.class, () -> buffer.reset().position());
    }

    @Test
    void buffer7850() throws Exception {
        CharBuffer buffer = CharBuffer.allocate(12);
        buffer.put(0, (char) 65);
        buffer.put(1, (char) 66);
        buffer.position(1);
        assertEquals(66, buffer.compareTo(CharBuffer.allocate(6)));
    }

    @Test
    void buffer7851() throws Exception {
        CharBuffer buffer = CharBuffer.allocate(12);
        buffer.put(0, (char) 65);
        buffer.put(1, (char) 66);
        buffer.position(1);
        assertEquals(0, buffer.mismatch(CharBuffer.allocate(6)));
    }

    @Test
    void buffer7855() throws Exception {
        CharBuffer buffer = CharBuffer.allocate(12);
        buffer.put(0, (char) 65);
        buffer.put(1, (char) 66);
        buffer.position(1);
        assertEquals(false, buffer.isEmpty());
    }

    @Test
    void buffer7858() throws Exception {
        CharBuffer buffer = CharBuffer.allocate(12);
        buffer.put(0, (char) 65);
        buffer.put(1, (char) 66);
        buffer.position(1);
        assertEquals("[A, l, e, t, t, e, r, s, \u0000, \u0000, \u0000, \u0000]", java.util.Arrays.toString(buffer.append("letters").array()));
    }

    @Test
    void buffer7859() throws Exception {
        CharBuffer buffer = CharBuffer.allocate(12);
        buffer.put(0, (char) 65);
        buffer.put(1, (char) 66);
        buffer.position(1);
        assertEquals("[A, B, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000, \u0000]", java.util.Arrays.toString(buffer.append("letters", 1, 1).array()));
    }

    @Test
    void buffer7865() throws Exception {
        DoubleBuffer buffer = DoubleBuffer.allocate(12);
        buffer.put(0, (double) 65);
        buffer.put(1, (double) 66);
        buffer.position(1);
        assertEquals(1, DoubleBuffer.wrap(new double[]{2.5d, 2.5d, 2.5d}, 1, 1).position());
    }

    @Test
    void buffer7875() throws Exception {
        DoubleBuffer buffer = DoubleBuffer.allocate(12);
        buffer.put(0, (double) 65);
        buffer.put(1, (double) 66);
        buffer.position(1);
        assertEquals(2, buffer.get(new double[]{2.5d, 2.5d, 2.5d}, 1, 1).position());
    }

    @Test
    void buffer7877() throws Exception {
        DoubleBuffer buffer = DoubleBuffer.allocate(12);
        buffer.put(0, (double) 65);
        buffer.put(1, (double) 66);
        buffer.position(1);
        assertEquals(1, buffer.get(1, new double[]{2.5d, 2.5d, 2.5d}, 1, 1).position());
    }

    @Test
    void buffer7878() throws Exception {
        DoubleBuffer buffer = DoubleBuffer.allocate(12);
        buffer.put(0, (double) 65);
        buffer.put(1, (double) 66);
        buffer.position(1);
        assertEquals(1, buffer.get(1, new double[]{2.5d, 2.5d, 2.5d}).position());
    }

    @Test
    void buffer7881() throws Exception {
        DoubleBuffer buffer = DoubleBuffer.allocate(12);
        buffer.put(0, (double) 65);
        buffer.put(1, (double) 66);
        buffer.position(1);
        assertEquals("[65.0, 2.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]", java.util.Arrays.toString(buffer.put(new double[]{2.5d, 2.5d, 2.5d}, 1, 1).array()));
    }

    @Test
    void buffer7882() throws Exception {
        DoubleBuffer buffer = DoubleBuffer.allocate(12);
        buffer.put(0, (double) 65);
        buffer.put(1, (double) 66);
        buffer.position(1);
        assertEquals("[65.0, 2.5, 2.5, 2.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]", java.util.Arrays.toString(buffer.put(new double[]{2.5d, 2.5d, 2.5d}).array()));
    }

    @Test
    void buffer7883() throws Exception {
        DoubleBuffer buffer = DoubleBuffer.allocate(12);
        buffer.put(0, (double) 65);
        buffer.put(1, (double) 66);
        buffer.position(1);
        assertEquals("[65.0, 2.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]", java.util.Arrays.toString(buffer.put(1, new double[]{2.5d, 2.5d, 2.5d}, 1, 1).array()));
    }

    @Test
    void buffer7885() throws Exception {
        DoubleBuffer buffer = DoubleBuffer.allocate(12);
        buffer.put(0, (double) 65);
        buffer.put(1, (double) 66);
        buffer.position(1);
        assertEquals(true, buffer.hasArray());
    }

    @Test
    void buffer7886() throws Exception {
        DoubleBuffer buffer = DoubleBuffer.allocate(12);
        buffer.put(0, (double) 65);
        buffer.put(1, (double) 66);
        buffer.position(1);
        assertEquals("[[65.0, 66.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]]", java.util.Arrays.deepToString(new Object[]{buffer.array()}));
    }

    @Test
    void buffer7887() throws Exception {
        DoubleBuffer buffer = DoubleBuffer.allocate(12);
        buffer.put(0, (double) 65);
        buffer.put(1, (double) 66);
        buffer.position(1);
        assertEquals(0, buffer.arrayOffset());
    }

    @Test
    void buffer7890() throws Exception {
        DoubleBuffer buffer = DoubleBuffer.allocate(12);
        buffer.put(0, (double) 65);
        buffer.put(1, (double) 66);
        buffer.position(1);
        assertEquals(1, buffer.mark().position());
    }

    @Test
    void buffer7891() throws Exception {
        DoubleBuffer buffer = DoubleBuffer.allocate(12);
        buffer.put(0, (double) 65);
        buffer.put(1, (double) 66);
        buffer.position(1);
        assertThrows(java.nio.InvalidMarkException.class, () -> buffer.reset().position());
    }

    @Test
    void buffer7892() throws Exception {
        DoubleBuffer buffer = DoubleBuffer.allocate(12);
        buffer.put(0, (double) 65);
        buffer.put(1, (double) 66);
        buffer.position(1);
        assertEquals(0, buffer.clear().position());
    }

    @Test
    void buffer7894() throws Exception {
        DoubleBuffer buffer = DoubleBuffer.allocate(12);
        buffer.put(0, (double) 65);
        buffer.put(1, (double) 66);
        buffer.position(1);
        assertEquals(0, buffer.rewind().position());
    }

    @Test
    void buffer7897() throws Exception {
        DoubleBuffer buffer = DoubleBuffer.allocate(12);
        buffer.put(0, (double) 65);
        buffer.put(1, (double) 66);
        buffer.position(1);
        assertEquals("java.nio.HeapDoubleBuffer[pos=1 lim=12 cap=12]", buffer.toString());
    }

    @Test
    void buffer7905() throws Exception {
        FloatBuffer buffer = FloatBuffer.allocate(12);
        buffer.put(0, (float) 65);
        buffer.put(1, (float) 66);
        buffer.position(1);
        assertEquals(1, FloatBuffer.wrap(new float[]{2.5f, 2.5f, 2.5f}, 1, 1).position());
    }

    @Test
    void buffer7915() throws Exception {
        FloatBuffer buffer = FloatBuffer.allocate(12);
        buffer.put(0, (float) 65);
        buffer.put(1, (float) 66);
        buffer.position(1);
        assertEquals(2, buffer.get(new float[]{2.5f, 2.5f, 2.5f}, 1, 1).position());
    }

    @Test
    void buffer7916() throws Exception {
        FloatBuffer buffer = FloatBuffer.allocate(12);
        buffer.put(0, (float) 65);
        buffer.put(1, (float) 66);
        buffer.position(1);
        assertEquals(4, buffer.get(new float[]{2.5f, 2.5f, 2.5f}).position());
    }

    @Test
    void buffer7917() throws Exception {
        FloatBuffer buffer = FloatBuffer.allocate(12);
        buffer.put(0, (float) 65);
        buffer.put(1, (float) 66);
        buffer.position(1);
        assertEquals(1, buffer.get(1, new float[]{2.5f, 2.5f, 2.5f}, 1, 1).position());
    }

    @Test
    void buffer7918() throws Exception {
        FloatBuffer buffer = FloatBuffer.allocate(12);
        buffer.put(0, (float) 65);
        buffer.put(1, (float) 66);
        buffer.position(1);
        assertEquals(1, buffer.get(1, new float[]{2.5f, 2.5f, 2.5f}).position());
    }

    @Test
    void buffer7921() throws Exception {
        FloatBuffer buffer = FloatBuffer.allocate(12);
        buffer.put(0, (float) 65);
        buffer.put(1, (float) 66);
        buffer.position(1);
        assertEquals("[65.0, 2.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]", java.util.Arrays.toString(buffer.put(new float[]{2.5f, 2.5f, 2.5f}, 1, 1).array()));
    }

    @Test
    void buffer7923() throws Exception {
        FloatBuffer buffer = FloatBuffer.allocate(12);
        buffer.put(0, (float) 65);
        buffer.put(1, (float) 66);
        buffer.position(1);
        assertEquals("[65.0, 2.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]", java.util.Arrays.toString(buffer.put(1, new float[]{2.5f, 2.5f, 2.5f}, 1, 1).array()));
    }

    @Test
    void buffer7925() throws Exception {
        FloatBuffer buffer = FloatBuffer.allocate(12);
        buffer.put(0, (float) 65);
        buffer.put(1, (float) 66);
        buffer.position(1);
        assertEquals(true, buffer.hasArray());
    }

    @Test
    void buffer7926() throws Exception {
        FloatBuffer buffer = FloatBuffer.allocate(12);
        buffer.put(0, (float) 65);
        buffer.put(1, (float) 66);
        buffer.position(1);
        assertEquals("[[65.0, 66.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]]", java.util.Arrays.deepToString(new Object[]{buffer.array()}));
    }

    @Test
    void buffer7927() throws Exception {
        FloatBuffer buffer = FloatBuffer.allocate(12);
        buffer.put(0, (float) 65);
        buffer.put(1, (float) 66);
        buffer.position(1);
        assertEquals(0, buffer.arrayOffset());
    }

    @Test
    void buffer7930() throws Exception {
        FloatBuffer buffer = FloatBuffer.allocate(12);
        buffer.put(0, (float) 65);
        buffer.put(1, (float) 66);
        buffer.position(1);
        assertEquals(1, buffer.mark().position());
    }

    @Test
    void buffer7931() throws Exception {
        FloatBuffer buffer = FloatBuffer.allocate(12);
        buffer.put(0, (float) 65);
        buffer.put(1, (float) 66);
        buffer.position(1);
        assertThrows(java.nio.InvalidMarkException.class, () -> buffer.reset().position());
    }

    @Test
    void buffer7932() throws Exception {
        FloatBuffer buffer = FloatBuffer.allocate(12);
        buffer.put(0, (float) 65);
        buffer.put(1, (float) 66);
        buffer.position(1);
        assertEquals(0, buffer.clear().position());
    }

    @Test
    void buffer7934() throws Exception {
        FloatBuffer buffer = FloatBuffer.allocate(12);
        buffer.put(0, (float) 65);
        buffer.put(1, (float) 66);
        buffer.position(1);
        assertEquals(0, buffer.rewind().position());
    }

    @Test
    void buffer7937() throws Exception {
        FloatBuffer buffer = FloatBuffer.allocate(12);
        buffer.put(0, (float) 65);
        buffer.put(1, (float) 66);
        buffer.position(1);
        assertEquals("java.nio.HeapFloatBuffer[pos=1 lim=12 cap=12]", buffer.toString());
    }

    @Test
    void buffer7957() throws Exception {
        IntBuffer buffer = IntBuffer.allocate(12);
        buffer.put(0, (int) 65);
        buffer.put(1, (int) 66);
        buffer.position(1);
        assertEquals(1, buffer.get(1, new int[]{1, 1, 1}, 1, 1).position());
    }

    @Test
    void buffer7958() throws Exception {
        IntBuffer buffer = IntBuffer.allocate(12);
        buffer.put(0, (int) 65);
        buffer.put(1, (int) 66);
        buffer.position(1);
        assertEquals(1, buffer.get(1, new int[]{1, 1, 1}).position());
    }

    @Test
    void buffer7963() throws Exception {
        IntBuffer buffer = IntBuffer.allocate(12);
        buffer.put(0, (int) 65);
        buffer.put(1, (int) 66);
        buffer.position(1);
        assertEquals("[65, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]", java.util.Arrays.toString(buffer.put(1, new int[]{1, 1, 1}, 1, 1).array()));
    }

    @Test
    void buffer7964() throws Exception {
        IntBuffer buffer = IntBuffer.allocate(12);
        buffer.put(0, (int) 65);
        buffer.put(1, (int) 66);
        buffer.position(1);
        assertEquals("[65, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0]", java.util.Arrays.toString(buffer.put(1, new int[]{1, 1, 1}).array()));
    }

    @Test
    void buffer7974() throws Exception {
        IntBuffer buffer = IntBuffer.allocate(12);
        buffer.put(0, (int) 65);
        buffer.put(1, (int) 66);
        buffer.position(1);
        assertEquals(0, buffer.rewind().position());
    }

    @Test
    void buffer7977() throws Exception {
        IntBuffer buffer = IntBuffer.allocate(12);
        buffer.put(0, (int) 65);
        buffer.put(1, (int) 66);
        buffer.position(1);
        assertEquals("java.nio.HeapIntBuffer[pos=1 lim=12 cap=12]", buffer.toString());
    }

    @Test
    void buffer7981() throws Exception {
        IntBuffer buffer = IntBuffer.allocate(12);
        buffer.put(0, (int) 65);
        buffer.put(1, (int) 66);
        buffer.position(1);
        assertEquals(0, buffer.mismatch(IntBuffer.allocate(6)));
    }

    @Test
    void buffer7999() throws Exception {
        LongBuffer buffer = LongBuffer.allocate(12);
        buffer.put(0, (long) 65);
        buffer.put(1, (long) 66);
        buffer.position(1);
        assertEquals(1, buffer.get(1, new long[]{2L, 2L, 2L}, 1, 1).position());
    }

    @Test
    void buffer8000() throws Exception {
        LongBuffer buffer = LongBuffer.allocate(12);
        buffer.put(0, (long) 65);
        buffer.put(1, (long) 66);
        buffer.position(1);
        assertEquals(1, buffer.get(1, new long[]{2L, 2L, 2L}).position());
    }

    @Test
    void buffer8002() throws Exception {
        LongBuffer buffer = LongBuffer.allocate(12);
        buffer.put(0, (long) 65);
        buffer.put(1, (long) 66);
        buffer.position(1);
        assertEquals("[65, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]", java.util.Arrays.toString(buffer.put(1, LongBuffer.allocate(6), 1, 1).array()));
    }

    @Test
    void buffer8005() throws Exception {
        LongBuffer buffer = LongBuffer.allocate(12);
        buffer.put(0, (long) 65);
        buffer.put(1, (long) 66);
        buffer.position(1);
        assertEquals("[65, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]", java.util.Arrays.toString(buffer.put(1, new long[]{2L, 2L, 2L}, 1, 1).array()));
    }

    @Test
    void buffer8006() throws Exception {
        LongBuffer buffer = LongBuffer.allocate(12);
        buffer.put(0, (long) 65);
        buffer.put(1, (long) 66);
        buffer.position(1);
        assertEquals("[65, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0]", java.util.Arrays.toString(buffer.put(1, new long[]{2L, 2L, 2L}).array()));
    }

    @Test
    void buffer8014() throws Exception {
        LongBuffer buffer = LongBuffer.allocate(12);
        buffer.put(0, (long) 65);
        buffer.put(1, (long) 66);
        buffer.position(1);
        assertEquals(0, buffer.clear().position());
    }

    @Test
    void buffer8016() throws Exception {
        LongBuffer buffer = LongBuffer.allocate(12);
        buffer.put(0, (long) 65);
        buffer.put(1, (long) 66);
        buffer.position(1);
        assertEquals(0, buffer.rewind().position());
    }

    @Test
    void buffer8019() throws Exception {
        LongBuffer buffer = LongBuffer.allocate(12);
        buffer.put(0, (long) 65);
        buffer.put(1, (long) 66);
        buffer.position(1);
        assertEquals("java.nio.HeapLongBuffer[pos=1 lim=12 cap=12]", buffer.toString());
    }

    @Test
    void buffer8023() throws Exception {
        LongBuffer buffer = LongBuffer.allocate(12);
        buffer.put(0, (long) 65);
        buffer.put(1, (long) 66);
        buffer.position(1);
        assertEquals(0, buffer.mismatch(LongBuffer.allocate(6)));
    }

    @Test
    void buffer8055() throws Exception {
        ShortBuffer buffer = ShortBuffer.allocate(12);
        buffer.put(0, (short) 65);
        buffer.put(1, (short) 66);
        buffer.position(1);
        assertEquals(2, buffer.get(new short[]{(short) 2, (short) 2, (short) 2}, 1, 1).position());
    }

    @Test
    void buffer8058() throws Exception {
        ShortBuffer buffer = ShortBuffer.allocate(12);
        buffer.put(0, (short) 65);
        buffer.put(1, (short) 66);
        buffer.position(1);
        assertEquals(1, buffer.get(1, new short[]{(short) 2, (short) 2, (short) 2}).position());
    }

    @Test
    void buffer8061() throws Exception {
        ShortBuffer buffer = ShortBuffer.allocate(12);
        buffer.put(0, (short) 65);
        buffer.put(1, (short) 66);
        buffer.position(1);
        assertEquals("[65, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]", java.util.Arrays.toString(buffer.put(new short[]{(short) 2, (short) 2, (short) 2}, 1, 1).array()));
    }

    @Test
    void buffer8063() throws Exception {
        ShortBuffer buffer = ShortBuffer.allocate(12);
        buffer.put(0, (short) 65);
        buffer.put(1, (short) 66);
        buffer.position(1);
        assertEquals("[65, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]", java.util.Arrays.toString(buffer.put(1, new short[]{(short) 2, (short) 2, (short) 2}, 1, 1).array()));
    }

    @Test
    void buffer8064() throws Exception {
        ShortBuffer buffer = ShortBuffer.allocate(12);
        buffer.put(0, (short) 65);
        buffer.put(1, (short) 66);
        buffer.position(1);
        assertEquals("[65, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0]", java.util.Arrays.toString(buffer.put(1, new short[]{(short) 2, (short) 2, (short) 2}).array()));
    }

    @Test
    void buffer8069() throws Exception {
        ShortBuffer buffer = ShortBuffer.allocate(12);
        buffer.put(0, (short) 65);
        buffer.put(1, (short) 66);
        buffer.position(1);
        assertEquals(1, buffer.limit(1).position());
    }

    @Test
    void buffer8074() throws Exception {
        ShortBuffer buffer = ShortBuffer.allocate(12);
        buffer.put(0, (short) 65);
        buffer.put(1, (short) 66);
        buffer.position(1);
        assertEquals(0, buffer.rewind().position());
    }

    @Test
    void buffer8077() throws Exception {
        ShortBuffer buffer = ShortBuffer.allocate(12);
        buffer.put(0, (short) 65);
        buffer.put(1, (short) 66);
        buffer.position(1);
        assertEquals("java.nio.HeapShortBuffer[pos=1 lim=12 cap=12]", buffer.toString());
    }
}
