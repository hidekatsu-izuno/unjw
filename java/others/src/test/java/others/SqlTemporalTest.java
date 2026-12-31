// SPDX-License-Identifier: Apache-2.0

package others;

import java.sql.Date;
import java.sql.Time;
import java.sql.Timestamp;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
class SqlTemporalTest {
    @Test
    void dateRejectsClockOperations() {
        Date date = new Date(124, 1, 29);
        assertEquals("2024-02-29", date.toString());
        assertThrows(IllegalArgumentException.class, date::getHours);
        assertThrows(IllegalArgumentException.class, date::getMinutes);
        assertThrows(IllegalArgumentException.class, date::getSeconds);
        assertThrows(IllegalArgumentException.class, () -> date.setHours(0));
        assertThrows(IllegalArgumentException.class, () -> date.setMinutes(0));
        assertThrows(IllegalArgumentException.class, () -> date.setSeconds(0));
    }

    @Test
    void timeRejectsCalendarOperations() {
        Time time = new Time(1, 2, 3);
        assertEquals("01:02:03", time.toString());
        time.setTime(Time.valueOf("23:59:59").getTime());
        assertEquals("23:59:59", time.toString());
        assertThrows(IllegalArgumentException.class, time::getMonth);
        assertThrows(IllegalArgumentException.class, time::getDay);
        assertThrows(IllegalArgumentException.class, time::getDate);
        assertThrows(IllegalArgumentException.class, () -> time.setYear(124));
        assertThrows(IllegalArgumentException.class, () -> time.setMonth(1));
        assertThrows(IllegalArgumentException.class, () -> time.setDate(29));
        assertThrows(UnsupportedOperationException.class, time::toInstant);
    }

    @Test
    void timestampHandlesNegativeMillisecondsAndNanosecondOrdering() {
        Timestamp stamp = new Timestamp(124, 1, 29, 1, 2, 3, 10);
        assertEquals("2024-02-29 01:02:03.00000001", stamp.toString());
        stamp.setTime(-1);
        assertEquals(-1L, stamp.getTime());
        assertEquals(999_000_000, stamp.getNanos());
        Timestamp later = new Timestamp(-1);
        later.setNanos(999_000_001);
        assertTrue(stamp.before(later));
        assertTrue(stamp.compareTo((java.util.Date) later) < 0);
    }
}
