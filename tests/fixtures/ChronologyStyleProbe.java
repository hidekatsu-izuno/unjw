import java.time.LocalDate;
import java.time.chrono.Chronology;
import java.time.chrono.HijrahChronology;
import java.time.chrono.JapaneseChronology;
import java.time.chrono.MinguoChronology;
import java.time.chrono.ThaiBuddhistChronology;
import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeFormatterBuilder;
import java.time.format.DecimalStyle;
import java.time.format.FormatStyle;
import java.util.Locale;

public class ChronologyStyleProbe {
    private static void inspect(Chronology chronology, Locale locale) {
        DateTimeFormatter formatter = DateTimeFormatter.ofLocalizedDate(FormatStyle.FULL)
                .withChronology(chronology).withLocale(locale);
        roundTrip(formatter, chronology);
        if (chronology == ThaiBuddhistChronology.INSTANCE) {
            roundTrip(formatter.withDecimalStyle(DecimalStyle.of(Locale.forLanguageTag("th-TH-u-nu-thai"))),
                    chronology);
        }
        for (FormatStyle date : FormatStyle.values()) {
            print(date, null, chronology, locale);
            print(null, date, chronology, locale);
            for (FormatStyle time : FormatStyle.values()) {
                print(date, time, chronology, locale);
            }
        }
    }

    private static void roundTrip(DateTimeFormatter formatter, Chronology chronology) {
        String text = formatter.format(chronology.date(LocalDate.of(2013, 2, 11)));
        System.out.println(text);
        System.out.println(chronology.date(formatter.parse(text)));
    }

    private static void print(FormatStyle date, FormatStyle time, Chronology chronology, Locale locale) {
        System.out.println(DateTimeFormatterBuilder.getLocalizedDateTimePattern(
                date, time, chronology, locale));
    }

    public static void main(String[] args) {
        inspect(JapaneseChronology.INSTANCE, Locale.JAPANESE);
        inspect(MinguoChronology.INSTANCE, Locale.CHINESE);
        inspect(MinguoChronology.INSTANCE, Locale.TAIWAN);
        inspect(ThaiBuddhistChronology.INSTANCE, Locale.forLanguageTag("th-TH"));
        inspect(HijrahChronology.INSTANCE, Locale.forLanguageTag("ar"));
        inspect(HijrahChronology.INSTANCE, Locale.forLanguageTag("ar-SA"));
        inspect(JapaneseChronology.INSTANCE, Locale.US);
    }
}
