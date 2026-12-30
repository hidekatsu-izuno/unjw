import java.io.*;
import java.util.*;
import java.util.concurrent.ArrayBlockingQueue;

public class ArrayBlockingQueueStreamProbe {
    @SuppressWarnings("unchecked")
    private static void check(ArrayBlockingQueue<String> queue) throws Exception {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(queue);
        }
        System.out.println(Base64.getEncoder().encodeToString(bytes.toByteArray()));
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            ArrayBlockingQueue<String> copy = (ArrayBlockingQueue<String>) in.readObject();
            if (copy.remainingCapacity() != queue.remainingCapacity()
                    || !Arrays.equals(copy.toArray(), queue.toArray())) throw new AssertionError();
            while (!copy.isEmpty()) System.out.println(copy.take());
            copy.put("after");
            if (!copy.remove().equals("after")) throw new AssertionError();
        }
    }

    public static void main(String[] args) throws Exception {
        for (boolean fair : new boolean[] {false, true}) {
            ArrayBlockingQueue<String> queue = new ArrayBlockingQueue<>(3, fair);
            check(queue);
            queue.addAll(Arrays.asList("a", "b", "c"));
            check(queue);
            queue.remove();
            queue.put("d");
            check(queue);
            queue.remove("c");
            check(queue);
            queue.remove("b");
            queue.add("a");
            check(queue);
            queue.clear();
            check(queue);
        }
    }
}
