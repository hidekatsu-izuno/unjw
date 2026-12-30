import java.time.Instant;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.LocalTime;
import java.time.OffsetDateTime;
import java.time.OffsetTime;
import java.time.ZoneId;
import java.time.ZoneOffset;
import java.time.temporal.Temporal;
import java.time.temporal.TemporalAdjuster;

public final class OffsetValuesProbe {
    private static void error(Runnable action) {
        try {
            action.run();
            System.out.println("ok");
        } catch (RuntimeException error) {
            System.out.println(error.getClass().getSimpleName() + ":" + error.getMessage());
        }
    }

    public static void main(String[] ignored) {
        ZoneOffset offset = ZoneOffset.of("+05:45");
        LocalDate date = LocalDate.of(2000, 2, 29);
        LocalTime time = LocalTime.of(0, 1, 2, 1234);
        LocalDateTime local = LocalDateTime.of(date, time);
        OffsetDateTime value = OffsetDateTime.of(date, time, offset);
        OffsetDateTime wrapped = OffsetDateTime.of(local, offset);
        System.out.println((wrapped.toLocalDateTime() == local)
                + ":" + (wrapped.toLocalDate() == date) + ":" + (wrapped.toLocalTime() == time)
                + ":" + (value.withOffsetSameLocal(ZoneOffset.UTC).toLocalDateTime() == value.toLocalDateTime()));
        System.out.println(value + ":" + value.toInstant() + ":" + value.toZonedDateTime() + ":" + value.hashCode());
        System.out.println(value.getYear() + ":" + value.getMonthValue() + ":" + value.getMonth()
                + ":" + value.getDayOfMonth() + ":" + value.getDayOfYear() + ":" + value.getDayOfWeek()
                + ":" + value.getHour() + ":" + value.getMinute() + ":" + value.getSecond() + ":" + value.getNano());
        System.out.println(value.equals(OffsetDateTime.of(local, offset)) + ":"
                + value.equals(OffsetDateTime.of(2000, 2, 29, 0, 1, 2, 1234, offset))
                + ":" + ((Object) value instanceof Temporal) + ":" + ((Object) value instanceof TemporalAdjuster));
        OffsetDateTime same = OffsetDateTime.ofInstant(value.toInstant(), ZoneOffset.UTC);
        System.out.println(same.toLocalDateTime() + ":" + value.toZonedDateTime().toOffsetDateTime().toLocalDateTime());
        OffsetDateTime before = OffsetDateTime.ofInstant(value.toInstant().minusNanos(2), ZoneOffset.UTC);
        System.out.println(value.isEqual(same) + ":" + value.equals(same) + ":" + value.isAfter(before)
                + ":" + before.isBefore(value) + ":" + value.compareTo(same) + ":" + value.compareTo(before));
        System.out.println(OffsetDateTime.ofInstant(Instant.parse("2024-11-03T06:30:00.012345678Z"),
                ZoneId.of("America/New_York")));

        OffsetTime clock = value.toOffsetTime();
        OffsetTime sameClock = OffsetTime.of(3, 16, 2, 1234, ZoneOffset.of("+09:00"));
        System.out.println(clock + ":" + clock.hashCode() + ":" + clock.equals(OffsetTime.of(time, offset))
                + ":" + clock.atDate(date).equals(value) + ":" + (clock instanceof Temporal));
        System.out.println(clock.getHour() + ":" + clock.getMinute() + ":" + clock.getSecond() + ":" + clock.getNano());
        System.out.println(clock.isEqual(sameClock) + ":" + clock.equals(sameClock)
                + ":" + clock.compareTo(sameClock) + ":" + sameClock.compareTo(clock));
        OffsetTime laterClock = OffsetTime.of(0, 1, 2, 1235, offset);
        System.out.println(clock.isBefore(laterClock) + ":" + laterClock.isAfter(clock));
        error(() -> OffsetDateTime.of((LocalDateTime) null, offset));
        error(() -> OffsetDateTime.of(local, null));
        error(() -> OffsetTime.of((LocalTime) null, offset));
        error(() -> OffsetDateTime.ofInstant(Instant.MAX, ZoneOffset.UTC));
    }
}
