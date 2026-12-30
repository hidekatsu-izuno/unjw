import java.io.*;
import java.util.*;
import java.util.concurrent.PriorityBlockingQueue;

public class PriorityBlockingQueueStreamProbe {
    private static final class Reverse implements Comparator<String>, Serializable {
        private static final long serialVersionUID = 1L;
        public int compare(String a, String b) { return b.compareTo(a); }
    }

    @SuppressWarnings("unchecked")
    private static void check(Comparator<String> order) throws Exception {
        PriorityBlockingQueue<String> queue = new PriorityBlockingQueue<>(3, order);
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ObjectOutputStream out = new ObjectOutputStream(bytes)) {
            out.writeObject(queue);
            out.reset();
            queue.add("b");
            queue.add("c");
            queue.add("a");
            out.writeObject(queue);
            out.writeObject(order);
        }
        System.out.println(Base64.getEncoder().encodeToString(bytes.toByteArray()));
        try (ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()))) {
            PriorityBlockingQueue<String> empty = (PriorityBlockingQueue<String>) in.readObject();
            if (!empty.isEmpty()) throw new AssertionError();
            PriorityBlockingQueue<String> copy = (PriorityBlockingQueue<String>) in.readObject();
            if (copy.comparator() != in.readObject()) throw new AssertionError();
            copy.put("d");
            while (!copy.isEmpty()) System.out.println(copy.take());
        }
    }

    public static void main(String[] args) throws Exception {
        check(null);
        check(new Reverse());
    }
}
