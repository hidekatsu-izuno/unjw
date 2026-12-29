import java.time.DateTimeException;
import java.time.LocalDate;
import java.time.chrono.*;
import java.time.format.DateTimeFormatter;
import java.time.temporal.*;
import java.util.Locale;

public class PartialWeekProbe {
    static void fields(TemporalAccessor value, WeekFields rules) {
        for (TemporalField field : new TemporalField[] {
                rules.weekBasedYear(), rules.weekOfWeekBasedYear(), rules.weekOfMonth(), rules.dayOfWeek()
        }) {
            if (!value.isSupported(field)) continue;
            System.out.print(field + "=" + value.getLong(field));
            try {
                System.out.println(" " + value.range(field) + " " + value.get(field));
            } catch (DateTimeException e) {
                System.out.println(" " + e);
            }
        }
    }

    static void render(DateTimeFormatter f, TemporalAccessor value) {
        try {
            System.out.println(f.format(value));
        } catch (DateTimeException e) {
            System.out.println(e);
        }
    }

    public static void main(String[] args) {
        DateTimeFormatter compact = DateTimeFormatter.ofPattern("YYYYwwe", Locale.US);
        TemporalAccessor raw = compact.parseUnresolved("2016121", new java.text.ParsePosition(0));
        TemporalField localDay = WeekFields.of(Locale.US).dayOfWeek();
        System.out.println(raw.isSupported(localDay) + "/" + raw.getLong(localDay)
                + "/" + raw.isSupported(ChronoField.DAY_OF_WEEK));
        LocalDate jan = LocalDate.of(2021, 1, 1);
        for (Chronology cal : new Chronology[] {IsoChronology.INSTANCE, JapaneseChronology.INSTANCE,
                MinguoChronology.INSTANCE, ThaiBuddhistChronology.INSTANCE, HijrahChronology.INSTANCE}) {
            for (String pattern : new String[] {"YYYY", "ww", "W", "e", "YYYY-ww", "YYYY-e", "ww-e",
                    "uuuu-MM-W", "YYYY-'W'ww['-'e]", "YY-'W'ww HH:mm"}) {
                DateTimeFormatter f = DateTimeFormatter.ofPattern(pattern, Locale.UK).withChronology(cal);
                String input = f.format(jan.atTime(12, 35));
                if (pattern.contains("[")) input = input.substring(0, input.lastIndexOf('-'));
                TemporalAccessor value = f.parse(input);
                System.out.println(cal + " " + pattern + " " + input);
                fields(value, WeekFields.of(Locale.UK));
                fields(value, WeekFields.ISO);
                fields(value, WeekFields.SUNDAY_START);
                render(f, value);
                render(f.withLocale(Locale.FRANCE), value);
                render(f.withLocale(Locale.US), value);
                render(DateTimeFormatter.ofPattern("[YYYY]['-'ww]['-'W]['-'e]", Locale.UK), value);
            }
            DateTimeFormatter full = DateTimeFormatter.ofPattern("uuuu-MM-dd", Locale.UK).withChronology(cal);
            for (LocalDate sample : new LocalDate[] {jan, LocalDate.of(2019, 4, 30),
                    LocalDate.of(2020, 8, 19), LocalDate.of(2014, 12, 31)}) {
                TemporalAccessor resolved = full.parse(full.format(sample));
                WeekFields rules = WeekFields.ISO;
                fields(resolved, rules);
                for (TemporalField k : new TemporalField[] {rules.weekBasedYear(), rules.weekOfWeekBasedYear(),
                        rules.weekOfMonth(), rules.weekOfYear()}) {
                    System.out.println(k + " " + resolved.getLong(k) + " " + k.getFrom(resolved)
                            + " " + resolved.range(k));
                }
            }
        }
    }
}
