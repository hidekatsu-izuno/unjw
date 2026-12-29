import java.time.*;
import java.time.chrono.*;
import java.time.temporal.*;

public class ChronoArithmeticProbe {
    static final class Date implements ChronoLocalDate {
        final LocalDate value;
        Date(LocalDate value) { this.value = value; }
        public Chronology getChronology() { return IsoChronology.INSTANCE; }
        public int lengthOfMonth() { return value.lengthOfMonth(); }
        public long getLong(TemporalField f) { return value.getLong(f); }
        public ChronoPeriod until(ChronoLocalDate d) { throw new AssertionError(); }
        public long until(Temporal t, TemporalUnit u) { throw new AssertionError(); }
        public Date plus(long n, TemporalUnit u) {
            System.out.print("add(" + n + "," + u + ") ");
            return n == 0 ? this : new Date(value.plus(n,u));
        }
        public Date with(TemporalField f, long n) {
            return new Date(value.with(f,n));
        }
        public String toString() { return "Date:" + value; }
    }

    static class Shift implements TemporalUnit {
        public Duration getDuration() { return Duration.ofHours(3); }
        public boolean isDurationEstimated() { return false; }
        public boolean isDateBased() { return false; }
        public boolean isTimeBased() { return true; }
        public boolean isSupportedBy(Temporal obj) { return true; }
        @SuppressWarnings("unchecked")
        public <R extends Temporal> R addTo(R t, long n) {
            return (R)t.plus(n * 3, ChronoUnit.HOURS);
        }
        public long between(Temporal a, Temporal b) { throw new AssertionError(); }
    }

    static final class WrongType extends Shift {
        @SuppressWarnings("unchecked")
        public <R extends Temporal> R addTo(R t, long n) {
            return (R) LocalDateTime.of(2024,1,1,0,0);
        }
    }

    static final class ThreeHourBlock implements TemporalField {
        public TemporalUnit getBaseUnit() { return new Shift(); }
        public TemporalUnit getRangeUnit() { return ChronoUnit.DAYS; }
        public ValueRange range() { return ValueRange.of(0,7); }
        public ValueRange rangeRefinedBy(TemporalAccessor t) { return range(); }
        public boolean isDateBased() { return false; }
        public boolean isTimeBased() { return true; }
        public boolean isSupportedBy(TemporalAccessor t) { return true; }
        public long getFrom(TemporalAccessor t) { return t.getLong(ChronoField.HOUR_OF_DAY) / 3; }
        @SuppressWarnings("unchecked")
        public <R extends Temporal> R adjustInto(R t, long n) {
            return (R)t.with(ChronoField.HOUR_OF_DAY,n * 3);
        }
    }

    public static void main(String[] args) {
        ChronoLocalDate iso = LocalDate.of(2024, 1, 31);
        TemporalUnit foreign = new Shift() {
            @Override @SuppressWarnings("unchecked")
            public <R extends Temporal> R addTo(R t, long n) {
                return (R) JapaneseDate.from(iso);
            }
        };
        try { iso.plus(1, foreign); throw new AssertionError(); }
        catch (ClassCastException expected) { System.out.println("plus rejected foreign date"); }
        for (long amount : new long[]{1, Long.MIN_VALUE}) {
            try { iso.minus(amount, foreign); throw new AssertionError(); }
            catch (ClassCastException expected) { System.out.println("minus rejected foreign date"); }
        }
        ChronoLocalDate date = new Date(LocalDate.of(2024,1,31));
        ChronoLocalDateTime<?> t = date.atTime(LocalTime.of(23,59,59,999999999));
        for (ChronoUnit u : new ChronoUnit[]{ChronoUnit.NANOS, ChronoUnit.MICROS, ChronoUnit.MILLIS,
                ChronoUnit.SECONDS, ChronoUnit.MINUTES, ChronoUnit.HOURS, ChronoUnit.HALF_DAYS,
                ChronoUnit.DAYS, ChronoUnit.WEEKS, ChronoUnit.MONTHS, ChronoUnit.YEARS}) {
            System.out.println(u + " " + t.plus(1,u));
            System.out.println(t.minus(257,u));
            System.out.println(t.plus(0,u) == t);
        }
        System.out.println(t.minus(Long.MIN_VALUE, ChronoUnit.NANOS));
        System.out.println(t.plus(Long.MIN_VALUE, ChronoUnit.MICROS));
        System.out.println(t.plus(-86400001, ChronoUnit.MILLIS));
        System.out.println(t.plus(256, ChronoUnit.HALF_DAYS));
        System.out.println(t.with(ChronoField.MONTH_OF_YEAR,2));
        System.out.println(t.with(ChronoField.NANO_OF_DAY,0));
        System.out.println(t.with(new ThreeHourBlock(),2));
        System.out.println(t.plus(2,new Shift()));
        System.out.println(t.minus(2,new Shift()));
        System.out.println(date.minus(3, ChronoUnit.DAYS));
        Temporal erased = t;
        System.out.println(erased.plus(4,ChronoUnit.DAYS).minus(1,ChronoUnit.HOURS));
        System.out.println(erased.with(ChronoField.DAY_OF_MONTH, 29));
        System.out.println(t.plus(Duration.ofSeconds(3)));
        System.out.println(t.minus(Period.ofDays(1)));
        try { t.plus(1, new WrongType()); }
        catch (ClassCastException e) { System.out.println(e.getClass().getName()); }
        try { t.plus(1, ChronoUnit.FOREVER); }
        catch (DateTimeException e) { System.out.println(e); }
        try { t.with(ChronoField.HOUR_OF_DAY, 24); }
        catch (DateTimeException e) { System.out.println(e); }
    }
}
