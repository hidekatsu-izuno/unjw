import java.time.chrono.*;
import java.time.format.DateTimeFormatter;
import java.time.temporal.*;
import java.util.Locale;

public class TemporalEraRangeProbe implements TemporalAccessor {
    private Chronology chronology;
    private long era;

    public boolean isSupported(TemporalField field) { return field == ChronoField.ERA; }
    public long getLong(TemporalField field) {
        if (isSupported(field)) return era;
        throw new UnsupportedTemporalTypeException(field.toString());
    }

    @SuppressWarnings("unchecked")
    public <R> R query(TemporalQuery<R> query) {
        if (query == TemporalQueries.chronology()) return (R) chronology;
        return TemporalAccessor.super.query(query);
    }

    public static void main(String[] args) {
        TemporalEraRangeProbe t = new TemporalEraRangeProbe();
        DateTimeFormatter fmt = DateTimeFormatter.ofPattern("G GGGG GGGGG", Locale.US);
        for (Chronology chrono : new Chronology[]{JapaneseChronology.INSTANCE, IsoChronology.INSTANCE,
                ThaiBuddhistChronology.INSTANCE, MinguoChronology.INSTANCE, HijrahChronology.INSTANCE}) {
            t.chronology = chrono;
            for (long n : new long[]{4, 5, -999, -3, -2, -1, 0, 1, 2, Long.MIN_VALUE, Long.MAX_VALUE, 4294967297L, 3}) {
                t.era = n;
                System.out.println(chrono.getId() + "/" + n + " " + fmt.format(t));
            }
        }
    }
}
