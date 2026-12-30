import java.time.LocalDate;
import java.time.Period;
import java.time.temporal.*;
import java.util.List;

public class LocalDateIdentityProbe {
    static final class ZeroDays implements TemporalAmount {
        public long get(TemporalUnit unit) {
            if (unit != ChronoUnit.DAYS) throw new UnsupportedTemporalTypeException("unit");
            return 0;
        }
        public List<TemporalUnit> getUnits() { return List.of(ChronoUnit.DAYS); }
        public Temporal addTo(Temporal date) { return date.plus(0, ChronoUnit.DAYS); }
        public Temporal subtractFrom(Temporal date) { return date.minus(0, ChronoUnit.DAYS); }
    }

    public static void main(String[] args) {
        LocalDate date = LocalDate.of(2024, 2, 29);
        for (ChronoField field : ChronoField.values()) {
            if (date.isSupported(field)) {
                LocalDate same = date.with(field, date.getLong(field));
                System.out.println(field + " " + (same == date));
            }
        }
        for (ChronoUnit unit : ChronoUnit.values()) {
            if (date.isSupported(unit)) {
                System.out.println(unit + " " + (date.plus(0, unit) == date)
                        + " " + (date.minus(0, unit) == date));
            }
        }
        for (TemporalAmount amount : new TemporalAmount[]{Period.ZERO, new ZeroDays()}) {
            System.out.println((date.plus(amount) == date) + " " + (date.minus(amount) == date));
        }
        System.out.println(date.plus(1, ChronoUnit.DAYS));
        System.out.println(date.with(ChronoField.YEAR, 2023));
        try {
            date.plus(0, ChronoUnit.HOURS);
            throw new AssertionError("Unsupported unit accepted");
        } catch (UnsupportedTemporalTypeException expected) {
            System.out.println(expected.getMessage());
        }
    }
}
