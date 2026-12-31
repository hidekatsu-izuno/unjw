// SPDX-License-Identifier: Apache-2.0

package others;

import java.time.*;
import java.time.chrono.*;
import java.time.format.ResolverStyle;
import java.time.temporal.*;
import java.time.zone.ZoneOffsetTransition;
import java.util.*;
import org.junit.jupiter.api.Test;
import static java.time.temporal.ChronoField.*;
import static org.junit.jupiter.api.Assertions.*;

class CalendarBoundaryTest {
    private final LocalDate leap = LocalDate.of(2024, 2, 29);

    @Test
    void temporalRangesUseActualMonthAndOffsetLimits() {
        assertEquals(ValueRange.of(1, 7), DayOfWeek.SUNDAY.range(DAY_OF_WEEK));
        assertEquals(7, DayOfWeek.SUNDAY.get(DAY_OF_WEEK));
        assertEquals(ValueRange.of(1, 12), Month.FEBRUARY.range(MONTH_OF_YEAR));
        assertEquals(29, MonthDay.from(leap).range(DAY_OF_MONTH).getMaximum());
        assertEquals(29, leap.atStartOfDay().range(DAY_OF_MONTH).getMaximum());
        assertTrue(leap.atStartOfDay().isEqual(leap.atTime(0, 0)));
        var zone = ZoneOffset.ofHours(9);
        assertTrue(zone.isSupported(OFFSET_SECONDS));
        assertFalse(zone.isSupported(HOUR_OF_DAY));
        assertEquals(ValueRange.of(-64800, 64800), zone.range(OFFSET_SECONDS));
        ZonedDateTime midnight = leap.atStartOfDay(zone);
        assertEquals(29, midnight.range(DAY_OF_MONTH).getMaximum());
        OffsetDateTime offset = midnight.toOffsetDateTime();
        assertEquals(366, offset.range(DAY_OF_YEAR).getMaximum());
        assertEquals(28, offset.plus(1, ChronoUnit.YEARS).getDayOfMonth());
        assertEquals(28, offset.minus(1, ChronoUnit.YEARS).getDayOfMonth());
        assertEquals(IsoChronology.INSTANCE, Period.ofDays(1).getChronology());
    }

    @Test
    void missingDayResolutionDependsOnResolverStyle() {
        AbstractChronology calendar = IsoChronology.INSTANCE;
        Map<TemporalField, Long> fields = Map.of(YEAR, 2023L, MONTH_OF_YEAR, 2L, DAY_OF_MONTH, 29L);
        assertThrows(DateTimeException.class,
                () -> calendar.resolveDate(new HashMap<>(fields), ResolverStyle.STRICT));
        assertEquals(LocalDate.of(2023, 2, 28), calendar.resolveDate(new HashMap<>(fields), ResolverStyle.SMART));
        assertEquals(LocalDate.of(2023, 3, 1), calendar.resolveDate(new HashMap<>(fields), ResolverStyle.LENIENT));
        assertEquals("ISO", calendar.toString());
        assertEquals("ISO", IsoChronology.INSTANCE.getId());
        assertEquals("iso8601", IsoChronology.INSTANCE.getCalendarType());
        assertTrue(IsoChronology.INSTANCE.isIsoBased());
    }

