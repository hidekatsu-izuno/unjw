import java.text.ParsePosition;
import java.text.SimpleDateFormat;
import java.util.Date;
import java.util.Locale;
import java.util.TimeZone;

public class DateIntegerBoundaryProbe {
    public static void main(String[] args) {
        SimpleDateFormat format = new SimpleDateFormat("S", Locale.US);
        format.setTimeZone(TimeZone.getTimeZone("UTC"));
        String[] numbers = {
            "2147483647", "2147483648", "4294967296", "-4294967297",
            "9223372036854775807", "-9223372036854775808",
            "9223372036854775808", "-9223372036854775809",
            "000000000000000000000000000000000000003",
            "９２２３３７２０３６８５４７７５８０８",
            "18446744073709551616", "-18446744073709551616",
            "99999999999999999999999999999999999999999999999999", "-", "123"
        };
        for (boolean lenient : new boolean[] {true, false}) {
            format.setLenient(lenient);
            for (String number : numbers) {
                ParsePosition p = new ParsePosition(0);
                Date date = format.parse(number + "!", p);
                System.out.println(p.getIndex() + "/" + p.getErrorIndex() + "/" +
                        (date == null ? "null" : Long.toString(date.getTime())));
            }
        }
    }
}
