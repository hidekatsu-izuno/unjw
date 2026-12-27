import java.io.*;
import java.util.Map;

public class OpenJdkMapWireProbe {
    static byte[] encode(Map<String, String> map) throws IOException {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(map);
        }
        return bytes.toByteArray();
    }

    static Object decode(byte[] bytes) throws Exception {
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes))) {
            return in.readObject();
        }
    }

    public static void main(String[] args) throws Exception {
        Map<String, String> map = Map.of("K", "V");
        byte[] bytes = encode(map);
        if (!map.equals(decode(bytes)) || !Map.of().equals(decode(encode(Map.of())))
                || !Map.of("a", "b", "c", "d").equals(decode(encode(Map.of("a", "b", "c", "d")))))
            throw new AssertionError("valid map");
        // Change only the CollSer block's element count, leaving a key without a value.
        int pos = bytes.length - 15;
        if (bytes[pos] != ObjectStreamConstants.TC_BLOCKDATA || bytes[pos + 1] != 4
                || bytes[pos + 5] != 2) throw new AssertionError("unexpected wire format");
        bytes[pos + 5] = 1;
        try {
            decode(bytes);
            throw new AssertionError("accepted odd length");
        } catch (InvalidObjectException expected) {}
        System.out.println("JDK-8394083 PASS");
    }
}
