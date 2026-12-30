import java.io.*;
import java.util.*;
import java.util.concurrent.*;

public class LinkedQueueSerializationProbe {
    @SuppressWarnings("unchecked")
    private static <T> T copy(T original) throws Exception {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(original);
        }
        System.out.println(Base64.getEncoder().encodeToString(bytes.toByteArray()));
        try (ObjectInputStream in = new ObjectInputStream(
                new ByteArrayInputStream(bytes.toByteArray()))) {
            return (T) in.readObject();
        }
    }

    private static void check(Queue<String> queue) throws Exception {
        Queue<String> empty = copy(queue);
        if (!empty.isEmpty() || empty == queue) throw new AssertionError();
        queue.add("first");
        queue.add("second");
        queue.add("first");
        Queue<String> restored = copy(queue);
        String first = restored.remove();
        if (!first.equals("first") || !restored.remove().equals("second")
                || first != restored.remove() || !restored.isEmpty()
                || queue.size() != 3) throw new AssertionError();
        if (restored instanceof LinkedBlockingQueue<String> bounded) {
            if (bounded.remainingCapacity() != 3) throw new AssertionError();
            bounded.put("item");
            if (!bounded.take().equals("item")) throw new AssertionError();
        }
        if (restored instanceof LinkedBlockingDeque<String> deque) {
            if (deque.remainingCapacity() != 3) throw new AssertionError();
            deque.putLast("last");
            deque.putFirst("front");
            if (!deque.takeLast().equals("last") || !deque.takeFirst().equals("front"))
                throw new AssertionError();
        }
    }

    public static void main(String[] args) throws Exception {
        check(new LinkedBlockingDeque<>(3));
        check(new LinkedBlockingQueue<>(3));
        check(new ConcurrentLinkedDeque<>());
        check(new ConcurrentLinkedQueue<>());
        check(new LinkedTransferQueue<>());
    }
}
