// SPDX-License-Identifier: Apache-2.0
package others;

import java.sql.*;
import java.util.ArrayList;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class JdbcFailureStateTest {
    @Test void iterationPreservesExceptionAndCauseOrderAcrossAppends() {
        var first = new IllegalArgumentException("bad argument");
        var last = new IllegalStateException("closed");
        var a = new SQLException("a", first);
        var b = new SQLTransientException("b");
        var c = new SQLNonTransientException("c", last);
        a.setNextException(b);
        a.setNextException(c);
        assertSame(b, a.getNextException());
        assertSame(c, b.getNextException());
        var seen = new ArrayList<Throwable>();
        for (Throwable t : a) seen.add(t);
        assertArrayEquals(new Throwable[]{a, first, b, c, last}, seen.toArray());
        var exhausted = c.iterator();
        assertSame(c, exhausted.next());
        assertSame(last, exhausted.next());
        assertFalse(exhausted.hasNext());
        assertThrows(java.util.NoSuchElementException.class, exhausted::next);
    }

    @Test void largeBatchRetainsCountsAndSentinelsAcrossDefensiveCopies() {
        long big = Integer.MAX_VALUE + 17L;
        long[] input = {big, Statement.SUCCESS_NO_INFO, Statement.EXECUTE_FAILED};
        var cause = new SQLException("bad row");
        var failure = new BatchUpdateException("batch", "23000", 19, input, cause);
        input[0] = 0;
        failure.getLargeUpdateCounts()[1] = 0;
        failure.getUpdateCounts()[2] = 0;
        assertArrayEquals(new long[]{big, -2, -3}, failure.getLargeUpdateCounts());
        assertArrayEquals(new int[]{(int) big, -2, -3}, failure.getUpdateCounts());
        assertSame(cause, failure.getCause());
        assertEquals("23000", failure.getSQLState());
        assertEquals(19, failure.getErrorCode());
    }

    @Test void absentBatchCountsRemainDistinctFromEmptyCounts() {
        var absent = new BatchUpdateException((int[]) null);
        assertNull(absent.getUpdateCounts());
        assertNull(absent.getLargeUpdateCounts());
        var empty = new BatchUpdateException(new int[0]);
        assertArrayEquals(new int[0], empty.getUpdateCounts());
        assertArrayEquals(new long[0], empty.getLargeUpdateCounts());
    }
}
