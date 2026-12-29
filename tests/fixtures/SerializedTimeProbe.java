import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.ObjectInputStream;
import java.io.ObjectOutputStream;
import java.time.*;
import java.util.Arrays;

public class SerializedTimeProbe {
    private static void check(Object original) throws Exception {
        ByteArrayOutputStream buffer = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(buffer)) {
            out.writeObject(original);
            out.writeObject(original);
        }
        byte[] bytes = buffer.toByteArray();
        System.out.println(original.getClass().getName() + " " + Arrays.toString(bytes));
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes))) {
            Object restored = in.readObject();
            if (!original.equals(restored) || restored != in.readObject()) {
                throw new AssertionError(original);
            }
        }
    }

    public static void main(String[] args) throws Exception {
        check(Duration.ofSeconds(-12345678900L, 987654321));
        check(Duration.ZERO);
        check(Instant.ofEpochSecond(-10000000000L, 123456789));
        check(Instant.MAX);
        check(LocalDate.MIN);
        check(LocalDate.of(2024, 2, 29));
        check(LocalTime.MIDNIGHT);
        check(LocalTime.of(23, 0));
        check(LocalTime.of(23, 59));
        check(LocalTime.of(23, 59, 59));
        check(LocalTime.of(0, 0, 0, 1));
        check(LocalTime.MAX);
        LocalDateTime dateTime = LocalDateTime.of(2024, 10, 27, 2, 30);
        check(dateTime);
        check(LocalDateTime.MAX);
        ZoneOffset seconds = ZoneOffset.ofTotalSeconds(-3723);
        ZoneId paris = ZoneId.of("Europe/Paris");
        check(dateTime.atZone(paris));
        check(dateTime.atZone(seconds));
        check(paris);
        check(seconds);
        check(OffsetTime.of(LocalTime.NOON, seconds));
        check(OffsetTime.MAX);
        check(dateTime.atOffset(ZoneOffset.ofHours(-9)));
        check(OffsetDateTime.MIN);
        check(Year.of(-2000));
        check(YearMonth.of(-12345, 12));
        check(MonthDay.of(2, 29));
        check(Period.of(3, -14, 100000));
        check(Period.ZERO);
    }
}
