import java.lang.module.ModuleFinder;
import java.util.Collections;
import java.util.Currency;
import java.util.Locale;

public class DefinedCollectionStateProbe extends ClassLoader {
    public static class Reader {
        public static Object[] values() {
            return new Object[] {
                Currency.getInstance("JPY"), Currency.getInstance("USD"),
                Collections.emptyNavigableMap(), Collections.emptySortedSet(),
                ModuleFinder.ofSystem()
            };
        }
    }

    private Object[] read() throws Exception {
        try (var stream = getResourceAsStream("Reader.bin")) {
            byte[] bytes = stream.readAllBytes();
            var reader = defineClass("DefinedCollectionStateProbe$Reader", bytes, 0, bytes.length);
            return (Object[]) reader.getMethod("values").invoke(null);
        }
    }

    public static void main(String[] args) throws Exception {
        var usd = Currency.getInstance(Locale.US);
        var first = new DefinedCollectionStateProbe().read();
        Object[] main = {
            Currency.getInstance(Locale.JAPAN), usd,
            Collections.emptySortedMap(), Collections.emptyNavigableSet(),
            ModuleFinder.ofSystem()
        };
        var second = new DefinedCollectionStateProbe().read();
        for (int i = 0; i < main.length; i++) {
            if (main[i] == null || first[i] == null || second[i] == null) throw new AssertionError(i);
            System.out.println(i + " " + (first[i] == main[i]) + " " + (first[i] == second[i]));
        }
        System.out.println(((Currency) first[0]).getCurrencyCode() + "/" + usd.getCurrencyCode());
    }
}
