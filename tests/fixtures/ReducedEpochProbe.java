import java.time.*;
import java.time.chrono.*;
import java.time.format.*;
import java.time.temporal.*;
import java.util.Locale;

public class ReducedEpochProbe implements ChronoLocalDate {
    private long day;
    private boolean fail;
    public Chronology getChronology() { return IsoChronology.INSTANCE; }
    public int lengthOfMonth() { return 31; }
    public long getLong(TemporalField field) {
        if (field == ChronoField.EPOCH_DAY) {
            System.out.println("read " + day);
            if (fail) throw new IllegalStateException("base date");
            return day;
        }
        throw new UnsupportedTemporalTypeException(field.toString());
    }
    public String toString() { return "東京(" + day + ")"; }
    public ChronoPeriod until(ChronoLocalDate end) { throw new AssertionError(); }
    public long until(Temporal end, TemporalUnit unit) { throw new AssertionError(); }

    public static void main(String[] args) {
        ReducedEpochProbe base = new ReducedEpochProbe();
        DateTimeFormatter fmt = new DateTimeFormatterBuilder()
                .appendValueReduced(ChronoField.YEAR, 2, 4, base).toFormatter(Locale.US);
        System.out.println(fmt);
        for (long day : new long[]{Long.MIN_VALUE, Long.MAX_VALUE, LocalDate.MIN.toEpochDay() - 1,
                LocalDate.MAX.toEpochDay() + 1, 0}) {
            base.day = day;
            System.out.println(fmt);
            try {
                System.out.println(fmt.format(LocalDate.of(2024, 1, 1)));
            } catch (DateTimeException error) {
                System.out.println(error);
            }
            for (String input : new String[]{"x", "24", "2024"}) {
                try {
                    System.out.println(fmt.parse(input).getLong(ChronoField.YEAR));
                } catch (DateTimeParseException error) {
                    System.out.println(error);
                }
            }
        }
        base.day = LocalDate.of(2030, 1, 1).toEpochDay();
        System.out.println(fmt.format(LocalDate.of(2024, 1, 1)));
        System.out.println(fmt.parse("24").getLong(ChronoField.YEAR));
        java.text.ParsePosition pos = new java.text.ParsePosition(1);
        System.out.println(fmt.parseUnresolved("!24!", pos).getLong(ChronoField.YEAR));
        System.out.println(pos.getIndex());
        DateTimeFormatter full = new DateTimeFormatterBuilder()
                .append(fmt).appendPattern("-MM-dd HH:mm XXX").toFormatter(Locale.US);
        System.out.println(ZonedDateTime.parse("24-04-01 12:30 Z", full));
        ReducedEpochProbe other = new ReducedEpochProbe();
        DateTimeFormatter pair = new DateTimeFormatterBuilder()
                .appendValueReduced(ChronoField.YEAR, 2, 4, other)
                .appendLiteral('/').append(fmt).toFormatter(Locale.US);
        System.out.println(pair);
        System.out.println(pair.format(LocalDate.of(2024, 1, 1)));
        System.out.println(pair.parse("24/2024").getLong(ChronoField.YEAR));
        base.fail = true;
        DateTimeFormatter optional = new DateTimeFormatterBuilder().appendOptional(fmt)
                .appendLiteral('!').toFormatter(Locale.US);
        System.out.println(optional);
        System.out.println(optional.format(LocalTime.NOON));
        System.out.println(optional.parse("!").isSupported(ChronoField.YEAR));
        for (int i = 0; i < 4; i++) {
            try {
                if (i == 0) fmt.parse("24");
                if (i == 1) fmt.parse("24", new java.text.ParsePosition(0));
                if (i == 2) fmt.parseUnresolved("24", new java.text.ParsePosition(0));
                if (i == 3) ZonedDateTime.parse("24-04-01 12:30 Z", full);
            } catch (RuntimeException error) {
                System.out.println(error);
                System.out.println(error.getCause());
            }
        }
        base.fail = false;
        System.out.println(fmt.parse("24").getLong(ChronoField.YEAR));
    }
}
