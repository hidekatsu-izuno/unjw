import java.io.*;
import java.util.*;

public class SynchronizedListStreamProbe {
    private static byte[] serialize(List<String> list) throws IOException {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(list);
        }
        return bytes.toByteArray();
    }

    @SuppressWarnings("unchecked")
    private static void check(List<String> delegate) throws Exception {
        List<String> list = Collections.synchronizedList(delegate);
        list.add("first");
        byte[] bytes = serialize(list);
        System.out.println(Base64.getEncoder().encodeToString(bytes));
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes))) {
            List<String> copy = (List<String>) in.readObject();
            if (copy.getClass() != list.getClass() || !copy.equals(list)) throw new AssertionError();
            copy.add("second");
            if (list.size() != 1 || copy.size() != 2) throw new AssertionError();
        }
    }

    public static void main(String[] args) throws Exception {
        check(new ArrayList<>());
        check(new LinkedList<>());
        Vector<String> vector = new Vector<>();
        vector.add("item");
        try {
            serialize(vector.subList(0, 1));
            throw new AssertionError();
        } catch (NotSerializableException expected) {
            System.out.println(expected.getClass().getName());
        }
    }
}
