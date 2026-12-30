import java.time.*;
import java.time.chrono.*;
import java.time.temporal.*;
import java.util.List;

public class ChronoZoneCallbackProbe implements TemporalUnit, TemporalAmount, TemporalAdjuster {
    private final Temporal replacement;

    ChronoZoneCallbackProbe(Temporal replacement) { this.replacement = replacement; }
    public Duration getDuration() { return Duration.ofDays(1); }
    public boolean isDurationEstimated() { return true; }
    public boolean isDateBased() { return true; }
    public boolean isTimeBased() { return false; }
    public long between(Temporal start, Temporal end) { throw new AssertionError(); }
    public long get(TemporalUnit unit) { throw new AssertionError(); }
    public List<TemporalUnit> getUnits() { return java.util.Collections.singletonList(this); }
    public Temporal addTo(Temporal value) { return replacement; }
    public Temporal subtractFrom(Temporal value) { return replacement; }
    public Temporal adjustInto(Temporal value) { return replacement; }

    @SuppressWarnings("unchecked")
    public <R extends Temporal> R addTo(R value, long n) { return (R) replacement; }

    static ChronoZonedDateTime<?> noon(Chronology calendar) {
        return calendar.date(LocalDate.of(2013, 1, 1)).atTime(LocalTime.NOON).atZone(ZoneOffset.UTC);
    }

    public static void main(String[] args) {
        Chronology[] calendars = {JapaneseChronology.INSTANCE, IsoChronology.INSTANCE};
        for (Chronology source : calendars) {
            ChronoZonedDateTime<?> base = noon(source);
            List<ChronoZonedDateTime<?>> dates = new java.util.ArrayList<>();
            dates.add(base.minus(1, ChronoUnit.YEARS));
            dates.add(base);
            dates.add(base.plus(1, ChronoUnit.NANOS));
            for (ChronoZonedDateTime<?> date : dates) {
                System.out.println(date.getChronology().getId() + " " + date.toEpochSecond());
            }
            for (Chronology target : calendars) {
                ChronoZonedDateTime<?> other = noon(target);
                ChronoZoneCallbackProbe callback = new ChronoZoneCallbackProbe(other);
                System.out.println(source.getId() + " -> " + target.getId());
                for (int op = 0; op < 5; op++) {
                    try {
                        ChronoZonedDateTime<?> result;
                        switch (op) {
                            case 0: result = base.minus(1, callback); break;
                            case 1: result = base.plus(1, callback); break;
                            case 2: result = base.minus(callback); break;
                            case 3: result = base.plus(callback); break;
                            default: result = base.with(callback); break;
                        }
                        System.out.println(result == other);
                    } catch (ClassCastException ex) {
                        if (source == target) throw ex;
                        System.out.println("incompatible calendar");
                    }
                }
            }
        }
    }
}
