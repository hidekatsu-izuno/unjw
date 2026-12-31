import java.time.LocalDate;
import java.time.ZoneId;
import java.time.ZonedDateTime;
import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeFormatterBuilder;
import java.time.format.TextStyle;
import java.time.temporal.TemporalQueries;
import java.util.Arrays;
import java.util.LinkedHashSet;
import java.util.Locale;
import java.util.Set;
import java.util.TimeZone;

public class ZoneTextLabelsProbe {
    private static void preferred(String first, String second) {
        Set<ZoneId> regions = new LinkedHashSet<>(Arrays.asList(ZoneId.of(first), ZoneId.of(second)));
        DateTimeFormatter formatter = new DateTimeFormatterBuilder()
                .appendZoneText(TextStyle.SHORT, regions).toFormatter(Locale.ENGLISH);
        System.out.println(formatter.parse("CST", TemporalQueries.zone()));
    }

    public static void main(String[] args) {
        for (Locale locale : new Locale[] {Locale.FRANCE, Locale.US, Locale.JAPAN, Locale.ROOT}) {
            for (String id : new String[] {"Asia/Tomsk", "America/New_York", "SystemV/AST4",
                    "Antarctica/Troll", "Africa/Casablanca", "Europe/Dublin"}) {
                ZonedDateTime date = LocalDate.of(2026, 8, 30).atStartOfDay(ZoneId.of(id));
                TimeZone legacy = TimeZone.getTimeZone(id);
                boolean summer = date.getZone().getRules().isDaylightSavings(date.toInstant());
                System.out.println(locale + " " + id + " "
                        + DateTimeFormatter.ofPattern("zzzz z", locale).format(date) + " "
                        + legacy.getDisplayName(summer, TimeZone.LONG, locale) + " "
                        + legacy.getDisplayName(summer, TimeZone.SHORT, locale));
            }
        }
        DateTimeFormatter parser = new DateTimeFormatterBuilder().parseCaseInsensitive()
                .appendZoneText(TextStyle.FULL).toFormatter(Locale.US);
        for (String id : new String[] {"SYSTEMV/AST4", "systemv/yst9ydt", "aSia/toMsk"}) {
            System.out.println(parser.parse(id, TemporalQueries.zoneId()));
        }
        preferred("Asia/Macau", "Asia/Taipei");
        preferred("Asia/Taipei", "Asia/Macau");
    }
}
