import java.text.DecimalFormat;
import java.text.DecimalFormatSymbols;
import java.util.Locale;

public class OpenJdkNumberSymbolsProbe {
    static DecimalFormatSymbols symbols(String tag) {
        return DecimalFormatSymbols.getInstance(Locale.forLanguageTag(tag));
    }

    static void check(String locale, String nu, char zero) {
        DecimalFormatSymbols latn = symbols(locale);
        DecimalFormatSymbols actual = symbols(locale + "-u-nu-" + nu);
        if (actual.getZeroDigit() != zero
            || actual.getDecimalSeparator() != latn.getDecimalSeparator()
            || actual.getGroupingSeparator() != latn.getGroupingSeparator()
            || actual.getMonetaryDecimalSeparator() != latn.getMonetaryDecimalSeparator())
            throw new AssertionError("JDK-8190402 " + locale + " " + nu);
    }

    public static void main(String[] args) {
        check("de-DE", "deva", '०');
        check("fr-FR", "thai", '๐');
        check("en-US", "deva", '०');
        String formatted = new DecimalFormat("#,##0.00", symbols("de-DE-u-nu-deva")).format(1234.5);
        if (!"१.२३४,५०".equals(formatted)) throw new AssertionError("JDK-8190402 " + formatted);
        if (symbols("de-DE-u-nu-arab").getDecimalSeparator() != '\u066b')
            throw new AssertionError("JDK-8190402 Arabic separator");
    }
}
