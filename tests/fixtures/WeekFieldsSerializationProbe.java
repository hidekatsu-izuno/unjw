import java.io.*;
import java.time.DayOfWeek;
import java.time.temporal.WeekFields;
import java.util.Arrays;

public class WeekFieldsSerializationProbe {
    private static byte[] encode(WeekFields fields) throws IOException {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(fields);
        }
        return bytes.toByteArray();
    }

    private static Object decode(byte[] bytes) throws Exception {
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes))) {
            return in.readObject();
        }
    }

    private static void reject(byte[] bytes) throws Exception {
        try {
            decode(bytes);
            throw new AssertionError("Invalid week definition accepted");
        } catch (InvalidObjectException expected) {
            System.out.println(expected.getMessage());
        }
    }

    public static void main(String[] args) throws Exception {
        int checksum = 0;
        for (DayOfWeek day : DayOfWeek.values()) {
            for (int minimum = 1; minimum <= 7; minimum++) {
                WeekFields fields = WeekFields.of(day, minimum);
                fields.weekOfYear();
                byte[] bytes = encode(fields);
                checksum = 31 * checksum + Arrays.hashCode(bytes);
                if (decode(bytes) != fields) throw new AssertionError(fields);
            }
        }
        System.out.println(checksum);
        byte[] bytes = encode(WeekFields.of(DayOfWeek.MONDAY, 7));
        // Java serialization places the int at bytes 105..108, then the enum.
        bytes[108] = 5;
        if (decode(bytes) != WeekFields.of(DayOfWeek.MONDAY, 5)) throw new AssertionError();
        bytes[108] = 0;
        reject(bytes);
        bytes[108] = 8;
        reject(bytes);
        bytes[108] = 7;
        bytes[109] = ObjectStreamConstants.TC_NULL;
        reject(Arrays.copyOf(bytes, 110));
    }
}
