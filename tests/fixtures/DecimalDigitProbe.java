import java.text.DecimalFormat;
import java.text.DecimalFormatSymbols;
import java.text.FieldPosition;
import java.text.ParsePosition;
import java.util.Locale;

public class DecimalDigitProbe {
    private static void check(char zero, String pattern, long value) {
        DecimalFormatSymbols symbols = DecimalFormatSymbols.getInstance(Locale.US);
        symbols.setZeroDigit(zero);
        DecimalFormat format = new DecimalFormat(pattern, symbols);
        FieldPosition fraction = new FieldPosition(1);
        String text = format.format(value, new StringBuffer(), fraction).toString();
        for (int i = 0; i < text.length(); i++) {
            System.out.print((int) text.charAt(i) + " ");
        }
        ParsePosition at = new ParsePosition(0);
        Number parsed = format.parse(text, at);
        System.out.println("fraction=" + fraction.getBeginIndex() + "-" + fraction.getEndIndex()
                + " parsed=" + parsed + "@" + at.getIndex());
    }

    public static void main(String[] args) {
        StringBuilder pattern = new StringBuilder();
        for (int i = 0; i < 309; i++) pattern.append('0');
        DecimalFormat wide = new DecimalFormat(pattern + "E0", DecimalFormatSymbols.getInstance(Locale.US));
        System.out.println(wide.format(9.25));
        System.out.println(wide.format(1.0));
        for (char zero : new char[] {0xd7ff, 0xd800, 0xdfff, 0xffff, 'A', '0'}) {
            check(zero, "#,##0.00", 1203);
            check(zero, "0.00E00", 12500);
        }
    }
}
