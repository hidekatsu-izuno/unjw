import java.text.ParsePosition;
import java.time.*;
import java.time.chrono.*;
import java.time.format.*;
import java.time.temporal.*;
import java.util.Locale;

public class ReducedDateParseProbe {
    static void read(DateTimeFormatter format, String input, ChronoField field) {
        ParsePosition p = new ParsePosition(0);
        TemporalAccessor result = format.parseUnresolved(input, p);
        System.out.println(input + "/" + p + "/" + (result == null ? "invalid" : result.getLong(field)));
    }
    public static void main(String[] args) {
        DateTimeFormatter reduced = new DateTimeFormatterBuilder().parseLenient()
                .appendValueReduced(ChronoField.YEAR, 2, 4, -2010).toFormatter(Locale.US);
        for (String input : new String[]{"05", "+05", "-05", "99", "01", "123"}) {
            read(reduced, input, ChronoField.YEAR);
        }
        TemporalAccessor year = new TemporalAccessor() {
            public boolean isSupported(TemporalField field) { return field == ChronoField.YEAR; }
            public long getLong(TemporalField field) {
                if (!isSupported(field)) throw new UnsupportedTemporalTypeException(field.toString());
                return 2025;
            }
        };
        System.out.println(new DateTimeFormatterBuilder().appendValueReduced(ChronoField.YEAR, 2, 4, 2000)
                .toFormatter(Locale.US).format(year));
        LocalDate base = LocalDate.of(2000, 1, 1);
        for (Chronology chronology : new Chronology[]{MinguoChronology.INSTANCE, HijrahChronology.INSTANCE,
                JapaneseChronology.INSTANCE, ThaiBuddhistChronology.INSTANCE}) {
            DateTimeFormatter fmt = new DateTimeFormatterBuilder()
                    .appendValueReduced(ChronoField.YEAR_OF_ERA, 2, 2, base)
                    .toFormatter(Locale.US).withChronology(chronology);
            read(fmt, fmt.format(chronology.date(base.plusYears(1))), ChronoField.YEAR_OF_ERA);
        }
        DateTimeFormatter padded = new DateTimeFormatterBuilder().padNext(3, '#')
                .appendValue(ChronoField.MONTH_OF_YEAR, 1, 3, SignStyle.NORMAL).toFormatter(Locale.US);
        for (String input : new String[]{"#3", "#3X", "##A", "##3"}) {
            read(padded, input, ChronoField.MONTH_OF_YEAR);
        }
        try {
            new DateTimeFormatterBuilder().appendInstant(-1).toFormatter(Locale.US)
                    .parse("+1000000000-12-31T23:59:59.999999999-01:00", Instant::from);
            throw new AssertionError();
        } catch (DateTimeParseException ex) {
            System.out.println(ex.getErrorIndex() + "/" + ex.getCause().getClass().getName());
        }
    }
}
