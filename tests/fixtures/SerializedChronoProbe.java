import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.ObjectInputStream;
import java.io.ObjectOutputStream;
import java.time.LocalDate;
import java.time.LocalTime;
import java.time.ZoneId;
import java.time.chrono.*;
import java.util.Arrays;

public class SerializedChronoProbe {
    private static void check(Object value) throws Exception {
        ByteArrayOutputStream buffer = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(buffer)) {
            out.writeObject(value);
            out.writeObject(value);
        }
        byte[] data = buffer.toByteArray();
        System.out.println(value.getClass().getName() + " " + Arrays.toString(data));
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(data))) {
            Object result = in.readObject();
            if (result != in.readObject() || !value.equals(result)) {
                throw new AssertionError(value);
            }
            if ((value instanceof Chronology || value instanceof JapaneseEra) && value != result) {
                throw new AssertionError("Singleton not restored");
            }
        }
    }

    public static void main(String[] args) throws Exception {
        for (Chronology chronology : new Chronology[]{
                JapaneseChronology.INSTANCE, HijrahChronology.INSTANCE, MinguoChronology.INSTANCE,
                ThaiBuddhistChronology.INSTANCE, IsoChronology.INSTANCE}) {
            check(chronology);
            ChronoLocalDate date = chronology.date(LocalDate.of(2013, 1, 5));
            check(date);
            ChronoLocalDateTime<?> stamp = date.atTime(LocalTime.of(12, 1, 2, 3));
            check(stamp);
            check(stamp.atZone(ZoneId.of("GMT+01:23")));
            check(chronology.period(3, -4, 26));
        }
        for (JapaneseEra era : JapaneseEra.values()) {
            check(era);
        }
        check(HijrahDate.of(1433, 10, 29));
    }
}
