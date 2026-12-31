import java.sql.Date;
import java.sql.Time;
import java.sql.Timestamp;
import java.time.Instant;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.LocalTime;
import java.util.TimeZone;

public final class SqlDateTimeProbe {
    private static void error(Runnable code) {
        try {
            code.run();
            throw new AssertionError("expected SQL datetime exception");
        } catch (IllegalArgumentException | UnsupportedOperationException actual) {
            System.out.println(actual.getClass().getSimpleName() + ":" + actual.getMessage());
        }
    }

    public static void main(String[] args) {
        TimeZone.setDefault(TimeZone.getTimeZone(args.length == 0 ? "America/New_York" : args[0]));
        // Invalid month-end dates are covered separately by OpenJdkSqlProbe (JDK-8222249).
        Date date = Date.valueOf("2024-2-29");
        System.out.println("date=" + date + ":" + date.toLocalDate() + ":" + date.getTime());
        Date old = Date.valueOf(LocalDate.of(1582, 10, 10));
        System.out.println("cutover=" + old + ":" + old.toLocalDate());
        date.setTime(-1);
        System.out.println("reset-date=" + date + ":" + date.getTime());

        Time time = Time.valueOf("+24:-2:60");
        System.out.println("time=" + time + ":" + time.toLocalTime() + ":" + time.getTime());
        Time local = Time.valueOf(LocalTime.of(15, 30, 1, 123_000_000));
        System.out.println("local-time=" + local + ":" + local.toLocalTime().getNano());

        Timestamp stamp = new Timestamp(-1);
        System.out.println("stamp=" + stamp + ":" + stamp.getTime() + ":"
                + stamp.getNanos() + ":" + stamp.toInstant());
        stamp.setNanos(777_123_456);
        System.out.println("fraction=" + stamp + ":" + stamp.getTime() + ":"
                + stamp.toLocalDateTime().getNano());
        Timestamp sameMillis = Timestamp.from(Instant.ofEpochSecond(-1, 777_000_000));
        java.util.Date plain = new java.util.Date(stamp.getTime());
        System.out.println("compare=" + stamp.after(sameMillis) + ":" + stamp.compareTo(plain)
                + ":" + stamp.equals(plain) + ":" + plain.equals(stamp) + ":"
                + (stamp.hashCode() == plain.hashCode()));

        Timestamp wall = Timestamp.valueOf(" 2024-11-03 1:30:01.1200 ");
        Timestamp rebuilt = Timestamp.valueOf(LocalDateTime.of(2024, 11, 3, 1, 30, 1, 120_000_000));
        System.out.println("wall=" + wall + ":" + wall.equals(rebuilt) + ":" + wall.toInstant()
                + ":" + (wall.compareTo((java.util.Date) ((Timestamp) wall.clone())) == 0));
        Timestamp extreme = new Timestamp(Long.MIN_VALUE);
        System.out.println("extreme=" + extreme.getTime() + ":" + extreme.getNanos());

        error(() -> date.toInstant());
        error(() -> local.getYear());
        error(() -> stamp.setNanos(1_000_000_000));
        error(() -> Date.valueOf("2024-13-1"));
        error(() -> Time.valueOf("11:xx:00"));
        error(() -> Timestamp.valueOf("not a timestamp"));
        try {
            System.out.println("instant-limit=" + Timestamp.from(Instant.MAX).getTime());
        } catch (IllegalArgumentException actual) {
            System.out.println(actual.getClass().getSimpleName() + ":" + actual.getMessage());
        }
    }
}
