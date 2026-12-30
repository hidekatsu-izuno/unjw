import java.util.Iterator;
import java.util.Queue;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.concurrent.LinkedTransferQueue;

public class LinkedQueueIteratorProbe {
    private static void check(Queue<String> queue) {
        if (queue.contains(null) || queue.remove(null)) throw new AssertionError();
        queue.add("one");
        queue.add("two");
        queue.add("three");
        if (queue.contains(null) || queue.remove(null)) throw new AssertionError();
        Iterator<String> it = queue.iterator();
        if (!it.next().equals("one")) throw new AssertionError();
        queue.clear();
        if (!it.hasNext() || !it.next().equals("two") || it.hasNext())
            throw new AssertionError();
        it.remove();

        String first = new String("same");
        String second = new String("same");
        queue.add(first);
        queue.add(second);
        it = queue.iterator();
        if (it.next() != first || queue.poll() != first) throw new AssertionError();
        it.remove();
        if (it.next() != second || queue.peek() != second) throw new AssertionError();
        it.remove();
        if (!queue.isEmpty() || it.hasNext()) throw new AssertionError();
        System.out.println(queue.getClass().getName());
    }

    public static void main(String[] args) {
        check(new LinkedBlockingQueue<>());
        check(new LinkedTransferQueue<>());
    }
}
