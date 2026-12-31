import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.locks.Condition;
import java.util.concurrent.locks.ReentrantLock;

public class ConditionWaitProbe {
    public static void main(String[] args) throws InterruptedException {
        ReentrantLock lock = new ReentrantLock();
        Condition condition = lock.newCondition();
        Thread[] threads = new Thread[5];
        CountDownLatch waiting = new CountDownLatch(threads.length - 1);
        AtomicInteger completed = new AtomicInteger();
        boolean[] released = {false};
        threads[0] = new Thread(() -> {
            do {
                try {
                    condition.await();
                    throw new AssertionError("await without lock");
                } catch (IllegalMonitorStateException expected) {
                    // A rejected wait must leave other waiters intact.
                } catch (InterruptedException interrupted) {
                    return;
                }
            } while (waiting.getCount() > 0 && !Thread.interrupted());
            completed.incrementAndGet();
        }, "rogue");
        Runnable waiter = () -> {
            lock.lock();
            try {
                waiting.countDown();
                while (!released[0]) condition.await();
                completed.incrementAndGet();
            } catch (InterruptedException interrupted) {
                return;
            } finally {
                lock.unlock();
            }
        };
        for (int i = 1; i < threads.length; i++)
            threads[i] = new Thread(waiter, "waiter");
        try {
            for (Thread thread : threads) {
                thread.setDaemon(true);
                thread.start();
            }
            if (!waiting.await(10, TimeUnit.SECONDS)) throw new AssertionError("waiting");
            lock.lock();
            try {
                if (lock.getWaitQueueLength(condition) != threads.length - 1)
                    throw new AssertionError("queue length");
                released[0] = true;
                condition.signalAll();
            } finally {
                lock.unlock();
            }
            for (Thread thread : threads) {
                thread.join(10_000);
                if (thread.isAlive()) throw new AssertionError(thread.getName());
            }
            if (completed.get() != threads.length) throw new AssertionError("completion");
            System.out.println(completed.get());
        } finally {
            for (Thread thread : threads)
                if (thread.isAlive()) thread.interrupt();
        }
    }
}
