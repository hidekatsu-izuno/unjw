import java.util.IllegalFormatPrecisionException;
import java.util.Locale;
import java.util.UnknownFormatConversionException;

public class OpenJdkFormatPrecisionProbe {
    static void invalid(String pattern, int value) {
        try {
            String.format(Locale.US, pattern, 10.5);
            throw new AssertionError("JDK-5052416 accepted " + pattern);
        } catch (IllegalFormatPrecisionException expected) {
            if (expected.getPrecision() != value)
                throw new AssertionError("JDK-5052416 wrong precision for " + pattern);
        }
    }

    public static void main(String[] args) {
        invalid("%10.-4f", -4);
        invalid("%1$+10.-02f", -2);
        invalid("%.-2147483647s", -2147483647);
        invalid("%.-2147483649f", Integer.MIN_VALUE);
        invalid("%.2147483648f", Integer.MIN_VALUE);
        for (String pattern : new String[]{"%.-f", "%.-0f", "%.-1f", "%.-4"}) {
            try {
                String.format(Locale.US, pattern, 10.5);
                throw new AssertionError("JDK-5052416 accepted " + pattern);
            } catch (UnknownFormatConversionException expected) {}
        }
        if (!"10.50".equals(String.format(Locale.US, "%.2f", 10.5)))
            throw new AssertionError("JDK-5052416 valid precision");
    }
}
