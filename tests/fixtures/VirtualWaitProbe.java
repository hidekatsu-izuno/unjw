import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.locks.ReentrantReadWriteLock;

public class VirtualWaitProbe {
    private static void join(Thread thread) throws InterruptedException {
        thread.join(10_000);
        if (thread.isAlive()) throw new AssertionError("join timed out");
    }

    private static void readers(boolean fair) throws InterruptedException {
        ReentrantReadWriteLock lock = new ReentrantReadWriteLock(fair);
        Thread[] readers = new Thread[256];
        CountDownLatch ready = new CountDownLatch(readers.length);
        CountDownLatch release = new CountDownLatch(1);
        AtomicInteger done = new AtomicInteger();
        for (int i = 0; i < readers.length; i++) {
            readers[i] = Thread.startVirtualThread(() -> {
                lock.readLock().lock();
                try {
                    ready.countDown();
                    release.await();
                    done.incrementAndGet();
                } catch (InterruptedException unexpected) {
                    throw new AssertionError(unexpected);
                } finally {
                    lock.readLock().unlock();
                }
            });
        }
        try {
            if (!ready.await(10, TimeUnit.SECONDS) || lock.getReadLockCount() != readers.length)
                throw new AssertionError("missing readers");
        } finally {
            release.countDown();
        }
        for (Thread reader : readers) join(reader);
        System.out.println(done.get() + "/" + lock.getReadLockCount());
    }

    public static void main(String[] args) throws InterruptedException {
        Object monitor = new Object();
        CountDownLatch ready = new CountDownLatch(3);
        CountDownLatch notified = new CountDownLatch(1);
        AtomicInteger interrupted = new AtomicInteger();
        int[] permits = {0};
        Runnable wait = () -> {
            synchronized (monitor) {
                ready.countDown();
                try {
                    while (permits[0] == 0) monitor.wait();
                    permits[0]--;
                    notified.countDown();
                } catch (InterruptedException expected) {
                    interrupted.incrementAndGet();
                }
            }
        };
        Thread first = Thread.startVirtualThread(wait);
        Thread second = Thread.startVirtualThread(wait);
        Thread third = Thread.startVirtualThread(wait);
        try {
            if (!ready.await(10, TimeUnit.SECONDS)) throw new AssertionError("waiters");
            // Allow a timed wait to elapse behind indefinite waiters.
            synchronized (monitor) {
                monitor.wait(10);
            }
            first.join(10);
            if (!first.isAlive()) throw new AssertionError("premature termination");
            first.interrupt();
            join(first);
            synchronized (monitor) {
                permits[0]++;
                monitor.notify();
            }
            if (!notified.await(10, TimeUnit.SECONDS)) throw new AssertionError("notify");
            synchronized (monitor) {
                permits[0]++;
                monitor.notifyAll();
            }
            join(second);
            join(third);
        } finally {
            if (first.isAlive()) first.interrupt();
            if (second.isAlive()) second.interrupt();
            if (third.isAlive()) third.interrupt();
        }
        System.out.println(interrupted.get() + "/" + permits[0]);
        readers(false);
        readers(true);
    }
}
