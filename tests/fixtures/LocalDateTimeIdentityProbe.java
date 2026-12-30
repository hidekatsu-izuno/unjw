import java.time.*;
import java.time.temporal.*;

public class LocalDateTimeIdentityProbe {
    private static void same(Object expected, Object actual) {
        if (expected != actual) throw new AssertionError(expected + " != " + actual);
    }

    public static void main(String[] args) {
        for (int hour = 0; hour < 24; hour++) {
            LocalTime time = LocalTime.of(hour, 0);
            same(time, LocalTime.of(hour, 0, 0));
            same(time, LocalTime.of(hour, 0, 0, 0));
            same(time, LocalTime.ofSecondOfDay(hour * 3600L));
            same(time, LocalTime.ofNanoOfDay(hour * 3600000000000L));
            same(time, LocalTime.of(hour, 1).withMinute(0));
        }
        same(LocalTime.MIDNIGHT, LocalTime.of(0, 0));
        same(LocalTime.NOON, LocalTime.of(12, 0));

        LocalDateTime t = LocalDateTime.of(2024, 2, 29, 12, 30, 40, 123456789);
        same(t, t.withDayOfMonth(29).withDayOfYear(60).withHour(12)
                .withMinute(30).withSecond(40).withNano(123456789));
        same(t, t.plusDays(0).minusMonths(0).plusHours(0).minusNanos(0));
        same(t, t.plus(0, ChronoUnit.DAYS).minus(0, ChronoUnit.MINUTES));
        same(t, t.plus(Period.ZERO).minus(Period.ZERO));
        same(t.toLocalDate(), t.plusSeconds(1).toLocalDate());
        same(t.toLocalTime(), t.plusMinutes(1440).toLocalTime());
        same(t.toLocalTime(), t.minusNanos(86400000000000L).toLocalTime());
        same(t.toLocalTime(), t.plus(1, ChronoUnit.DAYS).toLocalTime());
        same(t.toLocalDate(), t.minus(1, ChronoUnit.NANOS).toLocalDate());
        LocalDateTime midnight = t.with(LocalTime.of(23, 59, 59, 999999999)).plusNanos(1);
        same(LocalTime.MIDNIGHT, midnight.toLocalTime());
        same(LocalTime.NOON, midnight.minusHours(12).toLocalTime());
        same(LocalTime.NOON, t.with(LocalTime.of(12, 0, 0, 1)).withNano(0).toLocalTime());
        System.out.println(midnight);
        System.out.println(t.with(ChronoField.EPOCH_DAY, t.toLocalDate().toEpochDay()) == t);
        System.out.println(t.with(ChronoField.NANO_OF_DAY, t.toLocalTime().toNanoOfDay()) == t);
    }
}
