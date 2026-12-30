import java.text.Format;
import java.text.ParsePosition;
import java.time.Instant;
import java.time.LocalDateTime;
import java.time.ZoneId;
import java.time.ZonedDateTime;
import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeFormatterBuilder;
import java.time.format.DateTimeParseException;
import java.time.temporal.TemporalAccessor;
import java.util.Locale;

import static java.time.temporal.ChronoField.*;

public class ParsedInstantZoneProbe {
    static void show(DateTimeFormatter formatter, String text) {
        try {
            TemporalAccessor value = formatter.parse(text);
            System.out.println(Instant.from(value) + "/" + value.isSupported(EPOCH_DAY)
                    + "/" + value.isSupported(SECOND_OF_DAY) + "/" + value.getLong(NANO_OF_SECOND));
            if (value.isSupported(EPOCH_DAY)) {
                System.out.println(LocalDateTime.from(value) + "/" + ZonedDateTime.from(value)
                        + "/" + value.getLong(OFFSET_SECONDS));
            }
        } catch (DateTimeParseException ex) {
            System.out.println("invalid " + ex.getErrorIndex());
        }
    }

    public static void main(String[] args) {
        ZoneId ny = ZoneId.of("America/New_York");
        DateTimeFormatter instant = new DateTimeFormatterBuilder().appendInstant().toFormatter(Locale.ROOT);
        show(instant, "2014-06-30T01:02:03Z");
        show(instant.withZone(ny), "2020-11-01T05:00:00Z");
        show(instant.withZone(ny), "2020-11-01T06:00:00Z");
        show(new DateTimeFormatterBuilder().appendValue(INSTANT_SECONDS).appendLiteral('.')
                .appendValue(NANO_OF_SECOND).toFormatter(Locale.ROOT).withZone(ZoneId.of("Europe/Paris")),
                "86402.123456789");
        DateTimeFormatter offset = new DateTimeFormatterBuilder().appendValue(INSTANT_SECONDS)
                .appendLiteral(' ').appendValue(OFFSET_SECONDS).toFormatter(Locale.ROOT);
        show(offset, "-1 -9000");
        show(offset.withZone(ny), "1604210400 0");
        Format optional = new DateTimeFormatterBuilder().appendValue(HOUR_OF_DAY, 2)
                .optionalStart().appendOffset("+HHmm", "Z").optionalEnd()
                .toFormatter(Locale.ROOT).toFormat();
        for (String text : new String[]{"17-30", "17+02", "17X"}) {
            ParsePosition pos = new ParsePosition(0);
            System.out.println((optional.parseObject(text, pos) == null) + "/" + pos);
        }
    }
}
