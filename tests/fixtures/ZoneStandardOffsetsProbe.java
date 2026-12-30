import java.time.*;
import java.time.zone.ZoneRules;

public class ZoneStandardOffsetsProbe {
    public static void main(String[] args) {
        for (String id : new String[]{"Europe/London", "Europe/Paris", "Europe/Dublin", "Africa/Casablanca"}) {
            ZoneRules rules = ZoneId.of(id).getRules();
            for (int year : new int[]{1840, 1900, 1940, 1941, 1944, 1945, 1969, 1972, 2024}) {
                for (int month : new int[]{1, 7}) {
                    Instant t = LocalDate.of(year, month, 1).atStartOfDay().toInstant(ZoneOffset.UTC);
                    System.out.println(id + "/" + t + "/" + rules.getStandardOffset(t));
                }
            }
        }
        ZoneRules london = ZoneId.of("Europe/London").getRules();
        Instant last = london.getTransitionRules().get(1).createTransition(Year.MAX_VALUE).getInstant();
        System.out.println(london.nextTransition(last));
    }
}
