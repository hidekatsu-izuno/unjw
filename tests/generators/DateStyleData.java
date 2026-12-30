import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.text.DateFormat;
import java.text.DateFormatSymbols;
import java.text.SimpleDateFormat;
import java.time.chrono.Chronology;
import java.time.chrono.HijrahChronology;
import java.time.chrono.IsoChronology;
import java.time.chrono.JapaneseChronology;
import java.time.chrono.MinguoChronology;
import java.time.chrono.ThaiBuddhistChronology;
import java.time.format.DateTimeFormatterBuilder;
import java.time.format.FormatStyle;
import java.util.Locale;
import java.util.Map;
import java.util.TreeMap;
import java.util.TreeSet;

// Run on each reference JDK. Group locales with identical patterns in one row.
public final class DateStyleData {
    private static String pattern(DateFormat format) {
        return ((SimpleDateFormat) format).toPattern();
    }

    public static void main(String[] args) throws Exception {
        Map<String, TreeSet<String>> groups = new TreeMap<>();
        Map<String, String> differences = new TreeMap<>();
        Map<String, TreeSet<String>> calendarGroups = new TreeMap<>();
        Chronology[] calendars = {HijrahChronology.INSTANCE, JapaneseChronology.INSTANCE,
                MinguoChronology.INSTANCE, ThaiBuddhistChronology.INSTANCE};
        FormatStyle[] values = FormatStyle.values();
        for (Locale locale : DateFormatSymbols.getAvailableLocales()) {
            String[] styles = new String[24];
            for (int date = 0; date < 4; date++) {
                styles[date] = pattern(DateFormat.getDateInstance(date, locale));
                styles[4 + date] = pattern(DateFormat.getTimeInstance(date, locale));
                for (int time = 0; time < 4; time++) {
                    styles[8 + date * 4 + time] =
                            pattern(DateFormat.getDateTimeInstance(date, time, locale));
                }
            }
            String[][] overrides = new String[calendars.length][styles.length];
            for (int i = 0; i < styles.length; i++) {
                FormatStyle date = i < 4 ? values[i] : i < 8 ? null : values[(i - 8) / 4];
                FormatStyle time = i < 4 ? null : values[i % 4];
                String modern = DateTimeFormatterBuilder.getLocalizedDateTimePattern(
                        date, time, IsoChronology.INSTANCE, locale);
                if (!modern.equals(styles[i])) {
                    differences.put(locale.toLanguageTag() + "\t" + i, modern);
                }
                if (args.length > 2) {
                    for (int c = 0; c < calendars.length; c++) {
                        String value = DateTimeFormatterBuilder.getLocalizedDateTimePattern(
                                date, time, calendars[c], locale);
                        overrides[c][i] = value.equals(modern) ? "" : value;
                    }
                }
            }
            if (args.length > 2) {
                for (int c = 0; c < calendars.length; c++) {
                    String row = calendars[c].getCalendarType() + "\t" + String.join("\t", overrides[c]);
                    calendarGroups.computeIfAbsent(row, k -> new TreeSet<>()).add(locale.toLanguageTag());
                }
            }
            groups.computeIfAbsent(String.join("\t", styles), k -> new TreeSet<>())
                    .add(locale.toLanguageTag());
        }
        StringBuilder data = new StringBuilder();
        groups.forEach((patterns, tags) ->
                data.append(String.join(",", tags)).append('\t').append(patterns).append('\n'));
        Files.write(Paths.get(args[0]), data.toString().getBytes(StandardCharsets.UTF_8));
        if (args.length > 1) {
            StringBuilder delta = new StringBuilder();
            differences.forEach((key, value) ->
                    delta.append(key).append('\t').append(value).append('\n'));
            Files.write(Paths.get(args[1]), delta.toString().getBytes(StandardCharsets.UTF_8));
        }
        if (args.length > 2) {
            StringBuilder delta = new StringBuilder();
            calendarGroups.forEach((patterns, tags) ->
                    delta.append(String.join(",", tags)).append('\t').append(patterns).append('\n'));
            Files.write(Paths.get(args[2]), delta.toString().getBytes(StandardCharsets.UTF_8));
        }
    }
}
