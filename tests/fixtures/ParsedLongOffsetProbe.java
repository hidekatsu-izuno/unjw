import java.time.ZoneOffset;
import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeFormatterBuilder;
import java.time.format.DateTimeParseException;
import java.time.temporal.TemporalAccessor;
import java.util.Locale;
import static java.time.temporal.ChronoField.*;

public class ParsedLongOffsetProbe {
    static void show(DateTimeFormatter formatter, String input) {
        try {
            TemporalAccessor parsed = formatter.parse(input);
            System.out.println(parsed.getLong(OFFSET_SECONDS) + " " + formatter.format(parsed));
            if (parsed.isSupported(INSTANT_SECONDS)) {
                System.out.println(parsed.getLong(INSTANT_SECONDS));
            }
            System.out.println(ZoneOffset.from(parsed));
        } catch (DateTimeParseException e) {
            System.out.println(e.getErrorIndex() + " " + e.getCause());
        } catch (RuntimeException e) {
            System.out.println(e);
        }
    }

    static void print(DateTimeFormatter formatter, TemporalAccessor input) {
        try {
            System.out.println(formatter.format(input));
        } catch (RuntimeException e) {
            System.out.println(e);
        }
    }

    public static void main(String[] args) {
        DateTimeFormatter raw = new DateTimeFormatterBuilder().appendValue(OFFSET_SECONDS)
                .toFormatter(Locale.ROOT);
        DateTimeFormatter clock = new DateTimeFormatterBuilder().appendPattern("uuuu-MM-dd HH:mm ")
                .appendValue(OFFSET_SECONDS).toFormatter(Locale.ROOT);
        DateTimeFormatter instant = new DateTimeFormatterBuilder().appendValue(INSTANT_SECONDS)
                .appendLiteral(' ').appendValue(OFFSET_SECONDS).toFormatter(Locale.ROOT);
        for (long n : new long[]{Long.MIN_VALUE, -4294970896L, -2147483649L, 2147483648L,
                4294967296L, 4294970896L, Long.MAX_VALUE, 3600}) {
            show(raw, Long.toString(n));
            TemporalAccessor t = raw.parse(Long.toString(n));
            print(DateTimeFormatter.ofPattern("X", Locale.US), t);
            print(DateTimeFormatter.ofPattern("OOOO", Locale.US), t);
            print(new DateTimeFormatterBuilder().appendOffsetId().toFormatter(Locale.US), t);
            show(clock, "2025-01-01 00:00 " + n);
            show(instant, "0 " + n);
        }
    }
}
