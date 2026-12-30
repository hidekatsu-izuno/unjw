import java.time.DateTimeException;
import java.time.Instant;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.LocalTime;
import java.time.OffsetDateTime;
import java.time.ZoneId;
import java.time.ZoneOffset;
import java.time.chrono.ThaiBuddhistChronology;
import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeFormatterBuilder;
import java.time.temporal.TemporalAccessor;
import java.util.Locale;

public final class FormatterDiagnosticsProbe {
    private static void missing(DateTimeFormatter format, TemporalAccessor source) {
        try {
            throw new AssertionError(format.format(source));
        } catch (DateTimeException ex) {
            System.out.println(ex.getClass().getName() + " " + ex.getMessage());
        }
    }

    private static TemporalAccessor parse(String pattern, String text) {
        return DateTimeFormatter.ofPattern(pattern, Locale.ROOT).parse(text);
    }

    private static void incomplete(TemporalAccessor source, String... fields) {
        try {
            throw new AssertionError(Instant.from(source));
        } catch (DateTimeException ex) {
            String message = ex.getMessage();
            if (!message.contains(source.toString())) {
                throw new AssertionError(message);
            }
            System.out.println(message.replace(source.toString(), "<parsed>"));
            System.out.println(ex.getCause().getClass().getName());
        }
        try {
            throw new AssertionError(LocalDate.from(source));
        } catch (DateTimeException ex) {
            // HashMap iteration order depends on the identity hashes of the keys.
            String message = ex.getMessage();
            for (String field : fields) {
                if (!message.contains(field)) {
                    throw new AssertionError(message);
                }
                System.out.println(field);
            }
            System.out.println(message.substring(message.indexOf('}')));
        }
    }

    public static void main(String[] args) {
        DateTimeFormatter zone = DateTimeFormatter.ofPattern("z", Locale.ROOT);
        missing(zone, LocalDateTime.of(2000, 1, 1, 1, 1));
        missing(zone, OffsetDateTime.of(2000, 1, 1, 3, 3, 3, 0, ZoneOffset.ofTotalSeconds(60)));
        LocalTime time = LocalTime.of(12, 34);
        missing(new DateTimeFormatterBuilder().appendZoneId().toFormatter(Locale.ROOT)
                .withChronology(ThaiBuddhistChronology.INSTANCE), time);
        missing(new DateTimeFormatterBuilder().appendChronologyId().toFormatter(Locale.ROOT)
                .withZone(ZoneId.of("Pacific/Honolulu")), time);

        System.out.println(parse("yyyy-MM-dd", "2010-06-30"));
        System.out.println(parse("HH:mm:ss", "11:30:56"));
        System.out.println(parse("yyyy-MM-dd HH:mm:ss", "2010-06-30 11:30:56"));
        incomplete(parse("yyyy-mm-dd", "2010-06-30"), "Year=2010", "MinuteOfHour=6", "DayOfMonth=30");
        incomplete(parse("HH:MM:ss", "11:30:56"), "HourOfDay=11", "MonthOfYear=30", "SecondOfMinute=56");
    }
}
