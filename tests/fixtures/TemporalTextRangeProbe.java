import java.time.chrono.*;
import java.time.format.DateTimeFormatter;
import java.time.temporal.*;
import java.util.Locale;

public class TemporalTextRangeProbe implements TemporalAccessor {
    private Chronology chronology;
    private long value;

    public boolean isSupported(TemporalField field) {
        return field == ChronoField.MONTH_OF_YEAR || field == ChronoField.DAY_OF_WEEK
                || field == ChronoField.AMPM_OF_DAY;
    }
    public long getLong(TemporalField field) {
        if (isSupported(field)) return value;
        throw new UnsupportedTemporalTypeException(field.toString());
    }

    @SuppressWarnings("unchecked")
    public <R> R query(TemporalQuery<R> query) {
        if (query == TemporalQueries.chronology()) return (R) chronology;
        return TemporalAccessor.super.query(query);
    }

    public static void main(String[] args) {
        TemporalTextRangeProbe t = new TemporalTextRangeProbe();
        DateTimeFormatter fmt = DateTimeFormatter.ofPattern("MMM MMMM MMMMM LLLL E EEEE EEEEE a", Locale.US);
        for (Chronology chrono : new Chronology[]{JapaneseChronology.INSTANCE, IsoChronology.INSTANCE,
                ThaiBuddhistChronology.INSTANCE, MinguoChronology.INSTANCE, HijrahChronology.INSTANCE}) {
            t.chronology = chrono;
            for (long n : new long[]{7, 8, 12, 13, 14, 4294967303L, 4294967309L,
                    -2, -1, 0, 1, 2, Integer.MAX_VALUE, Long.MIN_VALUE, Long.MAX_VALUE, 4294967297L, 3}) {
                t.value = n;
                System.out.println(chrono.getId() + "/" + n + " " + fmt.format(t));
            }
        }
        t.chronology = JapaneseChronology.INSTANCE;
        for (String tag : new String[]{"en-US", "de-DE", "ja-JP", "zh-CN", "sr-Latn", "fr-FR"}) {
            DateTimeFormatter marker = DateTimeFormatter.ofPattern("a", Locale.forLanguageTag(tag));
            for (int i = 0; i <= 12; i++) {
                t.value = i;
                System.out.println(tag + "/" + i + "=" + marker.format(t));
            }
        }
    }
}
