import java.nio.file.*;
import java.time.chrono.JapaneseChronology;
import java.time.format.DateTimeFormatter;
import java.time.temporal.*;
import java.util.Locale;

// Capture the non-ISO Calendar.AM_PM name lookup, including empty slots.
public class CalendarPeriodNames implements TemporalAccessor {
    private int value;
    public boolean isSupported(TemporalField field) { return field == ChronoField.AMPM_OF_DAY; }
    public long getLong(TemporalField field) {
        if (!isSupported(field)) throw new UnsupportedTemporalTypeException(field.toString());
        return value;
    }
    @SuppressWarnings("unchecked")
    public <R> R query(TemporalQuery<R> query) {
        if (query == TemporalQueries.chronology()) return (R) JapaneseChronology.INSTANCE;
        return TemporalAccessor.super.query(query);
    }
    public static void main(String[] args) throws Exception {
        CalendarPeriodNames accessor = new CalendarPeriodNames();
        for (String tag : Files.readAllLines(Path.of(args[0]))) {
            DateTimeFormatter fmt = DateTimeFormatter.ofPattern("a", Locale.forLanguageTag(tag));
            StringBuilder row = new StringBuilder(tag);
            for (int i = 2; i < 12; i++) {
                accessor.value = i;
                String label = fmt.format(accessor);
                row.append('\t').append(label.equals(Integer.toString(i)) ? "-" : label);
            }
            System.out.println(row);
        }
    }
}
