// Regenerate with the reference JDK:
// tools/low-load java --add-opens java.base/java.time.zone=ALL-UNNAMED tools/ZoneStandardOffsets.java src/runtime_data/zone-standard-offsets.txt
import java.nio.file.*;
import java.time.*;
import java.time.zone.ZoneRules;
import java.util.*;

class ZoneStandardOffsets {
    public static void main(String[] args) throws Exception {
        // A change of standard offset need not move the wall clock. The public
        // transition list only describes wall-clock changes.
        var field = ZoneRules.class.getDeclaredField("standardTransitions");
        field.setAccessible(true);
        var groups = new TreeMap<String, List<String>>();
        for (String id : new TreeSet<>(ZoneId.getAvailableZoneIds())) {
            ZoneRules rules = ZoneId.of(id).getRules();
            StringBuilder line = new StringBuilder();
            line.append(rules.getStandardOffset(Instant.MIN).getTotalSeconds());
            for (long second : (long[]) field.get(rules)) {
                int offset = rules.getStandardOffset(Instant.ofEpochSecond(second)).getTotalSeconds();
                line.append(' ').append(second).append(',').append(offset);
            }
            groups.computeIfAbsent(line.toString(), k -> new ArrayList<>()).add(id);
        }
        try (var out = Files.newBufferedWriter(Path.of(args[0]))) {
            for (var entry : groups.entrySet()) {
                out.write(entry.getKey() + "|" + String.join(" ", entry.getValue()) + "\n");
            }
        }
    }
}
