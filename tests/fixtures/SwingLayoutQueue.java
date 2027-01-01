import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import javax.swing.text.LayoutQueue;

public class SwingLayoutQueue extends LayoutQueue {
    public static void main(String[] args) throws Exception {
        LayoutQueue saved = getDefaultQueue();
        SwingLayoutQueue queue = new SwingLayoutQueue();
        setDefaultQueue(queue);
        System.out.println(getDefaultQueue() == queue);
        setDefaultQueue(saved);
        System.out.println(getDefaultQueue() == saved);
        Thread.currentThread().interrupt();
        System.out.println(queue.waitForWork() == null);
        System.out.println(Thread.interrupted());
        CountDownLatch done = new CountDownLatch(1);
        StringBuilder log = new StringBuilder();
        queue.addTask(() -> log.append(Thread.currentThread().getName()));
        queue.addTask(() -> log.append('/').append(Thread.currentThread().getPriority()));
        queue.addTask(done::countDown);
        queue.addTask(null);
        if (!done.await(5, TimeUnit.SECONDS)) throw new AssertionError("layout queue timeout");
        System.out.println(log);
    }
}
