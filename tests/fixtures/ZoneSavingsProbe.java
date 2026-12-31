import java.time.Instant;
import java.time.ZoneId;
import java.time.ZoneOffset;
import java.time.zone.ZoneRules;

public class ZoneSavingsProbe {
    static void show(ZoneRules rules, Instant instant) {
        System.out.println(rules.getStandardOffset(instant) + " "
                + rules.getDaylightSavings(instant) + " "
                + rules.isDaylightSavings(instant));
    }

    public static void main(String[] args) {
        ZoneOffset fixed = ZoneOffset.of("+05:45");
        ZoneRules fixedRules = ZoneRules.of(fixed);
        show(fixedRules, null);
        System.out.println(fixedRules.getStandardOffset(null) == fixed);
        show(ZoneId.of("Etc/UTC").getRules(), null);
        for (String id : new String[]{"America/New_York", "Australia/Lord_Howe",
                "Europe/Dublin", "Africa/Casablanca", "Asia/Kathmandu"}) {
            ZoneRules rules = ZoneId.of(id).getRules();
            System.out.println(id);
            show(rules, Instant.parse("2024-01-01T00:00:00Z"));
            show(rules, Instant.parse("2024-03-20T00:00:00Z"));
            show(rules, Instant.parse("2024-07-01T00:00:00Z"));
        }

        for (String id : new String[]{"Africa/Casablanca", "Africa/El_Aaiun"}) {
            ZoneRules rules = ZoneId.of(id).getRules();
            Instant winter = Instant.parse("2037-10-05T00:00:00Z");
            Instant summer = Instant.parse("2038-11-08T00:00:00Z");
            System.out.println(rules.getOffset(winter));
            System.out.println(rules.nextTransition(winter));
            System.out.println(rules.getOffset(summer));
            show(rules, summer);
        }
        ZoneRules ny = ZoneId.of("America/New_York").getRules();
        show(ny, Instant.parse("2024-03-10T06:59:59.999999999Z"));
        show(ny, Instant.parse("2024-03-10T07:00:00Z"));
        show(ny, Instant.parse("2024-11-03T05:59:59.999999999Z"));
        show(ny, Instant.parse("2024-11-03T06:00:00Z"));
        show(ny, Instant.parse("1880-06-15T12:00:00Z"));
        show(ny, Instant.parse("+12000-07-01T09:00:00Z"));
        try { System.out.println(ny.getStandardOffset(null)); }
        catch (NullPointerException expected) { System.out.println("null standard"); }
        try { System.out.println(ny.getDaylightSavings(null)); }
        catch (NullPointerException expected) { System.out.println("null savings"); }
        try { System.out.println(ny.isDaylightSavings(null)); }
        catch (NullPointerException expected) { System.out.println("null predicate"); }
    }
}
