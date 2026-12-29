import java.io.*;
import java.time.*;
import java.util.Arrays;

public class SerializedClockProbe {
    public static void main(String[] args) throws Exception {
        ZoneId zone = ZoneId.of("Europe/Paris");
        Clock fixed = Clock.fixed(Instant.ofEpochSecond(1000, 1234), zone);
        for (Clock clock : new Clock[]{Clock.systemUTC(), Clock.system(zone), fixed,
                Clock.offset(fixed, Duration.ofSeconds(3)), Clock.tick(fixed, Duration.ofMinutes(1))}) {
            ByteArrayOutputStream bytes = new ByteArrayOutputStream();
            try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
                out.writeObject(clock);
            }
            System.out.println(Arrays.toString(bytes.toByteArray()));
            try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
                Clock copy = (Clock) in.readObject();
                System.out.println(copy.equals(clock) + "/" + copy.getZone());
            }
        }
    }
}
