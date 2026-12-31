import java.time.LocalTime;
import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeFormatterBuilder;
import java.time.format.DateTimeParseException;
import java.time.format.ResolverStyle;
import java.time.temporal.ChronoField;
import java.time.temporal.TemporalAccessor;
import java.util.Locale;

public class ParsedDayPeriodRangeProbe {
    static void check(DateTimeFormatter input, String text) {
        try {
            TemporalAccessor result = input.parse(text);
            if (result.isSupported(ChronoField.NANO_OF_DAY)) {
                System.out.println(LocalTime.from(result));
            } else {
                System.out.println("partial " + result.getLong(ChronoField.HOUR_OF_DAY));
            }
        } catch (DateTimeParseException e) {
            Throwable cause = e.getCause();
            System.out.println(e.getErrorIndex() + " " + (cause == null ? "syntax" : cause.toString()));
        }
    }

    public static void main(String[] args) {
        DateTimeFormatter full = new DateTimeFormatterBuilder().appendValue(ChronoField.HOUR_OF_DAY)
                .appendPattern(":mm:ss.S B").toFormatter(Locale.US);
        DateTimeFormatter partial = new DateTimeFormatterBuilder().appendValue(ChronoField.HOUR_OF_DAY)
                .appendPattern(":ss B").toFormatter(Locale.US);
        for (ResolverStyle style : ResolverStyle.values()) {
            for (long n : new long[]{7, Long.MAX_VALUE, 19}) {
                check(full.withResolverStyle(style), n + ":00:00.0 in the evening");
                check(partial.withResolverStyle(style), n + ":00 in the evening");
            }
        }
        for (ChronoField field : new ChronoField[]{ChronoField.HOUR_OF_DAY, ChronoField.HOUR_OF_AMPM}) {
            DateTimeFormatter input = new DateTimeFormatterBuilder().appendValue(field)
                    .appendLiteral(':').appendValue(ChronoField.MINUTE_OF_HOUR)
                    .appendPattern(" B").toFormatter(Locale.US);
            for (ResolverStyle style : ResolverStyle.values()) {
                DateTimeFormatter f = input.withResolverStyle(style);
                if (field == ChronoField.HOUR_OF_DAY && style == ResolverStyle.LENIENT) {
                    check(f, "3000000:-180000000 in the evening");
                    check(f, "2500000:-150000000 in the evening");
                }
                for (long n : new long[]{Long.MIN_VALUE, -1, 0, 7, 11, 12, 19, 24, 60, Long.MAX_VALUE}) {
                    check(f, n + ":0 in the evening");
                    check(f, n + ":0 at night");
                    check(f, "7:" + n + " in the morning");
                }
            }
        }
    }
}
