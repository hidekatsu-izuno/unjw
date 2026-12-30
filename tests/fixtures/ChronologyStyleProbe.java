import java.time.chrono.Chronology;
import java.time.chrono.HijrahChronology;
import java.time.chrono.JapaneseChronology;
import java.time.chrono.MinguoChronology;
import java.time.chrono.ThaiBuddhistChronology;
import java.time.format.DateTimeFormatterBuilder;
import java.time.format.FormatStyle;
import java.util.Locale;

public class ChronologyStyleProbe {
    private static void inspect(Chronology chronology, Locale locale) {
        for (FormatStyle date : FormatStyle.values()) {
            print(date, null, chronology, locale);
            print(null, date, chronology, locale);
            for (FormatStyle time : FormatStyle.values()) {
                print(date, time, chronology, locale);
            }
        }
    }

    private static void print(FormatStyle date, FormatStyle time, Chronology chronology, Locale locale) {
        System.out.println(DateTimeFormatterBuilder.getLocalizedDateTimePattern(
                date, time, chronology, locale));
    }

    public static void main(String[] args) {
        inspect(JapaneseChronology.INSTANCE, Locale.JAPANESE);
        inspect(MinguoChronology.INSTANCE, Locale.CHINESE);
        inspect(ThaiBuddhistChronology.INSTANCE, Locale.forLanguageTag("th-TH"));
        inspect(HijrahChronology.INSTANCE, Locale.forLanguageTag("ar-SA"));
        inspect(JapaneseChronology.INSTANCE, Locale.US);
    }
}
