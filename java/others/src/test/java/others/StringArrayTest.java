// SPDX-License-Identifier: Apache-2.0

package others;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.CsvSource;

import static org.junit.jupiter.api.Assertions.*;

class StringArrayTest {
    @Test
    void copiesAreIndependentOfLaterWrites() {
        char[] data = "a\0日本".toCharArray();
        String full = String.valueOf(data);
        String copy = String.copyValueOf(data);
        String tail = String.valueOf(data, 1, 3);
        data[2] = 'X';
        assertEquals("a\0日本", full);
        assertEquals(full, copy);
        assertEquals("\0日本", tail);
        assertEquals("", String.valueOf(data, data.length, 0));
    }

    @Test
    void offsetsCountUtf16Units() {
        char[] data = "x😀y".toCharArray();
        assertEquals("😀", String.valueOf(data, 1, 2));
        assertEquals("\uDE00", String.copyValueOf(data, 2, 1));
    }

    @ParameterizedTest
    @CsvSource({"-1,0", "0,-1", "3,1", "4,0", "1,2147483647", "2147483647,1"})
    void rejectsInvalidSlices(int offset, int length) {
        char[] data = {'a', 'b', 'c'};
        assertThrows(IndexOutOfBoundsException.class, () -> String.valueOf(data, offset, length));
        assertThrows(IndexOutOfBoundsException.class, () -> String.copyValueOf(data, offset, length));
    }

    @Test
    void nullArraysAreNotObjectConversions() {
        assertThrows(NullPointerException.class, () -> String.valueOf((char[]) null));
        assertThrows(NullPointerException.class, () -> String.copyValueOf(null));
    }

    @Test
    void stringBufferComparisonUsesCurrentContent() {
        StringBuffer buffer = new StringBuffer("abc");
        assertTrue("abc".contentEquals(buffer));
        buffer.setCharAt(1, 'B');
        assertFalse("abc".contentEquals(buffer));
        assertTrue("aBc".contentEquals(buffer));
        assertFalse("aB".contentEquals(buffer));
    }
}
