import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.ObjectInputStream;
import java.io.ObjectOutputStream;
import java.time.DayOfWeek;
import java.time.LocalDateTime;
import java.time.LocalTime;
import java.time.Month;
import java.time.ZoneId;
import java.time.ZoneOffset;
import java.time.zone.ZoneOffsetTransition;
import java.time.zone.ZoneOffsetTransitionRule;
import java.time.zone.ZoneOffsetTransitionRule.TimeDefinition;
import java.time.zone.ZoneRules;
import java.util.AbstractList;
import java.util.Base64;
import java.util.Collections;

public class ZoneRulesStreamProbe {
    private static class ExternalRules extends AbstractList<ZoneOffsetTransitionRule> {
        final ZoneOffsetTransitionRule[] rules;

        ExternalRules(int length, ZoneOffsetTransitionRule rule) {
            rules = new ZoneOffsetTransitionRule[length];
            for (int i = 0; i < length; i++) rules[i] = rule;
        }

        public int size() { return 1; }
        public ZoneOffsetTransitionRule get(int index) { return rules[index]; }
        public Object[] toArray() { return rules; }
    }

    private static void check(Object value) throws Exception {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(value);
            out.writeObject(value);
        }
        byte[] data = bytes.toByteArray();
        System.out.println(Base64.getEncoder().encodeToString(data));
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(data))) {
            Object copy = in.readObject();
            if (copy != in.readObject() || !copy.equals(value) || !value.equals(copy)
                    || copy.hashCode() != value.hashCode()) throw new AssertionError(value);
        }
    }

    public static void main(String[] args) throws Exception {
        ZoneOffset utc = ZoneOffset.UTC;
        ZoneOffset hour = ZoneOffset.ofHours(1);
        ZoneOffset odd = ZoneOffset.ofTotalSeconds(-125);
        ZoneOffsetTransition change = ZoneOffsetTransition.of(
                LocalDateTime.of(2000, 3, 1, 2, 0), utc, hour);
        ZoneOffsetTransitionRule rule = ZoneOffsetTransitionRule.of(
                Month.OCTOBER, -1, DayOfWeek.SUNDAY, LocalTime.MIDNIGHT, true,
                TimeDefinition.UTC, utc, hour, utc);
        check(utc.getRules());
        check(odd.getRules());
        check(change);
        check(ZoneOffsetTransition.of(LocalDateTime.of(1730, 2, 1, 16, 0, 1), hour, odd));
        check(rule);
        check(ZoneOffsetTransitionRule.of(Month.MARCH, 20, null, LocalTime.of(13, 11, 5),
                false, TimeDefinition.STANDARD, odd, utc, hour));
        check(ZoneRules.of(utc, utc, Collections.emptyList(),
                Collections.singletonList(change), Collections.singletonList(rule)));
        ExternalRules external = new ExternalRules(16, rule);
        ZoneRules snapshot = ZoneRules.of(utc, utc, Collections.emptyList(),
                Collections.singletonList(change), external);
        external.rules[0] = null;
        System.out.println(snapshot.getTransitionRules().size());
        System.out.println(rule.equals(snapshot.getTransitionRules().get(0)));
        try {
            ZoneRules.of(utc, utc, Collections.emptyList(),
                    Collections.singletonList(change), new ExternalRules(17, rule));
            throw new AssertionError("too many rules accepted");
        } catch (IllegalArgumentException expected) {
            System.out.println(expected.getMessage());
        }
        for (String region : new String[] {"Europe/London", "Europe/Paris", "America/New_York"}) {
            System.out.println(region);
            check(ZoneId.of(region).getRules());
        }
    }
}
