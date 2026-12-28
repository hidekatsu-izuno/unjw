import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.time.LocalTime;
import java.util.Date;
import java.util.Formatter;
import java.util.IllegalFormatConversionException;
import java.util.Locale;

public class LocalTimePrintfProbe {
    static void check(String expected, String actual) {
        if (!expected.equals(actual)) throw new AssertionError(expected + " != " + actual);
    }

    public static void main(String[] args) throws Exception {
        LocalTime time = LocalTime.of(1, 2, 3, 4);
        check("01:02:03.000000004 000000004", String.format(Locale.US,
                "%1$tH:%1$tM:%1$tS.%1$tN %2$09d", time, time.getNano()));
        check("000 000999999", String.format(Locale.US, "%tL %<tN", time.withNano(999999)));
        check("001 001000000", String.format(Locale.US, "%tL %<tN", time.withNano(1000000)));
        check("00 12 0 12 am AM", String.format(Locale.US, "%tH %<tI %<tk %<tl %<tp %<Tp",
                LocalTime.MIDNIGHT));
        check("12:00:00 PM", String.format(Locale.US, "%tr", LocalTime.NOON));
        try (Formatter f = new Formatter(Locale.US)) {
            check("   23:59 23:59:59.999999999 11:59:59 PM", f.format(
                    "%8tR %<tT.%<tN %<tr", LocalTime.MAX).toString());
        }
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (PrintStream out = new PrintStream(bytes, true, "UTF-8")) {
            out.printf(Locale.US, "%tT.%<tN", time);
        }
        check("01:02:03.000000004", bytes.toString("UTF-8"));
        check("123000000 123000000", String.format(Locale.US, "%tN %tN", new Date(123), 123L));
        for (String format : new String[]{"%tY", "%tF", "%tz", "%tZ", "%ts", "%tQ", "%tc"}) {
            try {
                String.format(Locale.US, format, time);
                throw new AssertionError(format);
            } catch (IllegalFormatConversionException expected) {
                if (expected.getArgumentClass() != LocalTime.class) throw expected;
            }
        }
    }
}
