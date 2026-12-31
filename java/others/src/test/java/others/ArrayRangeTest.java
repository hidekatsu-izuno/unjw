// SPDX-License-Identifier: Apache-2.0

package others;

import org.junit.jupiter.api.Test;
import java.util.Arrays;

import static org.junit.jupiter.api.Assertions.*;

class ArrayRangeTest {
    @Test
    void booleanRangeAndOrdering() {
        boolean[] a = {true, false, true};
        boolean[] b = {true, true, true};
        assertTrue(Arrays.compare(a, b) < 0);
        assertTrue(Arrays.compare(a, 1, 3, b, 0, 2) < 0);
        assertEquals(1, Arrays.mismatch(a, b));
        assertEquals(0, Arrays.mismatch(a, 1, 3, b, 0, 2));
        assertEquals(-1, Arrays.mismatch(a, 2, 3, b, 0, 1));
        assertEquals(1, Arrays.mismatch(b, 0, 1, b, 0, 2));
        assertTrue(Arrays.equals(a, 0, 1, b, 1, 2));
        assertFalse(Arrays.equals(a, 0, 2, b, 0, 2));
        assertThrows(IllegalArgumentException.class, () -> Arrays.mismatch(a, 2, 1, b, 0, 2));
        assertThrows(ArrayIndexOutOfBoundsException.class, () -> Arrays.compare(a, -1, 1, b, 0, 2));
    }

    @Test
    void byteRangeAndOrdering() {
        byte[] a = {1, 0, 1};
        byte[] b = {1, 1, 1};
        assertTrue(Arrays.compare(a, b) < 0);
        assertTrue(Arrays.compare(a, 1, 3, b, 0, 2) < 0);
        assertEquals(1, Arrays.mismatch(a, b));
        assertEquals(0, Arrays.mismatch(a, 1, 3, b, 0, 2));
        assertEquals(-1, Arrays.mismatch(a, 2, 3, b, 0, 1));
        assertEquals(1, Arrays.mismatch(b, 0, 1, b, 0, 2));
        assertTrue(Arrays.equals(a, 0, 1, b, 1, 2));
        assertFalse(Arrays.equals(a, 0, 2, b, 0, 2));
        assertThrows(IllegalArgumentException.class, () -> Arrays.mismatch(a, 2, 1, b, 0, 2));
        assertThrows(ArrayIndexOutOfBoundsException.class, () -> Arrays.compare(a, -1, 1, b, 0, 2));
        byte[] values = {4, 3, 1, 2, 0};
        Arrays.sort(values, 1, 4);
        assertArrayEquals(new byte[] {4, 1, 2, 3, 0}, values);
        assertEquals(2, Arrays.binarySearch(values, 1, 4, (byte) 2));
        Arrays.parallelSort(values);
        assertEquals(-6, Arrays.binarySearch(values, (byte) 5));
        byte[] negative = {-1};
        assertTrue(Arrays.compareUnsigned(negative, a) > 0);
        assertTrue(Arrays.compareUnsigned(negative, 0, 1, a, 0, 1) > 0);
    }

    @Test
    void shortRangeAndOrdering() {
        short[] a = {1, 0, 1};
        short[] b = {1, 1, 1};
        assertTrue(Arrays.compare(a, b) < 0);
        assertTrue(Arrays.compare(a, 1, 3, b, 0, 2) < 0);
        assertEquals(1, Arrays.mismatch(a, b));
        assertEquals(0, Arrays.mismatch(a, 1, 3, b, 0, 2));
        assertEquals(-1, Arrays.mismatch(a, 2, 3, b, 0, 1));
        assertEquals(1, Arrays.mismatch(b, 0, 1, b, 0, 2));
        assertTrue(Arrays.equals(a, 0, 1, b, 1, 2));
        assertFalse(Arrays.equals(a, 0, 2, b, 0, 2));
        assertThrows(IllegalArgumentException.class, () -> Arrays.mismatch(a, 2, 1, b, 0, 2));
        assertThrows(ArrayIndexOutOfBoundsException.class, () -> Arrays.compare(a, -1, 1, b, 0, 2));
        short[] values = {4, 3, 1, 2, 0};
        Arrays.sort(values, 1, 4);
        assertArrayEquals(new short[] {4, 1, 2, 3, 0}, values);
        assertEquals(2, Arrays.binarySearch(values, 1, 4, (short) 2));
        Arrays.parallelSort(values);
        assertEquals(-6, Arrays.binarySearch(values, (short) 5));
        short[] negative = {-1};
        assertTrue(Arrays.compareUnsigned(negative, a) > 0);
        assertTrue(Arrays.compareUnsigned(negative, 0, 1, a, 0, 1) > 0);
    }

