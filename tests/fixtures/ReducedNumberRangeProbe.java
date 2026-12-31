import java.time.DateTimeException;
import java.time.LocalDate;
import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeFormatterBuilder;
import java.time.temporal.ChronoField;
import java.util.Locale;

public class ReducedNumberRangeProbe {
    public static void main(String[] args) {
        DateTimeFormatter input = new DateTimeFormatterBuilder()
                .appendValue(ChronoField.YEAR).toFormatter(Locale.US);
        for (int width : new int[]{1, 2, 4, 9, 10}) {
            DateTimeFormatterBuilder builder = new DateTimeFormatterBuilder();
            try {
                DateTimeFormatter fmt = builder.appendValueReduced(ChronoField.YEAR, width, width, 2000)
                        .toFormatter(Locale.US);
                for (long year : new long[]{Long.MIN_VALUE, Long.MIN_VALUE + 1, -1, 0, Long.MAX_VALUE, 2024}) {
                    try {
                        System.out.println(fmt.format(input.parse(Long.toString(year))));
                    } catch (DateTimeException error) {
                        System.out.println(error);
                    }
                }
            } catch (DateTimeException error) {
                System.out.println(error);
                System.out.println(builder.appendLiteral('!').toFormatter(Locale.US)
                        .format(LocalDate.of(2024, 1, 1)));
            }
        }
        for (int base : new int[]{Integer.MAX_VALUE - 100, Integer.MAX_VALUE - 99}) {
            try {
                System.out.println(new DateTimeFormatterBuilder()
                        .appendValueReduced(ChronoField.INSTANT_SECONDS, 1, 2, base)
                        .toFormatter(Locale.US));
            } catch (DateTimeException error) {
                System.out.println(error);
            }
        }
    }
}
