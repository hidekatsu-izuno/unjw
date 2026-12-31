// SPDX-License-Identifier: Apache-2.0
package others;

import java.nio.file.*;
import java.time.*;
import java.time.chrono.*;
import java.time.temporal.*;
import java.time.zone.*;
import java.util.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

class TimeProviderTest {
    static class Midnight extends Clock {
        private final ZoneId zone;
        Midnight(ZoneId zone) { super(); this.zone = zone; }
        public ZoneId getZone() { return zone; }
        public Clock withZone(ZoneId other) { return new Midnight(other); }
        public Instant instant() { return Instant.parse("2024-03-01T00:00:00Z"); }
    }

    static class Civil extends AbstractChronology {
        Civil() { super(); }
        public String getId() { return "TestCivil"; }
        public String getCalendarType() { return null; }
        public LocalDate date(int year, int month, int day) { return LocalDate.of(year, month, day); }
        public LocalDate dateYearDay(int year, int day) { return LocalDate.ofYearDay(year, day); }
        public LocalDate dateEpochDay(long day) { return LocalDate.ofEpochDay(day); }
        public LocalDate date(TemporalAccessor temporal) { return LocalDate.from(temporal); }
        public boolean isLeapYear(long year) { return Year.isLeap(year); }
        public int prolepticYear(Era era, int year) { return IsoChronology.INSTANCE.prolepticYear(era, year); }
        public Era eraOf(int value) { return IsoEra.of(value); }
        public List<Era> eras() { return IsoChronology.INSTANCE.eras(); }
        public ValueRange range(ChronoField field) { return IsoChronology.INSTANCE.range(field); }
    }

    @Test void equalChronologiesShareCacheEntriesAndUseTheClockZone() {
        AbstractChronology first = new Civil(), second = new Civil();
        Clock clock = new Midnight(ZoneOffset.UTC);
        assertEquals(first, second);
        assertEquals(first.hashCode(), second.hashCode());
        assertEquals(LocalDate.of(2024, 3, 1), Map.of(first, first.dateNow(clock)).get(second));
        assertEquals(LocalDate.of(2024, 2, 29), second.dateNow(clock.withZone(ZoneOffset.ofHours(-1))));
    }

    public static class Rules extends ZoneRulesProvider {
        private static final String ID = "Others/TestOffset";
        private final ZoneRules rules = ZoneOffset.ofHoursMinutes(5, 45).getRules();
        Rules() { super(); }
        protected Set<String> provideZoneIds() {
            InvocationEvidence.callback();
            return Set.of(ID);
        }
        protected ZoneRules provideRules(String id, boolean caching) {
            InvocationEvidence.callback();
            if (!ID.equals(id)) throw new ZoneRulesException(id);
            return rules;
        }
        protected NavigableMap<String, ZoneRules> provideVersions(String id) {
            InvocationEvidence.callback();
            return new TreeMap<>(Map.of("v1", rules));
        }
        boolean changed() { return super.provideRefresh(); }
        public static void main(String[] args) {
            var provider = new Rules();
            registerProvider(provider);
            var version = getVersions(ID).lastEntry();
            System.out.println(version.getKey() + "=" + version.getValue().getOffset(Instant.EPOCH));
            System.out.println(Instant.EPOCH.atZone(ZoneId.of(ID)));
            System.out.println("changed=" + provider.changed());
        }
    }

    // ZoneRulesProvider has no unregister operation.
    @Test void registeredRulesDriveZoneConversionAndVersionLookup(@TempDir Path dir) throws Exception {
        var lines = IsolatedProvider.run(Rules.class, dir);
        assertTrue(lines.contains("v1=+05:45"));
        assertTrue(lines.contains("1970-01-01T05:45+05:45[Others/TestOffset]"));
        assertTrue(lines.contains("changed=false"));
    }

    static class Fixed extends TimeZone {
        private int offset;
        Fixed(int offset) { super(); setRawOffset(offset); }
        public int getRawOffset() { return offset; }
        public void setRawOffset(int value) { offset = value; }
        public int getOffset(int era, int y, int m, int d, int weekday, int ms) { return offset; }
        public boolean useDaylightTime() { return false; }
        public boolean inDaylightTime(Date date) { return false; }
    }

    // Only the date fields are needed to exercise the two directions of Calendar's lazy conversion.
    static class Dates extends Calendar {
        Dates() { super(); }
        Dates(TimeZone zone, Locale locale) { super(zone, locale); }
        protected void computeTime() {
            InvocationEvidence.callback();
            time = LocalDate.of(internalGet(YEAR), internalGet(MONTH) + 1, internalGet(DATE))
                    .toEpochDay() * 86400000L - getTimeZone().getRawOffset();
        }
        protected void computeFields() {
            InvocationEvidence.callback();
            LocalDate day = LocalDate.ofEpochDay(Math.floorDiv(time + getTimeZone().getRawOffset(), 86400000L));
            fields[YEAR] = day.getYear();
            fields[MONTH] = day.getMonthValue() - 1;
            fields[DATE] = day.getDayOfMonth();
            isSet[YEAR] = isSet[MONTH] = isSet[DATE] = true;
        }
        public void add(int field, int amount) { throw new UnsupportedOperationException(); }
        public void roll(int field, boolean up) { throw new UnsupportedOperationException(); }
        public int getMinimum(int field) { return new GregorianCalendar().getMinimum(field); }
        public int getMaximum(int field) { return new GregorianCalendar().getMaximum(field); }
        public int getGreatestMinimum(int field) { return getMinimum(field); }
        public int getLeastMaximum(int field) { return new GregorianCalendar().getLeastMaximum(field); }
    }

    @Test void cloningAndChangingZoneRecomputesFieldsWithoutChangingTheInstant() {
        TimeZone east = new Fixed(3600000);
        Calendar dates = new Dates(east, Locale.US);
        dates.set(1970, Calendar.JANUARY, 1);
        assertEquals(-3600000L, dates.getTimeInMillis());
        Calendar copy = (Calendar) dates.clone();
        copy.setTimeZone(new Fixed(0));
        assertEquals(1969, copy.get(Calendar.YEAR));
        assertEquals(31, copy.get(Calendar.DATE));
        assertEquals(1, dates.get(Calendar.DATE));
        Calendar other = new Dates();
        other.setTimeZone(east);
        other.setTimeInMillis(-3600001L);
        assertEquals(31, other.get(Calendar.DATE));
        assertEquals(3600000, east.getOffset(-3600001L));
    }
}
