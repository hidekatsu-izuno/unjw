import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeFormatterBuilder;
import java.time.temporal.ChronoField;
import java.time.temporal.TemporalAccessor;
import java.util.Locale;

public class ParsedQuarterRangeProbe {
    public static void main(String[] args) {
        DateTimeFormatter raw = new DateTimeFormatterBuilder()
                .appendValue(ChronoField.MONTH_OF_YEAR).toFormatter(Locale.US);
        DateTimeFormatter quarter = DateTimeFormatter.ofPattern("Q QQ QQQ QQQQ", Locale.US);
        for (long n : new long[]{Long.MAX_VALUE, Long.MAX_VALUE - 1, Long.MIN_VALUE,
                -40, -5, -4, -1, 0, 1, 3, 4, 12, 13, 15, 16, 302, 6}) {
            TemporalAccessor t = raw.parse(Long.toString(n));
            try {
                System.out.println(n + " " + quarter.format(t));
            } catch (RuntimeException e) {
                System.out.println(n + " " + e);
            }
        }
    }
}
