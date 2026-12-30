import java.text.ParsePosition;
import java.time.LocalDate;
import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeFormatterBuilder;
import java.time.format.TextStyle;
import java.time.temporal.*;
import java.util.Locale;

public class TemporalTextParserProbe {
    static void parse(TemporalField field, TextStyle style, String input,
                      boolean strict, boolean insensitive) {
        DateTimeFormatterBuilder builder = new DateTimeFormatterBuilder();
        if (!strict) builder.parseLenient();
        if (insensitive) builder.parseCaseInsensitive();
        DateTimeFormatter formatter = builder.appendText(field, style).toFormatter(Locale.US);
        ParsePosition pos = new ParsePosition(0);
        TemporalAccessor result = formatter.parseUnresolved(input, pos);
        String value = result == null ? "-" : Long.toString(result.getLong(field));
        System.out.println(input + " " + value + " " + pos.getIndex() + " " + pos.getErrorIndex());
    }

    public static void main(String[] args) {
        TemporalField q = IsoFields.QUARTER_OF_YEAR;
        for (TextStyle style : TextStyle.values()) {
            DateTimeFormatter formatter = new DateTimeFormatterBuilder().appendText(q, style).toFormatter(Locale.US);
            for (int month = 1; month <= 12; month += 3) {
                String label = formatter.format(LocalDate.of(2024, month, 1));
                parse(q, style, label, true, false);
                parse(q, style, label.toUpperCase(Locale.ROOT), true, true);
            }
        }
        parse(q, TextStyle.FULL, "2ND QUARTER", true, false);
        parse(q, TextStyle.SHORT, "2nd quarter", false, false);
        for (TextStyle style : new TextStyle[]{TextStyle.SHORT, TextStyle.FULL}) {
            for (String input : new String[]{"January.", "Janua", "1", "12", "bad"}) {
                parse(ChronoField.MONTH_OF_YEAR, style, input, true, false);
                parse(ChronoField.MONTH_OF_YEAR, style, input, false, false);
            }
        }
        parse(ChronoField.DAY_OF_WEEK, TextStyle.SHORT, "Wednesday", false, false);
        parse(ChronoField.DAY_OF_WEEK, TextStyle.FULL, "2", false, false);
    }
}
