import java.text.DecimalFormat;
import java.text.NumberFormat;
import java.text.spi.NumberFormatProvider;
import java.util.Locale;
import java.util.ServiceLoader;

public final class TextSpiStateProbe {
    public static final class Numbers extends NumberFormatProvider {
        static int created;
        private final int id = ++created;
        private int calls;

        public Locale[] getAvailableLocales() { return new Locale[]{Locale.US}; }
        public NumberFormat getNumberInstance(Locale locale) {
            System.out.println("provider=" + id + " call=" + ++calls);
            return new DecimalFormat("000");
        }
        public NumberFormat getIntegerInstance(Locale l) { return getNumberInstance(l); }
        public NumberFormat getPercentInstance(Locale l) { return getNumberInstance(l); }
        public NumberFormat getCurrencyInstance(Locale l) { return getNumberInstance(l); }
    }

    public static void main(String[] args) {
        System.setProperty("java.locale.providers", "SPI,CLDR");
        Locale.setDefault(Locale.Category.FORMAT, Locale.US);
        System.out.println(NumberFormat.getNumberInstance(Locale.US).format(5L));
        System.out.println(NumberFormat.getIntegerInstance(Locale.US).format(6L));
        System.out.println(NumberFormat.getCurrencyInstance().format(7L));
        System.out.println(NumberFormat.getPercentInstance(Locale.US).format(8L));
        NumberFormat.getAvailableLocales();
        Locale.getAvailableLocales();
        System.out.println("created=" + Numbers.created);
        ServiceLoader<NumberFormatProvider> separate = ServiceLoader.load(NumberFormatProvider.class);
        separate.iterator().next().getNumberInstance(Locale.US);
        separate.reload();
        separate.iterator().next().getNumberInstance(Locale.US);
        System.out.println(NumberFormat.getNumberInstance(Locale.US).format(9L));
        System.out.println("created=" + Numbers.created);
    }
}
