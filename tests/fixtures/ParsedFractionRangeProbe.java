import java.time.LocalTime;
import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeFormatterBuilder;
import java.time.format.DateTimeParseException;
import java.time.format.ResolverStyle;
import java.time.temporal.ChronoField;
import java.time.temporal.TemporalAccessor;
import java.util.Locale;

public class ParsedFractionRangeProbe {
    static void check(DateTimeFormatter input, String text) {
        try {
            TemporalAccessor t = input.parse(text);
            if (t.isSupported(ChronoField.NANO_OF_DAY)) {
                System.out.println(LocalTime.from(t));
            } else {
                System.out.println(t.getLong(ChronoField.NANO_OF_SECOND));
            }
        } catch (DateTimeParseException e) {
            System.out.println(e.getErrorIndex() + " " + e.getCause());
        }
    }

    public static void main(String[] args) {
        for (ChronoField field : new ChronoField[]{ChronoField.NANO_OF_SECOND,
                ChronoField.MICRO_OF_SECOND, ChronoField.MILLI_OF_SECOND}) {
            DateTimeFormatter fraction = new DateTimeFormatterBuilder().appendValue(field)
                    .toFormatter(Locale.ROOT);
            DateTimeFormatter clock = new DateTimeFormatterBuilder().appendPattern("HH:mm:ss.")
                    .appendValue(field).toFormatter(Locale.ROOT);
            for (ResolverStyle style : ResolverStyle.values()) {
                for (long n : new long[]{Long.MIN_VALUE, -1, 0, 999, 1000, 999999, 1000000,
                        999999999, 1000000000, 3000000000L, Long.MAX_VALUE, 1}) {
                    check(fraction.withResolverStyle(style), Long.toString(n));
                    check(clock.withResolverStyle(style), "00:00:01." + n);
                }
            }
        }
    }
}
