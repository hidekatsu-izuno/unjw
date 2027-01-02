import java.util.concurrent.CountDownLatch;

public final class NativeSchedulerProbe {
    private static final class Worker extends Thread {
        final CountDownLatch ready = new CountDownLatch(1);
        final CountDownLatch first = new CountDownLatch(1);
        final CountDownLatch middle = new CountDownLatch(1);
        final CountDownLatch second = new CountDownLatch(1);
        int progress;

        public void run() {
            progress++;
            ready.countDown();
            try {
                first.await();
                progress += 10;
                middle.countDown();
                second.await();
                progress += 100;
            } catch (InterruptedException ignored) {
                if (!isInterrupted()) progress += 1000;
            }
        }
    }

    private static void resumeWorkers() throws InterruptedException {
        Worker a = new Worker();
        Worker b = new Worker();
        a.start();
        a.ready.await();
        b.start();
        b.ready.await();
        // Wake the older worker while the newer one is still waiting.
        a.first.countDown();
        a.middle.await();
        b.interrupt();
        b.join();
        a.second.countDown();
        a.join();
        if (a.progress != 111 || b.progress != 1001)
            throw new AssertionError("lost or repeated worker step");
        Worker direct = new Worker();
        direct.first.countDown();
        direct.second.countDown();
        direct.run();
        if (direct.progress != 111) throw new AssertionError("direct call");
    }

    private static volatile int value;

    public static void main(String[] args) throws Exception {
        Thread parent = Thread.currentThread();
        Thread worker = new Thread(() -> {
            Thread self = Thread.currentThread();
            if (self == parent) throw new AssertionError("worker identity");
            try {
                Thread.sleep(5);
            } catch (InterruptedException e) {
                throw new AssertionError(e);
            }
            if (Thread.currentThread() != self) throw new AssertionError("resumed worker");
            value++;
        });
        worker.start();
        worker.join();
        if (value != 1 || worker.isAlive() || Thread.currentThread() != parent)
            throw new AssertionError("join did not restore the parent");
        resumeWorkers();
        System.out.println("PASS NativeSchedulerProbe");
    }
}
