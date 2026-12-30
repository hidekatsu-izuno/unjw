import java.time.*;
import java.time.chrono.*;
import java.time.temporal.*;
import java.util.List;

public class ChronoAdjustmentProbe implements TemporalAmount, TemporalAdjuster {
    final Temporal value;
    ChronoAdjustmentProbe(Temporal value) { this.value = value; }
    public long get(TemporalUnit unit) { throw new UnsupportedTemporalTypeException(unit.toString()); }
    public List<TemporalUnit> getUnits() { return List.of(); }
    public Temporal addTo(Temporal t) { return value; }
    public Temporal subtractFrom(Temporal t) { return value; }
    public Temporal adjustInto(Temporal t) { return value; }

    public static void main(String[] args) {
        ChronoLocalDateTime<?> base = MinguoDate.of(102, 1, 1).atTime(LocalTime.NOON);
        for (Temporal t : new Temporal[]{base, JapaneseDate.from(base).atTime(LocalTime.NOON),
                LocalDateTime.from(base)}) {
            ChronoAdjustmentProbe p = new ChronoAdjustmentProbe(t);
            for (int op = 0; op < 3; op++) {
                try {
                    System.out.println(op == 0 ? base.with(p) : op == 1 ? base.plus(p) : base.minus(p));
                } catch (ClassCastException expected) {
                    System.out.println("incompatible calendar");
                }
            }
        }
    }
}