    @Test
    void charRangeAndOrdering() {
        char[] a = {1, 0, 1};
        char[] b = {1, 1, 1};
        assertTrue(Arrays.compare(a, b) < 0);
        assertTrue(Arrays.compare(a, 1, 3, b, 0, 2) < 0);
        assertEquals(1, Arrays.mismatch(a, b));
        assertEquals(0, Arrays.mismatch(a, 1, 3, b, 0, 2));
        assertEquals(-1, Arrays.mismatch(a, 2, 3, b, 0, 1));
        assertEquals(1, Arrays.mismatch(b, 0, 1, b, 0, 2));
        assertTrue(Arrays.equals(a, 0, 1, b, 1, 2));
        assertFalse(Arrays.equals(a, 0, 2, b, 0, 2));
        assertThrows(IllegalArgumentException.class, () -> Arrays.mismatch(a, 2, 1, b, 0, 2));
        assertThrows(ArrayIndexOutOfBoundsException.class, () -> Arrays.compare(a, -1, 1, b, 0, 2));
        char[] values = {4, 3, 1, 2, 0};
        Arrays.sort(values, 1, 4);
        assertArrayEquals(new char[] {4, 1, 2, 3, 0}, values);
        assertEquals(2, Arrays.binarySearch(values, 1, 4, (char) 2));
        Arrays.parallelSort(values);
        assertEquals(-6, Arrays.binarySearch(values, (char) 5));
    }

    @Test
    void intRangeAndOrdering() {
        int[] a = {1, 0, 1};
        int[] b = {1, 1, 1};
        assertTrue(Arrays.compare(a, b) < 0);
        assertTrue(Arrays.compare(a, 1, 3, b, 0, 2) < 0);
        assertEquals(1, Arrays.mismatch(a, b));
        assertEquals(0, Arrays.mismatch(a, 1, 3, b, 0, 2));
        assertEquals(-1, Arrays.mismatch(a, 2, 3, b, 0, 1));
        assertEquals(1, Arrays.mismatch(b, 0, 1, b, 0, 2));
        assertTrue(Arrays.equals(a, 0, 1, b, 1, 2));
        assertFalse(Arrays.equals(a, 0, 2, b, 0, 2));
        assertThrows(IllegalArgumentException.class, () -> Arrays.mismatch(a, 2, 1, b, 0, 2));
        assertThrows(ArrayIndexOutOfBoundsException.class, () -> Arrays.compare(a, -1, 1, b, 0, 2));
        int[] values = {4, 3, 1, 2, 0};
        Arrays.sort(values, 1, 4);
        assertArrayEquals(new int[] {4, 1, 2, 3, 0}, values);
        assertEquals(2, Arrays.binarySearch(values, 1, 4, (int) 2));
        Arrays.parallelSort(values);
        assertEquals(-6, Arrays.binarySearch(values, (int) 5));
        int[] negative = {-1};
        assertTrue(Arrays.compareUnsigned(negative, a) > 0);
        assertTrue(Arrays.compareUnsigned(negative, 0, 1, a, 0, 1) > 0);
    }

