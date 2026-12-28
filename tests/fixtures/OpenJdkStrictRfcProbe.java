import java.time.ZonedDateTime;
import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeFormatterBuilder;
import java.time.format.DateTimeParseException;
import java.time.format.ResolverStyle;
import java.time.temporal.ChronoField;
import java.util.Locale;

public class OpenJdkStrictRfcProbe {
    public static void main(String[] args) {
        DateTimeFormatter rfc = DateTimeFormatter.RFC_1123_DATE_TIME;
        DateTimeFormatter composed = new DateTimeFormatterBuilder().append(rfc).toFormatter(Locale.US);
        for (DateTimeFormatter base : new DateTimeFormatter[]{rfc, composed}) {
            DateTimeFormatter strict = base.withResolverStyle(ResolverStyle.STRICT);
            for (String input : new String[]{
                    "000000030 Jun 2008 11:05:30 GMT", "3 Jun 999999999 11:05:30 GMT",
                    "3 Jun 08 11:05 GMT", "3 Jun 2008 1:05:30 GMT",
                    "3 Jun 2008 11:5:30 GMT", "3 Jun 2008 11:05:3 GMT"}) {
                try {
                    strict.parse(input);
                    throw new AssertionError(input);
                } catch (DateTimeParseException expected) {}
            }
            if (strict.parse("3 Jun 2008 11:05 GMT").get(ChronoField.DAY_OF_MONTH) != 3 ||
                    strict.parse("30 Jun 2008 11:05:30 GMT").get(ChronoField.SECOND_OF_MINUTE) != 30)
                throw new AssertionError("valid RFC date");
        }
        if (ZonedDateTime.parse("3 Jun 2008 1:5:3 GMT", rfc).getSecond() != 3)
            throw new AssertionError("default widths");
    }
}
