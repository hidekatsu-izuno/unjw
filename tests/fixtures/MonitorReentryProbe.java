import java.lang.management.ManagementFactory;
import java.lang.management.ThreadMXBean;
import java.util.concurrent.CountDownLatch;

public class MonitorReentryProbe {
    public static void main(String[] args) throws Exception {
        Object monitor = new Object();
        CountDownLatch entered = new CountDownLatch(1);
        Thread waiter = new Thread(() -> {
            synchronized (monitor) {
                entered.countDown();
                try {
                    monitor.wait(10000);
                } catch (InterruptedException e) {
                    throw new AssertionError(e);
                }
            }
        });
        waiter.start();
        entered.await();
        ThreadMXBean bean = ManagementFactory.getThreadMXBean();
        synchronized (monitor) {
            if (waiter.getState() != Thread.State.TIMED_WAITING) throw new AssertionError();
            monitor.notifyAll();
            if (waiter.getState() != Thread.State.BLOCKED) throw new AssertionError(waiter.getState());
            if (bean.getThreadInfo(waiter.getId()).getLockOwnerId() != Thread.currentThread().getId())
                throw new AssertionError("owner");
            if (bean.findMonitorDeadlockedThreads() != null) throw new AssertionError("no cycle");
        }
        waiter.join(3000);
        if (waiter.isAlive()) throw new AssertionError("not resumed");
    }
}
