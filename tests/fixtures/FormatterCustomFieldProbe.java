import java.time.*;
import java.time.format.*;
import java.time.temporal.*;
import java.util.*;

public class FormatterCustomFieldProbe {
    static class Digit implements TemporalField {
        final int offset;
        Digit(int offset) { this.offset = offset; }
        public TemporalUnit getBaseUnit() { return ChronoUnit.DAYS; }
        public TemporalUnit getRangeUnit() { return ChronoUnit.FOREVER; }
        public boolean isDateBased() { return false; }
        public boolean isTimeBased() { return false; }
        public ValueRange range() { return ValueRange.of(-10, 89); }
        public ValueRange rangeRefinedBy(TemporalAccessor t) { return range(); }
        public boolean isSupportedBy(TemporalAccessor t) { return t.isSupported(ChronoField.DAY_OF_MONTH); }
        public long getFrom(TemporalAccessor t) { return t.getLong(ChronoField.DAY_OF_MONTH) + offset; }
        public <R extends Temporal> R adjustInto(R t, long value) { throw new UnsupportedOperationException(); }
        public String toString() { return "Digit" + offset; }
    }
    static final Digit A = new Digit(3);
    static final Digit B = new Digit(-7);
    static final LocalDate DATE = LocalDate.of(2024, 2, 4);
    static void roundTrip(DateTimeFormatter fmt, Digit... fields) {
        String value = fmt.format(DATE);
        TemporalAccessor parsed = fmt.parse(value);
        System.out.println(value);
        for (Digit field : fields) {
            System.out.println(parsed.isSupported(field) + " " + parsed.getLong(field)
                + " " + parsed.get(field) + " " + parsed.range(field));
        }
    }
    static void invalid(DateTimeFormatter fmt, String input) {
        try { fmt.parse(input); System.out.println("accepted"); }
        catch (DateTimeParseException ex) {
            System.out.println("rejected " + ex.getErrorIndex() + " " + (ex.getCause() != null));
        }
    }
    static class RelativeDay extends Digit {
        RelativeDay() { super(0); }
        public TemporalAccessor resolve(Map<TemporalField, Long> values, TemporalAccessor partial, ResolverStyle style) {
            Long day = values.remove(this);
            if (day == null) return null;
            System.out.println("resolve " + style + " " + day);
            return LocalDate.of(2024, 2, day.intValue());
        }
    }
    static class FillDate extends Digit {
        FillDate() { super(0); }
        public TemporalAccessor resolve(Map<TemporalField, Long> values, TemporalAccessor partial, ResolverStyle style) {
            long day = values.remove(this);
            System.out.println("fill " + values.get(ChronoField.YEAR) + " " + style);
            values.put(ChronoField.MONTH_OF_YEAR, 2L);
            values.put(ChronoField.DAY_OF_MONTH, day);
            return null;
        }
    }
    static class FillTime extends Digit {
        FillTime() { super(0); }
        public TemporalAccessor resolve(Map<TemporalField, Long> values, TemporalAccessor partial, ResolverStyle style) {
            return LocalTime.of(values.remove(this).intValue(), 15);
        }
    }
    static class FillZone extends Digit {
        FillZone() { super(0); }
        public TemporalAccessor resolve(Map<TemporalField, Long> values, TemporalAccessor partial, ResolverStyle style) {
            return DATE.atTime(values.remove(this).intValue(), 15).atZone(ZoneId.of("Asia/Tokyo"));
        }
    }
    static class Cycle extends Digit {
        Cycle() { super(0); }
        public TemporalAccessor resolve(Map<TemporalField, Long> values, TemporalAccessor partial, ResolverStyle style) {
            return DATE;
        }
    }
    static class Trace extends Digit {
        Trace(int offset) { super(offset); }
        public long getFrom(TemporalAccessor t) {
            System.out.println("read " + offset);
            return super.getFrom(t);
        }
        public String toString() { return "field-" + offset; }
    }
    static void print(DateTimeFormatterBuilder builder) {
        try { System.out.println(builder.toFormatter(Locale.US).format(DATE)); }
        catch (DateTimeException ex) { System.out.println(ex.getMessage()); }
    }
    static void order() {
        Trace next = new Trace(1);
        print(new DateTimeFormatterBuilder().appendLiteral('x').optionalStart()
            .appendPattern("HH").appendValue(next).optionalEnd().appendValue(new Trace(2)));
        print(new DateTimeFormatterBuilder().optionalStart().appendLiteral('[').optionalStart()
            .appendValue(new Digit(0) {
                public boolean isSupportedBy(TemporalAccessor t) { return false; }
                public long getFrom(TemporalAccessor t) { throw new UnsupportedTemporalTypeException("missing"); }
            }).appendValue(next).optionalEnd().appendValue(new Trace(3)).appendLiteral(']').optionalEnd());
        print(new DateTimeFormatterBuilder().appendValue(new Trace(8), 1).appendValue(next));
        print(new DateTimeFormatterBuilder().appendValue(new Trace(-16), 1).appendValue(next));
        print(new DateTimeFormatterBuilder().appendValue(new Trace(-6), 2).appendValue(next));
        print(new DateTimeFormatterBuilder().appendFraction(new Trace(100), 1, 2, true).appendValue(next));
    }
    public static void main(String[] args) {
        invalid(new DateTimeFormatterBuilder().appendValue(new RelativeDay()).toFormatter()
                .withChronology(java.time.chrono.MinguoChronology.INSTANCE), "2");
        for (ChronoField field : new ChronoField[]{ChronoField.ALIGNED_DAY_OF_WEEK_IN_YEAR, ChronoField.DAY_OF_WEEK}) {
            DateTimeFormatter week = new DateTimeFormatterBuilder().appendValue(ChronoField.YEAR)
                    .appendLiteral('/').appendValue(ChronoField.ALIGNED_WEEK_OF_YEAR)
                    .appendLiteral('/').appendValue(field).toFormatter(Locale.US);
            System.out.println(LocalDate.parse("2012/5/3", week));
        }
        DateTimeFormatter month = new DateTimeFormatterBuilder().appendValue(ChronoField.PROLEPTIC_MONTH)
                .appendLiteral('/').appendValue(ChronoField.DAY_OF_MONTH).toFormatter(Locale.US);
        System.out.println(LocalDate.parse("-1/25", month));
        order();
        DateTimeFormatterBuilder b = new DateTimeFormatterBuilder().appendValue(A, 3);
        DateTimeFormatter fixed = b.toFormatter();
        b.appendLiteral('/').appendValue(B);
        roundTrip(fixed, A);
        roundTrip(b.toFormatter(Locale.UK), A, B);
        roundTrip(new DateTimeFormatterBuilder().appendText(A).appendLiteral(':')
            .appendText(B, TextStyle.SHORT).toFormatter(), A, B);
        Map<Long,String> names = new LinkedHashMap<>();
        names.put(7L, "seven");
        names.put(5L, "se");
        DateTimeFormatter mapped = new DateTimeFormatterBuilder().parseCaseInsensitive()
            .appendText(A, names).toFormatter(Locale.US);
        names.clear();
        roundTrip(mapped, A);
        System.out.println(mapped.parse("SEVEN").getLong(A));
        DateTimeFormatter mixed = new DateTimeFormatterBuilder().appendValue(B)
            .appendLiteral('|').appendPattern("uuuu-MM-dd").appendLiteral('|').append(mapped)
            .toFormatter().withLocale(Locale.US).withResolverStyle(ResolverStyle.STRICT);
        roundTrip(mixed, B, A);
        TemporalAccessor t = mixed.parse("-3|2024-03-04|seven");
        System.out.println(t.getLong(A) + " " + t.getLong(B) + " " + LocalDate.from(t));
        roundTrip(new DateTimeFormatterBuilder().appendFraction(A, 1, 2, true)
            .appendLiteral(' ').appendFraction(B, 2, 2, false).toFormatter(), A, B);
        for (int offset : new int[] {-15, -14, 85, 86}) {
            DateTimeFormatter fraction = new DateTimeFormatterBuilder()
                .appendFraction(new Digit(offset), 2, 2, true).toFormatter(Locale.US);
            try { System.out.println(fraction.format(DATE)); }
            catch (DateTimeException ex) { System.out.println(ex.getClass().getName()); }
        }
        DateTimeFormatterBuilder bad = new DateTimeFormatterBuilder().appendPattern("uuuu/");
        try { bad.appendValue(A, 0); } catch (IllegalArgumentException ex) { System.out.println(ex.getMessage()); }
        roundTrip(bad.appendValue(B).toFormatter(), B);
        invalid(mixed, "-5|2024-03-01|seven");
        DateTimeFormatter repeat = new DateTimeFormatterBuilder().appendValue(A, 2).appendLiteral('/')
            .appendValue(A, 2).toFormatter();
        invalid(repeat, "12/13");
        System.out.println(repeat.parse("07/07").getLong(A));
        DateTimeFormatter opt = new DateTimeFormatterBuilder().appendLiteral('x').appendOptional(fixed).toFormatter();
        System.out.println(opt.format(LocalTime.NOON));
        System.out.println(opt.parse("x").isSupported(A));
        System.out.println(opt.parse("x007").getLong(A));
        DateTimeFormatter resolve = new DateTimeFormatterBuilder().appendValue(new RelativeDay())
            .toFormatter().withResolverStyle(ResolverStyle.STRICT);
        System.out.println(LocalDate.from(resolve.parse("29")));
        invalid(resolve,"30");
        DateTimeFormatter fill = new DateTimeFormatterBuilder().appendPattern("uuuu/")
            .appendValue(new FillDate()).toFormatter().withResolverStyle(ResolverStyle.STRICT);
        System.out.println(LocalDate.from(fill.parse("2024/29")));
        System.out.println(LocalDate.parse("2024/28", fill));
        invalid(fill, "2023/29");
        System.out.println(LocalDate.from(fill.withResolverStyle(ResolverStyle.LENIENT).parse("2023/29")));
        DateTimeFormatter clock = new DateTimeFormatterBuilder().appendValue(new FillTime()).toFormatter();
        System.out.println(LocalTime.from(clock.parse("13")));
        DateTimeFormatter zoned = new DateTimeFormatterBuilder().appendValue(new FillZone()).toFormatter();
        TemporalAccessor parsed = zoned.parse("14");
        System.out.println(ZoneId.from(parsed) + " " + Instant.from(parsed));
        invalid(zoned.withZone(ZoneId.of("Europe/Paris")), "14");
        invalid(new DateTimeFormatterBuilder().appendValue(new Cycle()).toFormatter(), "4");
        System.out.println(fixed.parse("018", a -> Long.valueOf(a.getLong(A))).longValue());
    }
}
