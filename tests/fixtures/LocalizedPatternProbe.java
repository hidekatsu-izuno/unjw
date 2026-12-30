import java.time.*;
import java.time.chrono.IsoChronology;
import java.time.format.*;
import java.util.Locale;

public class LocalizedPatternProbe {
    static final ZonedDateTime VALUE = ZonedDateTime.of(2023, 8, 3, 15, 4, 9, 0,
            ZoneId.of("America/Los_Angeles"));

    public static void main(String[] args) {
        Locale japan = Locale.forLanguageTag("ja-JP-u-ca-japanese");
        for (String template : new String[]{"H", "h", "C", "hm", "jmsv", "Hmv", "Bh", "Bhms",
                "M", "d", "y", "yM", "MEd", "yMMMMEd", "GyM", "GyMEd", "GyMMM",
                "MMMMEdBh", "MMMMdBh", "MMMdBh", "MdBh"}) {
            DateTimeFormatter formatter = DateTimeFormatter.ofLocalizedPattern(template);
            System.out.println(template + " " + formatter.localizedBy(Locale.US).format(VALUE)
                    + " / " + formatter.localizedBy(japan).format(VALUE));
        }
        for (String template : new String[]{"yQQQ", "yQQQQ", "yMMMd", "hmv"}) {
            String pattern = DateTimeFormatterBuilder.getLocalizedDateTimePattern(template,
                    IsoChronology.INSTANCE, Locale.US);
            System.out.println(pattern + " " + new DateTimeFormatterBuilder()
                    .appendLocalized(template).toFormatter(Locale.US).format(VALUE));
        }
        for (String template : new String[]{"yyyyyy", "BBh", "yMMMMEdBBh"}) {
            DateTimeFormatter formatter = DateTimeFormatter.ofLocalizedPattern(template).withLocale(Locale.US);
            try {
                formatter.format(VALUE);
                throw new AssertionError("Unavailable template resolved");
            } catch (DateTimeException expected) {
                System.out.println(template + " unavailable at format");
            }
            try {
                DateTimeFormatterBuilder.getLocalizedDateTimePattern(template, IsoChronology.INSTANCE, Locale.US);
                throw new AssertionError("Unavailable template returned a pattern");
            } catch (DateTimeException expected) {
                System.out.println(template + " unavailable at lookup");
            }
        }
        try {
            DateTimeFormatter.ofLocalizedPattern("hB");
            throw new AssertionError("Invalid template accepted");
        } catch (IllegalArgumentException expected) {
            System.out.println("invalid at construction");
        }
    }
}
