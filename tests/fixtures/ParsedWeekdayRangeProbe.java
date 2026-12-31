import java.time.DateTimeException;
import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeFormatterBuilder;
import java.time.format.DateTimeParseException;
import java.time.format.ResolverStyle;
import java.time.temporal.ChronoField;
import java.util.Locale;

public class ParsedWeekdayRangeProbe {
    static DateTimeFormatter formatter(String pattern, Locale locale) {
        return new DateTimeFormatterBuilder().appendPattern(pattern)
                .appendValue(ChronoField.DAY_OF_WEEK).toFormatter(locale);
    }

    static void check(DateTimeFormatter input, String text, DateTimeFormatter output) {
        try {
            System.out.println(output.format(input.parse(text)));
        } catch (DateTimeParseException e) {
            System.out.println("parse " + e.getErrorIndex() + " " + e.getCause().getMessage());
        } catch (DateTimeException e) {
            System.out.println("format " + e.getClass().getSimpleName() + " " + e.getMessage());
        }
    }

    public static void main(String[] args) {
        for (Locale locale : new Locale[]{Locale.US, Locale.UK}) {
            DateTimeFormatter only = formatter("", locale);
            DateTimeFormatter day = DateTimeFormatter.ofPattern("e c", locale);
            DateTimeFormatter names = DateTimeFormatter.ofPattern("EEE EEEE", locale);
            DateTimeFormatter week = formatter("YYYY-ww-", locale);
            DateTimeFormatter month = formatter("uuuu-MM-W-", locale);
            for (long n : new long[]{Long.MIN_VALUE, Long.MIN_VALUE + 1, Integer.MIN_VALUE,
                    -1, 0, 1, 7, 8, Integer.MAX_VALUE, Long.MAX_VALUE, 3}) {
                String text = Long.toString(n);
                check(only, text, names);
                check(only, text, day);
                for (ResolverStyle style : ResolverStyle.values()) {
                    check(week.withResolverStyle(style), "2024-02-" + text, DateTimeFormatter.ISO_LOCAL_DATE);
                    check(month.withResolverStyle(style), "2024-01-2-" + text, DateTimeFormatter.ISO_LOCAL_DATE);
                }
            }
        }
    }
}
