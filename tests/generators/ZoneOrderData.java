import java.io.BufferedWriter;
import java.io.OutputStreamWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.text.DateFormatSymbols;
import java.util.Map;
import java.util.StringJoiner;
import java.util.TreeMap;
import java.util.TreeSet;
import java.util.zip.Deflater;
import java.util.zip.DeflaterOutputStream;

// Run on the reference JDK. DateTimeFormatterBuilder applies preferred
// regions in this order, independently of the input Set's iteration order.
public class ZoneOrderData {
    public static void main(String[] args) throws Exception {
        Map<String, TreeSet<String>> profiles = new TreeMap<>();
        for (var locale : DateFormatSymbols.getAvailableLocales()) {
            var ids = new StringJoiner("\t");
            for (var row : DateFormatSymbols.getInstance(locale).getZoneStrings()) {
                ids.add(row[0]);
            }
            profiles.computeIfAbsent(ids.toString(), key -> new TreeSet<>()).add(locale.toLanguageTag());
        }
        try (var output = new BufferedWriter(new OutputStreamWriter(new DeflaterOutputStream(
                Files.newOutputStream(Path.of(args[0])), new Deflater(Deflater.BEST_COMPRESSION)),
                StandardCharsets.UTF_8))) {
            for (var entry : profiles.entrySet()) {
                output.write(String.join(",", entry.getValue()));
                output.write('\t');
                output.write(entry.getKey());
                output.write('\n');
            }
        }
    }
}
