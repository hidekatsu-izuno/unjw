import java.math.RoundingMode;
import java.text.DecimalFormat;
import java.text.DecimalFormatSymbols;
import java.text.NumberFormat;
import java.util.Currency;
import java.util.Locale;

public class DecimalRoundingProbe {
    public static void main(String[] args) {
        NumberFormat format = NumberFormat.getNumberInstance(Locale.US);
        format.setMaximumFractionDigits(1);
        System.out.println(format.getRoundingMode());
        for (RoundingMode mode : RoundingMode.values()) {
            format.setRoundingMode(mode);
            System.out.println(format.getRoundingMode());
            for (double v : new double[]{1.25, -1.25, 1.29, -1.21, 0.1, -0.1, 0.3, -0.3, 0.0, -0.0}) {
                try {
                    System.out.println(format.format(v));
                } catch (ArithmeticException error) {
                    System.out.println(error.getMessage());
                }
            }
        }
        for (Locale locale : new Locale[]{Locale.FRANCE, Locale.US, Locale.JAPAN}) {
            NumberFormat money = NumberFormat.getCurrencyInstance(locale);
            NumberFormat copy = (NumberFormat) money.clone();
            System.out.println(money.getCurrency() + "/" + money.format(42));
            for (String code : new String[]{"EUR", "USD", "JPY"}) {
                Currency currency = Currency.getInstance(code);
                copy.setCurrency(currency);
                System.out.println((copy.getCurrency() == currency) + "/" + copy.format(42));
                DecimalFormatSymbols symbols = DecimalFormatSymbols.getInstance(locale);
                symbols.setCurrency(currency);
                System.out.println(symbols.getCurrency() + "/" + symbols.getCurrencySymbol());
            }
            System.out.println(money.getCurrency() + "/" + money.format(42));
        }
        try { format.setRoundingMode(null); }
        catch (NullPointerException expected) { System.out.println("null mode"); }
        try { format.setCurrency(null); }
        catch (NullPointerException expected) { System.out.println("null currency"); }
    }
}
