// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.Objects;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class IndexGuardTest {
    @Test
    void endpointIsValidOnlyForAnEmptySlice() {
        assertEquals(2, Objects.checkIndex(2, 3));
        assertEquals(3, Objects.checkFromToIndex(3, 3, 3));
        assertEquals(3, Objects.checkFromIndexSize(3, 0, 3));
        assertThrows(IndexOutOfBoundsException.class, () -> Objects.checkIndex(3, 3));
        assertThrows(IndexOutOfBoundsException.class, () -> Objects.checkFromToIndex(2, 1, 3));
        assertThrows(IndexOutOfBoundsException.class, () -> Objects.checkFromIndexSize(1, Integer.MAX_VALUE, 3));
    }

    @Test
    void longRangesNeverWrapIntoValidBounds() {
        long end = Long.MAX_VALUE;
        assertEquals(end - 1, Objects.checkIndex(end - 1, end));
        assertEquals(end, Objects.checkFromToIndex(end, end, end));
        assertEquals(end - 1, Objects.checkFromIndexSize(end - 1, 1, end));
        assertThrows(IndexOutOfBoundsException.class, () -> Objects.checkIndex(-1L, end));
        assertThrows(IndexOutOfBoundsException.class, () -> Objects.checkFromToIndex(0L, end, -1L));
        assertThrows(IndexOutOfBoundsException.class, () -> Objects.checkFromIndexSize(end - 1, 2L, end));
    }

    @Test
    void identicalReferencesBypassComparator() {
        Object value = new Object();
        assertEquals(0, Objects.compare(value, value, (a, b) -> { throw new AssertionError(); }));
        assertEquals("null", Objects.toString(null));
        assertEquals("missing", Objects.toString(null, "missing"));
    }
}