    @Test
    void longRangeAndOrdering() {
        long[] a = {1, 0, 1};
        long[] b = {1, 1, 1};
        assertTrue(Arrays.compare(a, b) < 0);
        assertTrue(Arrays.compare(a, 1, 3, b, 0, 2) < 0);
        assertEquals(1, Arrays.mismatch(a, b));
        assertEquals(0, Arrays.mismatch(a, 1, 3, b, 0, 2));
        assertEquals(-1, Arrays.mismatch(a, 2, 3, b, 0, 1));
        assertEquals(1, Arrays.mismatch(b, 0, 1, b, 0, 2));
        assertTrue(Arrays.equals(a, 0, 1, b, 1, 2));
        assertFalse(Arrays.equals(a, 0, 2, b, 0, 2));
        assertThrows(IllegalArgumentException.class, () -> Arrays.mismatch(a, 2, 1, b, 0, 2));
        assertThrows(ArrayIndexOutOfBoundsException.class, () -> Arrays.compare(a, -1, 1, b, 0, 2));
        long[] values = {4, 3, 1, 2, 0};
        Arrays.sort(values, 1, 4);
        assertArrayEquals(new long[] {4, 1, 2, 3, 0}, values);
        assertEquals(2, Arrays.binarySearch(values, 1, 4, (long) 2));
        Arrays.parallelSort(values);
        assertEquals(-6, Arrays.binarySearch(values, (long) 5));
        long[] negative = {-1};
        assertTrue(Arrays.compareUnsigned(negative, a) > 0);
        assertTrue(Arrays.compareUnsigned(negative, 0, 1, a, 0, 1) > 0);
    }

    @Test
    void floatRangeAndOrdering() {
        float[] a = {1, 0, 1};
        float[] b = {1, 1, 1};
        assertTrue(Arrays.compare(a, b) < 0);
        assertTrue(Arrays.compare(a, 1, 3, b, 0, 2) < 0);
        assertEquals(1, Arrays.mismatch(a, b));
        assertEquals(0, Arrays.mismatch(a, 1, 3, b, 0, 2));
        assertEquals(-1, Arrays.mismatch(a, 2, 3, b, 0, 1));
        assertEquals(1, Arrays.mismatch(b, 0, 1, b, 0, 2));
        assertTrue(Arrays.equals(a, 0, 1, b, 1, 2));
        assertFalse(Arrays.equals(a, 0, 2, b, 0, 2));
        assertThrows(IllegalArgumentException.class, () -> Arrays.mismatch(a, 2, 1, b, 0, 2));
        assertThrows(ArrayIndexOutOfBoundsException.class, () -> Arrays.compare(a, -1, 1, b, 0, 2));
        float[] values = {4, 3, 1, 2, 0};
        Arrays.sort(values, 1, 4);
        assertArrayEquals(new float[] {4, 1, 2, 3, 0}, values);
        assertEquals(2, Arrays.binarySearch(values, 1, 4, (float) 2));
        Arrays.parallelSort(values);
        assertEquals(-6, Arrays.binarySearch(values, (float) 5));
    }

    @Test
    void doubleRangeAndOrdering() {
        double[] a = {1, 0, 1};
        double[] b = {1, 1, 1};
        assertTrue(Arrays.compare(a, b) < 0);
        assertTrue(Arrays.compare(a, 1, 3, b, 0, 2) < 0);
        assertEquals(1, Arrays.mismatch(a, b));
        assertEquals(0, Arrays.mismatch(a, 1, 3, b, 0, 2));
        assertEquals(-1, Arrays.mismatch(a, 2, 3, b, 0, 1));
        assertEquals(1, Arrays.mismatch(b, 0, 1, b, 0, 2));
        assertTrue(Arrays.equals(a, 0, 1, b, 1, 2));
        assertFalse(Arrays.equals(a, 0, 2, b, 0, 2));
        assertThrows(IllegalArgumentException.class, () -> Arrays.mismatch(a, 2, 1, b, 0, 2));
        assertThrows(ArrayIndexOutOfBoundsException.class, () -> Arrays.compare(a, -1, 1, b, 0, 2));
        double[] values = {4, 3, 1, 2, 0};
        Arrays.sort(values, 1, 4);
        assertArrayEquals(new double[] {4, 1, 2, 3, 0}, values);
        assertEquals(2, Arrays.binarySearch(values, 1, 4, (double) 2));
        Arrays.parallelSort(values);
        assertEquals(-6, Arrays.binarySearch(values, (double) 5));
    }
}
