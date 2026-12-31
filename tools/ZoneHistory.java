// Use OpenJDK 25.0.2 (tzdb 2025b).
// tools/low-load java tools/ZoneHistory.java src/runtime_data
import java.io.*;
import java.nio.file.*;
import java.time.*;
import java.time.zone.*;
import java.util.*;

class ZoneHistory {
    record Type(int seconds, boolean daylight) {
        String name() {
            return seconds % 3600 == 0 ? String.format(Locale.ROOT, "%+03d", seconds / 3600) : "LMT";
        }
    }

    static Type type(ZoneRules rules, Instant instant) {
        return new Type(rules.getOffset(instant).getTotalSeconds(), rules.isDaylightSavings(instant));
    }

    static void header(DataOutputStream out, int count, int types, int chars) throws IOException {
        out.writeBytes("TZif2");
        out.write(new byte[15 + 3 * 4]); // reserved and three unused counts
        out.writeInt(count);
        out.writeInt(types);
        out.writeInt(chars);
    }

    public static void main(String[] args) throws IOException {
        for (String id : List.of("Africa/Casablanca", "Africa/El_Aaiun")) {
            var rules = ZoneRulesProvider.getVersions(id).get("2025b");
            if (rules == null || !rules.getTransitionRules().isEmpty())
                throw new IllegalStateException("Expected finite tzdb 2025b history for " + id);
            var transitions = rules.getTransitions();
            var types = new ArrayList<Type>();
            types.add(type(rules, transitions.getFirst().getInstant().minusSeconds(1)));
            for (var change : transitions) {
                var type = type(rules, change.getInstant());
                if (!types.contains(type)) types.add(type);
            }
            Path file = Path.of(args[0], id.replace('/', '-') + ".tzif");
            try (var out = new DataOutputStream(Files.newOutputStream(file))) {
                // Slim TZif v2, empty 32-bit compatibility block.
                header(out, 0, 1, 4);
                out.write(new byte[6]);
                out.writeBytes("UTC\0");
                header(out, transitions.size(), types.size(), 4 * types.size());
                for (var change : transitions) out.writeLong(change.toEpochSecond());
                for (var change : transitions) out.writeByte(types.indexOf(type(rules, change.getInstant())));
                for (int i = 0; i < types.size(); i++) {
                    out.writeInt(types.get(i).seconds());
                    out.writeBoolean(types.get(i).daylight());
                    out.writeByte(4 * i);
                }
                for (var type : types) out.writeBytes(type.name() + "\0");
                out.writeBytes("\n\n"); // the last offset remains in effect
            }
        }
    }
}
