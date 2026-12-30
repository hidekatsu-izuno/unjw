import java.io.*;
import java.util.Base64;
import java.util.concurrent.SynchronousQueue;

public class SynchronousQueueStreamProbe {
    private static byte[] serialize(SynchronousQueue<String> queue) throws IOException {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(queue);
        }
        return bytes.toByteArray();
    }

    @SuppressWarnings("unchecked")
    public static void main(String[] args) throws Exception {
        for (boolean fair : new boolean[] {false, true}) {
            byte[] bytes = serialize(new SynchronousQueue<>(fair));
            try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes))) {
                SynchronousQueue<String> copy = (SynchronousQueue<String>) in.readObject();
                if (!copy.isEmpty() || copy.offer("item") || copy.poll() != null)
                    throw new AssertionError();
                System.out.println(Base64.getEncoder().encodeToString(bytes));
                if (!java.util.Arrays.equals(bytes, serialize(copy))) throw new AssertionError();
            }
        }
    }
}
