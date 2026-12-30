import java.time.DayOfWeek;
import java.time.LocalDate;
import java.time.format.*;
import java.time.temporal.*;
import java.util.Locale;

public class TemporalTextPrinterProbe {
    static final class Quarter implements TemporalAccessor {
        private final int number;

        Quarter(int number) { this.number = number; }

        public boolean isSupported(TemporalField field) {
            return field == IsoFields.QUARTER_OF_YEAR;
        }

        public long getLong(TemporalField field) {
            if (!isSupported(field)) throw new UnsupportedTemporalTypeException(field.toString());
            return number;
        }
    }

    public static void main(String[] args) {
        for (TextStyle style : TextStyle.values()) {
            DateTimeFormatter formatter = new DateTimeFormatterBuilder()
                    .appendText(IsoFields.QUARTER_OF_YEAR, style).toFormatter(Locale.US);
            for (int q = 1; q <= 4; q++) {
                StringBuilder out = new StringBuilder("quarter=");
                formatter.formatTo(new Quarter(q), out);
                String label = formatter.format(LocalDate.of(2024, q * 3, 1));
                if (!out.toString().equals("quarter=" + label)) throw new AssertionError(out);
                System.out.println(out);
            }
        }
        System.out.println(DateTimeFormatter.ofPattern("Q QQ QQQ QQQQ", Locale.US).format(new Quarter(3)));
        for (Locale locale : new Locale[]{Locale.US, Locale.FRANCE}) {
            DateTimeFormatter formatter = DateTimeFormatter.ofPattern("e ee c EEEE [QQQ]", locale);
            System.out.println(formatter.format(DayOfWeek.SUNDAY));
            System.out.println(formatter.format(DayOfWeek.MONDAY));
        }
    }
}
