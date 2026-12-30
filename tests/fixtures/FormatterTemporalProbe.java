import java.time.*;
import java.time.chrono.*;
import java.util.*;

public class FormatterTemporalProbe {
    static final String DATE = "%1$tA %1$ta %1$tB %1$tb %1$th %1$tC %1$tY %1$ty %1$tj %1$tm %1$td %1$te %1$tD %1$tF";
    static final String TIME = "%1$tH %1$tI %1$tk %1$tl %1$tM %1$tS %1$tL %1$tN %1$tp %1$tR %1$tT %1$tr %1$Tp";
    static final String ZONE = "%1$tz %1$tZ";
    static final String EPOCH = "%1$ts %1$tQ";
    static void show(Locale locale, String format, Object value) {
        System.out.println(new Formatter(new StringBuilder(), locale).format(format, value));
    }
    public static void main(String[] args) {
        ZonedDateTime zdt = ZonedDateTime.of(2024, 7, 4, 13, 5, 6, 123456789, ZoneId.of("Europe/Paris"));
        for (Locale locale : new Locale[]{Locale.ENGLISH, Locale.FRENCH, Locale.JAPANESE, Locale.CHINESE}) {
            Calendar cal = Calendar.getInstance(TimeZone.getTimeZone(zdt.getZone()), Locale.US);
            cal.setTimeInMillis(zdt.toInstant().toEpochMilli());
            String all = DATE + " " + TIME + " " + ZONE + " " + EPOCH + " %1$tc %1$Tc";
            show(locale, all, cal);
            show(locale, all, zdt);
            show(locale, all, zdt.toOffsetDateTime());
            show(locale, TIME + " " + ZONE, zdt.toOffsetDateTime().toOffsetTime());
            show(locale, DATE + " " + TIME, zdt.toLocalDateTime());
            show(locale, TIME, zdt.toLocalTime());
            show(locale, DATE, zdt.toLocalDate());
        }
        show(Locale.ENGLISH, EPOCH + " %1$tN", Instant.ofEpochSecond(-1, 987654321));
        Locale japanese = Locale.forLanguageTag("ja-JP-u-ca-japanese");
        ZoneId utc = ZoneId.of("UTC");
        Calendar cal = Calendar.getInstance(TimeZone.getTimeZone(utc), japanese);
        cal.setTimeInMillis(zdt.toInstant().toEpochMilli());
        ChronoZonedDateTime<?> value = Chronology.ofLocale(japanese).zonedDateTime(zdt.toInstant(), utc);
        show(Locale.ENGLISH, DATE + " " + TIME + " %1$tc", cal);
        show(Locale.ENGLISH, DATE + " " + TIME + " %1$tc", value);
        show(Locale.ENGLISH, DATE, value.toLocalDate());
        show(Locale.ENGLISH, DATE, LocalDate.of(-4, 2, 29));
        try {
            show(Locale.ENGLISH, "%tH", zdt.toLocalDate());
            throw new AssertionError("date has no hour");
        } catch (IllegalFormatConversionException expected) {
            System.out.println(expected.getMessage());
        }
    }
}