    @Test
    void calendarsPreserveEpochDayAcrossLocalYearBoundaries() {
        var japanese = JapaneseChronology.INSTANCE;
        assertEquals("Japanese", japanese.getId());
        assertEquals("japanese", japanese.getCalendarType());
        assertTrue(japanese.isIsoBased());
        JapaneseDate start = JapaneseDate.from(LocalDate.of(2019, 5, 1));
        assertSame(japanese, start.getChronology());
        assertEquals(JapaneseEra.REIWA, start.getEra());
        assertEquals(JapaneseEra.HEISEI, start.minus(japanese.period(0, 0, 1)).getEra());
        var time = leap.atTime(23, 59);
        var utc = time.atZone(ZoneOffset.UTC);
        assertEquals(leap.toEpochDay(), japanese.localDateTime(time).toLocalDate().toEpochDay());
        assertEquals(utc.toInstant(), japanese.zonedDateTime(utc).toInstant());
        var minguo = MinguoChronology.INSTANCE;
        assertTrue(minguo.isIsoBased());
        assertEquals("Minguo", minguo.getId());
        assertEquals("roc", minguo.getCalendarType());
        assertEquals(12, minguo.range(MONTH_OF_YEAR).getMaximum());
        var roc = minguo.dateEpochDay(leap.toEpochDay());
        assertEquals(minguo.dateYearDay(113, 60), roc);
        assertEquals(29, roc.range(DAY_OF_MONTH).getMaximum());
        assertEquals(28, roc.minus(minguo.period(0, 0, 1)).get(DAY_OF_MONTH));
        var buddhist = ThaiBuddhistChronology.INSTANCE;
        assertTrue(buddhist.isIsoBased());
        assertEquals("buddhist", buddhist.getCalendarType());
        var thai = buddhist.dateEpochDay(leap.toEpochDay());
        assertEquals(buddhist.dateYearDay(2567, 60), thai);
        assertEquals(29, thai.range(DAY_OF_MONTH).getMaximum());
        assertEquals(1, thai.plus(buddhist.period(0, 0, 1)).get(DAY_OF_MONTH));
        assertEquals(thai, buddhist.localDateTime(time).toLocalDate());
        assertEquals(buddhist.zonedDateTime(utc.toInstant(), ZoneOffset.UTC), buddhist.zonedDateTime(utc));
        var hijrah = HijrahChronology.INSTANCE;
        assertEquals("Hijrah-umalqura", hijrah.getId());
        assertEquals("islamic-umalqura", hijrah.getCalendarType());
        assertEquals(leap.toEpochDay() - 1, HijrahDate.from(leap).minus(hijrah.period(0, 0, 1)).toEpochDay());
    }

    @Test
    void validationAndZoneTransitionsUseExactBoundaries() {
        assertEquals(23, HOUR_OF_DAY.checkValidValue(23));
        assertThrows(DateTimeException.class, () -> HOUR_OF_DAY.checkValidIntValue(24));
        assertThrows(DateTimeException.class, () -> ValueRange.of(1, 12).checkValidValue(13, MONTH_OF_YEAR));
        TemporalUnit days = ChronoUnit.DAYS;
        assertTrue(days.isDateBased());
        assertFalse(days.isTimeBased());
        assertEquals("Days", ChronoUnit.DAYS.toString());
        assertTrue(WeekFields.ISO.toString().contains("MONDAY"));
        LocalDateTime before = leap.atTime(1, 0);
        ZoneOffsetTransition gap = ZoneOffsetTransition.of(before, ZoneOffset.ofHours(1), ZoneOffset.ofHours(2));
        assertEquals(leap.atStartOfDay().toEpochSecond(ZoneOffset.UTC), gap.toEpochSecond());
    }

    @Test
    void rollingMonthWrapsWithoutChangingTheYear() {
        var calendar = new GregorianCalendar(TimeZone.getTimeZone("UTC"), Locale.ROOT);
        calendar.clear();
        calendar.set(2023, Calendar.DECEMBER, 1);
        calendar.roll(Calendar.MONTH, true);
        assertEquals(Calendar.JANUARY, calendar.get(Calendar.MONTH));
        assertEquals(2023, calendar.get(Calendar.YEAR));
        calendar.roll(Calendar.MONTH, -1);
        assertEquals(Calendar.DECEMBER, calendar.get(Calendar.MONTH));
        assertEquals(calendar.hashCode(), ((GregorianCalendar) calendar.clone()).hashCode());
        Calendar iso = calendar;
        iso.setFirstDayOfWeek(Calendar.MONDAY);
        iso.setMinimalDaysInFirstWeek(4);
        iso.setWeekDate(2020, 53, Calendar.FRIDAY);
        assertEquals(2021, iso.get(Calendar.YEAR));
        assertEquals(1, iso.get(Calendar.DAY_OF_YEAR));
    }
}
