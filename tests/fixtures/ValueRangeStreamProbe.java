import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.InvalidObjectException;
import java.io.ObjectInputStream;
import java.io.ObjectOutputStream;
import java.time.temporal.ValueRange;
import java.util.Base64;

public class ValueRangeStreamProbe {
    private static ValueRange read(byte[] bytes) throws Exception {
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes))) {
            return (ValueRange) in.readObject();
        }
    }

    private static byte[] roundTrip(ValueRange value) throws Exception {
        ByteArrayOutputStream buffer = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(buffer)) {
            out.writeObject(value);
        }
        byte[] bytes = buffer.toByteArray();
        System.out.println(Base64.getEncoder().encodeToString(bytes));
        if (!value.equals(read(bytes))) throw new AssertionError(value);
        return bytes;
    }

    private static void reject(byte[] bytes, int offset, int replacement) throws Exception {
        byte[] copy = bytes.clone();
        copy[copy.length - offset] = (byte) replacement;
        try {
            throw new AssertionError(read(copy));
        } catch (InvalidObjectException expected) {
            System.out.println(expected.getMessage());
        }
    }

    public static void main(String[] args) throws Exception {
        roundTrip(ValueRange.of(Long.MIN_VALUE, -1, 0, Long.MAX_VALUE));
        byte[] bytes = roundTrip(ValueRange.of(10, 20, 30, 40));
        // The stream ends with maxLargest, maxSmallest, minLargest, minSmallest.
        reject(bytes, 1, 21);
        reject(bytes, 17, 41);
        reject(bytes, 9, 41);
    }
}
