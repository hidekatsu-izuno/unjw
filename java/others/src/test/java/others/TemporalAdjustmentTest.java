// SPDX-License-Identifier: Apache-2.0

package others;

import java.time.Instant;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.LocalTime;
import java.time.OffsetDateTime;
import java.time.temporal.ChronoField;
import java.time.temporal.UnsupportedTemporalTypeException;
import java.time.temporal.ValueRange;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

class TemporalAdjustmentTest {
    private static final LocalDate LEAP = LocalDate.of(2024, 2, 29);

    @Test
    void adjustmentKeepsTimeAndOffset() {
        OffsetDateTime source = OffsetDateTime.parse("2023-03-01T23:59:58.123456789+05:30");
        assertEquals(OffsetDateTime.parse("2024-02-29T23:59:58.123456789+05:30"), LEAP.adjustInto(source));
        assertEquals(LocalDateTime.of(LEAP, source.toLocalTime()), LEAP.adjustInto(source.toLocalDateTime()));
        assertEquals(LocalDate.of(2023, 3, 1), source.toLocalDate());
    }

    @Test
    void adjustmentRequiresDateFields() {
        assertThrows(UnsupportedTemporalTypeException.class, () -> LEAP.adjustInto(LocalTime.NOON));
        assertThrows(NullPointerException.class, () -> LEAP.adjustInto(null));
    }

    @Test
    void instantRangeRejectsCalendarFields() {
        Instant instant = Instant.ofEpochSecond(-1, 1);
        assertEquals(ValueRange.of(0, 999_999_999), instant.range(ChronoField.NANO_OF_SECOND));
        assertEquals(ValueRange.of(0, 999), instant.range(ChronoField.MILLI_OF_SECOND));
        assertThrows(UnsupportedTemporalTypeException.class, () -> instant.range(ChronoField.DAY_OF_MONTH));
    }
}
