import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeFormatterBuilder;
import java.time.format.DateTimeParseException;
import java.time.temporal.ChronoField;
import java.util.Locale;

public class ParsedOffsetRangeProbe {
    public static void main(String[] args) {
        DateTimeFormatter formatter = new DateTimeFormatterBuilder()
                .appendPattern("uuuu-MM-dd HH:mm ")
                .appendValue(ChronoField.OFFSET_SECONDS)
                .toFormatter(Locale.ROOT);
        for (int offset : new int[]{Integer.MIN_VALUE, -64801, -64800, 64800, 64801, Integer.MAX_VALUE, 0}) {
            String text = "2025-01-01 00:00 " + offset;
            try {
                System.out.println(offset + " -> " + formatter.parse(text).getLong(ChronoField.INSTANT_SECONDS));
            } catch (DateTimeParseException e) {
                System.out.println(offset + " -> " + e.getErrorIndex() + " " + e.getCause().getMessage());
            }
        }
    }
}
