import java.io.*;
import java.util.Base64;
import java.util.Random;
import java.util.concurrent.ThreadLocalRandom;

public class RandomSerializationProbe {
    private static byte[] encode(Object value) throws IOException {
        ByteArrayOutputStream buffer = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(buffer)) {
            out.writeObject(value);
        }
        return buffer.toByteArray();
    }

    private static Object decode(byte[] bytes) throws Exception {
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes))) {
            return in.readObject();
        }
    }

    public static void main(String[] args) throws Exception {
        Random random = new Random(123456789L);
        random.nextLong();
        byte[] bytes = encode(random);
        System.out.println(Base64.getEncoder().encodeToString(bytes));
        Random restored = (Random) decode(bytes);
        if (restored == random || restored.nextLong() != random.nextLong())
            throw new AssertionError();
        random.nextGaussian();
        restored = (Random) decode(encode(random));
        if (restored.nextGaussian() != random.nextGaussian() || restored.nextInt() != random.nextInt())
            throw new AssertionError();

        // The final long before TC_ENDBLOCKDATA is the stored seed.
        bytes[bytes.length - 9] = (byte) 0x80;
        try {
            decode(bytes);
            throw new AssertionError();
        } catch (StreamCorruptedException expected) {
            System.out.println(expected.getMessage());
        }

        ThreadLocalRandom current = ThreadLocalRandom.current();
        current.nextLong();
        bytes = encode(current);
        if (decode(bytes) != current) throw new AssertionError();
        // Only the thread-specific rnd value varies across processes.
        for (int i = bytes.length - 9; i < bytes.length - 1; i++) bytes[i] = 0;
        System.out.println(Base64.getEncoder().encodeToString(bytes));
    }
}
