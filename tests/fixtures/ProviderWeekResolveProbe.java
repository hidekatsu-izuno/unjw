import java.time.*;
import java.time.chrono.*;
import java.time.format.*;
import java.time.temporal.*;
import java.util.*;
import static java.time.temporal.ChronoField.*;

public class ProviderWeekResolveProbe extends ProviderWeekProbe {
    public ChronoLocalDate date(int year, int month, int day) {
        return new Shifted(LocalDate.of(year, 2, 1).plusDays((month - 1) * 28 + day - 1));
    }

    static void parse(DateTimeFormatter f, String text, ResolverStyle style) {
        System.out.print(text + " " + style + " ");
        try {
            TemporalAccessor t = f.withResolverStyle(style).parse(text);
            System.out.println(LocalDate.from(t) + " " + t.getLong(YEAR) + " " + f.format(t));
        } catch (DateTimeParseException e) {
            System.out.println(e.getErrorIndex() + " " + e.getCause());
        }
    }

    public static void main(String[] args) {
        ProviderWeekResolveProbe c = new ProviderWeekResolveProbe();
        for (Locale locale : new Locale[]{Locale.US, Locale.FRANCE}) {
            WeekFields w = WeekFields.of(locale);
            DateTimeFormatter fmt = DateTimeFormatter.ofPattern("YYYY-'W'ww-e", locale).withChronology(c);
            DateTimeFormatter month = DateTimeFormatter.ofPattern("uuuu-MM-W-e", locale).withChronology(c);
            for (int y : new int[]{2019, 2020, 2024}) {
                for (int d : new int[]{1, 3, 179, 360, 364, 365}) {
                    ChronoLocalDate source = c.date(y, 1, 1).plus(d - 1, ChronoUnit.DAYS);
                    for (int target : new int[]{2019, 2020, 2021, 2024}) {
                        ChronoLocalDate result = w.weekBasedYear().adjustInto(source, target);
                        System.out.println(locale + " " + y + "/" + d + " " + target + " " +
                            LocalDate.from(result) + " " + fmt.format(result) + " " + (source == result));
                    }
                }
            }
            for (String p : new String[]{"YYYY-'W'ww", "YY-'W'ww", "W", "e"}) {
                DateTimeFormatter part = DateTimeFormatter.ofPattern(p, locale).withChronology(c);
                String text = part.format(c.date(2024, 2, 1));
                TemporalAccessor t = part.parse(text);
                if (p.startsWith("Y")) {
                    System.out.println("fields " + t.getLong(w.weekBasedYear()) + " "
                        + t.getLong(w.weekOfWeekBasedYear()) + " " + t.isSupported(DAY_OF_WEEK));
                }
                System.out.println("partial " + p + " " + text + " " + part.format(t)
                    + " " + t.isSupported(w.weekBasedYear()) + " " + t.isSupported(w.weekOfMonth()));
            }
            DateTimeFormatter reduced = DateTimeFormatter.ofPattern("YY-'W'ww-e", locale).withChronology(c);
            parse(reduced, "99-W05-1", ResolverStyle.SMART);
            parse(reduced, "00-W05-2", ResolverStyle.SMART);
            for (ResolverStyle style : ResolverStyle.values()) {
                for (String text : new String[]{"2019-W01-1","2020-W01-7","2020-W52-5","2020-W53-5",
                        "2021-W53-4","2024-W00-1","2024-W54-7","2024-W02-8"}) parse(fmt, text, style);
                for (String text : new String[]{"2020-02-1-1", "2019-02-0-1", "2024-02-5-6",
                        "2024-01-7-3"}) parse(month, text, style);
            }
        }
    }
}
