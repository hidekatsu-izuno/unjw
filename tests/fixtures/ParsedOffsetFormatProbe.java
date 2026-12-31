import java.time.DateTimeException;
import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeFormatterBuilder;
import java.time.temporal.ChronoField;
import java.time.temporal.TemporalAccessor;
import java.util.Locale;

public class ParsedOffsetFormatProbe {
    public static void main(String[] args) {
        DateTimeFormatter input = new DateTimeFormatterBuilder()
                .appendValue(ChronoField.OFFSET_SECONDS).toFormatter(Locale.ROOT);
        DateTimeFormatter time = new DateTimeFormatterBuilder()
                .appendPattern("HH:mm ").appendValue(ChronoField.OFFSET_SECONDS).toFormatter(Locale.ROOT);
        DateTimeFormatter id = new DateTimeFormatterBuilder().appendOffsetId().toFormatter(Locale.ROOT);
        DateTimeFormatter custom = new DateTimeFormatterBuilder()
                .appendOffset("+HH:MM:ss", "zero").toFormatter(Locale.ROOT);
        DateTimeFormatter hour = DateTimeFormatter.ofPattern("X", Locale.ROOT);
        DateTimeFormatter localized = DateTimeFormatter.ofPattern("O OOOO ZZZZ", Locale.US);
        DateTimeFormatter zone = new DateTimeFormatterBuilder().appendZoneOrOffsetId().toFormatter(Locale.ROOT);
        for (int n : new int[]{Integer.MIN_VALUE, -360001, -360000, -359999, -64801,
                -64800, -59, 0, 1, 59, 60, 64800, 64801, 360000, 360060, Integer.MAX_VALUE, 3600}) {
            try {
                TemporalAccessor parsed = input.parse(Integer.toString(n));
                System.out.println(parsed.getLong(ChronoField.OFFSET_SECONDS) + " "
                        + id.format(parsed) + " " + custom.format(parsed) + " " + hour.format(parsed)
                        + " " + localized.format(parsed));
                System.out.println(DateTimeFormatter.ISO_OFFSET_TIME.format(time.parse("12:34 " + n)));
                System.out.println(zone.format(parsed));
            } catch (DateTimeException ex) {
                System.out.println(n + " " + ex.getClass().getName() + " " + ex.getMessage());
            }
        }
    }
}
