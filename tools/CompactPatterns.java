// Compile with javac --release 17. Run once per supported JDK (17, 21, 25)
// with --add-opens java.base/java.text=ALL-UNNAMED and concatenate stdout
// in release order into src/runtime_data/compact-formats.tsv.
import java.text.CompactNumberFormat;
import java.text.NumberFormat;
import java.util.*;

public class CompactPatterns {
    public static void main(String[] args) throws Exception {
        var patterns = CompactNumberFormat.class.getDeclaredField("compactPatterns");
        var rules = CompactNumberFormat.class.getDeclaredField("pluralRules");
        patterns.setAccessible(true);
        rules.setAccessible(true);
        int release = Runtime.version().feature();
        for (var style : NumberFormat.Style.values()) {
            Map<String, Set<String>> groups = new TreeMap<>();
            for (Locale locale : NumberFormat.getAvailableLocales()) {
                var f = NumberFormat.getCompactNumberInstance(locale, style);
                String data = rules.get(f) + "\t" + String.join("\t", (String[]) patterns.get(f));
                groups.computeIfAbsent(data, ignored -> new TreeSet<>()).add(locale.toLanguageTag());
            }
            groups.forEach((data, tags) -> System.out.println(release + "\t" + style + "\t"
                    + String.join(",", tags) + "\t" + data));
        }
    }
}
